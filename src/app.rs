//! Windows and the main loop. The thread sleeps in `GetMessage` while nothing happens;
//! frames are drawn only when something has changed or an animation is running.

use crate::anim::{self, Tween};
use crate::forecast::{Countdown, Forecast};
use crate::gfx::{Canvas, Color, Gfx};
use crate::history::History;
use crate::lang::{Lang, Speaks};
use crate::link::{self, Event, Headset, Notify, Source};
use crate::looks::{Look, OVER_EAR};
use crate::neighbors::{self, Button, Guest, Moves, Neighbors, Rank, Watch};
use crate::radio::{self, RadioEvent, RadioWatch};
use crate::report;
use crate::settings::{SecondLine, Seen, Settings, Store};
use crate::shell::{self, Edge, Taskbar};
use crate::sound;
use crate::startup::Startup;
use crate::status::Status;
use crate::theme::Theme;
use crate::turn::{self, Turn, Way};
use crate::ui::{self, Action, Bar, Fit, Glow, Hit, Morph, Motion, Pointer, Press, Slide};
use crate::update::{self, News, Updater};
use crate::view::{self, Alarm, Level, View, Waiting};
use crate::{PROGRAM, bluetooth};
use std::cell::RefCell;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, Sender, channel};
use windows::Win32::Foundation::*;
use windows::Win32::Graphics::Dwm::*;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Accessibility::*;
use windows::Win32::UI::Controls::{MARGINS, WM_MOUSELEAVE};
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::{HSTRING, PCWSTR, Result, w};

/// The left button in the messages of the mouse. `windows` keeps it in a module that nothing else here needs.
const MK_LBUTTON: usize = 1;
pub const HUB_CLASS: PCWSTR = w!("BudsBar.Hub");
/// A second launch of the program asks the first one to show its window. With wParam = 1 it doesn't take the focus.
pub const WM_OPEN: u32 = WM_APP + 1;
const WM_LINK: u32 = WM_APP + 2;
const WM_LAYOUT: u32 = WM_APP + 3;
const WM_NEIGHBORS: u32 = WM_APP + 4;
const WM_UPDATE: u32 = WM_APP + 5;

/// The name in the registry, and of the task in `store/AppxManifest.xml`.
const STARTUP: Startup = Startup(w!("BudsBar"));

const TIMER_FORECAST: usize = 1;
const TIMER_AUTOCLOSE: usize = 2;
const TIMER_NEIGHBORS: usize = 3;
const TIMER_COPIED: usize = 4;
const TIMER_UPDATE: usize = 5;
/// With no minutes on the screen there is no hurry: the system may move the timer next to other wakeups.
const RELAXED_MS: u32 = 45_000;
const RELAXED_SLACK_MS: u32 = 15_000;
/// Taskbar buttons appear with an animation, measure them once it is over.
const NEIGHBORS_MS: u32 = 500;
const AUTOCLOSE_MS: u32 = 7_000;
/// How long the report button says "Copied".
const COPIED_MS: u32 = 2_000;

/// How often to look whether the new version may take over.
const UPDATE_MS: u32 = 15_000;

const OPEN_MS: f32 = 260.0;
const CLOSE_MS: f32 = 140.0;
const PAGE_MS: f32 = 220.0;
const BARS_MS: f32 = 700.0;
const HOVER_MS: f32 = 120.0;
const LEAVE_MS: f32 = 220.0;
const PRESS_MS: f32 = 80.0;
/// A new charge or state takes the place of the old one.
const CHANGE_MS: f32 = 360.0;
/// The numbers of the chart. Short: they are read while the mouse goes on.
const TOLD_MS: f32 = 110.0;
const FLYOUT_MARGIN: f32 = 12.0;

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Main,
    Usage,
    Settings,
    Widget,
    Languages,
}

impl Page {
    /// Where the back button leads.
    fn parent(self) -> Self {
        if self.depth() == 2 { Self::Settings } else { Self::Main }
    }

    /// The button on the parent page that opened this one.
    fn opener(self) -> Action {
        match self {
            Self::Usage => Action::OpenUsage,
            Self::Languages => Action::OpenLanguages,
            Self::Widget => Action::OpenWidget,
            _ => Action::OpenSettings,
        }
    }

    /// A strip at the bottom.
    fn footer(self) -> bool {
        matches!(self, Self::Main | Self::Usage | Self::Settings)
    }

    /// Deeper pages come from the right.
    fn depth(self) -> u8 {
        match self {
            Self::Main => 0,
            Self::Usage | Self::Settings => 1,
            Self::Widget | Self::Languages => 2,
        }
    }
}

struct App {
    gfx: Gfx,
    theme: Theme,
    hub: HWND,
    taskbar_created: u32,
    shell_hook: u32,

    events: Receiver<Event>,
    wake: Sender<()>,
    radio: Option<RadioWatch>,

    store: Store,
    forecast: Forecast,
    countdown: Countdown,
    history: History,
    /// The last headphones that were connected.
    headset: Option<Headset>,
    waiting: Waiting,
    status: Option<Status>,
    /// Where this charge came from.
    source: Option<Source>,
    view: View,
    /// What was seen before while `change` goes from 0 to 1.
    was: Option<View>,
    change: Tween,
    alarm: Alarm,
    autostart: bool,
    /// None when somebody else brings the updates.
    updater: Option<Updater>,
    news: Option<News>,
    restart: bool,

    taskbar: Option<Taskbar>,
    /// Learns that the clock or the widgets of other programs have moved.
    watch: Option<Watch>,
    /// Widgets of other programs on the taskbar.
    guests: Vec<Guest>,
    neighbors: Neighbors,
    buttons: Vec<Button>,
    /// The taskbar has changed since then, but there was nobody to place.
    buttons_stale: bool,
    widget: Option<HWND>,
    fit: Fit,
    /// The middle of the widget along the taskbar: the window opens above it.
    widget_center: i32,
    /// Where it starts and ends, None while it is hidden.
    widget_place: Option<(i32, i32)>,
    widget_canvas: Option<Canvas>,
    widget_hover: Tween,
    widget_press: Tween,
    /// From where to where the widget goes on the taskbar when it becomes longer or shorter.
    widget_slot: [(i32, i32); 2],

    flyout: HWND,
    /// A layer with the picture, there is one while the window is open. The compositor gets what is drawn in the
    /// window itself one frame later than its new size, and a growing window would show an empty edge. The layer
    /// is always as tall as the tallest page, and the window only uncovers it.
    layer: Option<HWND>,
    /// Windows can blur what is behind the window.
    backdrop: bool,
    flyout_canvas: Option<Canvas>,
    open: Tween,
    page: Page,
    /// The page that is leaving during the `turn`.
    before: Page,
    turn: Option<Turn>,
    /// The page is drawn as tall as it is going to be: while the window still grows to it, nothing on it moves.
    settled: bool,
    /// The window grows and shrinks together with the pages.
    height: Tween,
    /// The size it has on the screen now.
    size: (i32, i32),
    /// Above what it has opened. The widget may go to the other end meanwhile, the window waits for its next time.
    anchor: i32,
    /// The bars of the chart grow when it opens.
    bars: Tween,
    toggles: [Tween; 4],
    /// The list of activities over the settings.
    list: Tween,
    /// What the mouse lights up and what it has just left: its light and how much it is pressed.
    glow: Vec<(Action, Tween, Tween)>,
    /// The mark goes from the option chosen before to the new one.
    slide: Option<(Action, Action, Tween)>,
    /// The band that the chart told about before, the one that it tells about now, and the way between them.
    told: (Option<usize>, Option<usize>, Tween),
    /// What moved in the last frame.
    moving: Moving,
    copied: bool,
    pointer: Pointer,
    captured: Option<Action>,
    hits: Vec<Hit>,
}

/// Which animations are running.
#[derive(Clone, Copy, Default, PartialEq)]
struct Moving {
    window: bool,
    page: bool,
    change: bool,
    widget: bool,
}

/// How the program was closed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Exit {
    Quit,
    /// A new version is waiting to be started.
    Restart,
}

/// `source` runs in its own thread and sends the state of the headphones. `updates` is None when the program
/// must not replace itself.
pub fn run(
    source: impl FnOnce(Sender<Event>, Receiver<()>, Notify) + Send + 'static,
    store: Store,
    updates: Option<update::Fetch>,
) -> Result<Exit> {
    let restart;
    unsafe {
        let instance: HINSTANCE = GetModuleHandleW(None)?.into();
        let cursor = LoadCursorW(None, IDC_ARROW)?;
        let class = |name: PCWSTR, proc: WNDPROC| {
            RegisterClassW(&WNDCLASSW {
                lpfnWndProc: proc,
                hInstance: instance,
                hCursor: cursor,
                lpszClassName: name,
                ..Default::default()
            })
        };
        class(HUB_CLASS, Some(hub_proc));
        class(WIDGET_CLASS, Some(widget_proc));
        class(FLYOUT_CLASS, Some(flyout_proc));

        // A normal but invisible window: a message-only one gets neither TaskbarCreated nor theme changes.
        let hub = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            HUB_CLASS,
            w!("BudsBar"),
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?;
        let flyout = CreateWindowExW(
            // Without a frame Windows paints dull gray instead of blurring. WM_NCCALCSIZE removes the frame itself.
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
            FLYOUT_CLASS,
            w!("BudsBar"),
            WS_POPUP | WS_THICKFRAME,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?;

        let (event_tx, events) = channel();
        let (wake, wake_rx) = channel();
        let target = hub.0 as isize;
        let post = move |msg| {
            let _ = PostMessageW(Some(HWND(target as _)), msg, WPARAM(0), LPARAM(0));
        };
        std::thread::Builder::new()
            .name("bluetooth".into())
            .stack_size(512 * 1024)
            .spawn(move || source(event_tx, wake_rx, Box::new(move || post(WM_LINK))))
            .expect("a thread for bluetooth");
        let neighbors = Neighbors::new(move || post(WM_NEIGHBORS));
        // Tells about windows being opened and closed: that changes the number of taskbar buttons.
        let _ = RegisterShellHookWindow(hub);

        radio::watch_adapters(hub);
        anim::ENABLED.store(shell::animations_enabled(), Ordering::Relaxed);

        STARTUP.repair();
        let lang = store.settings.lang();
        // The chart can be opened without headphones too: it tells about the last ones.
        let history = History::beside(store.path());
        let forecast = store.latest().map_or_else(Forecast::default, |m| Forecast::new(m.hours, m.curves.clone()));
        let view = view::build(&view::Input {
            lang,
            look: look_of(None, &store),
            waiting: Waiting::Away,
            status: None,
            estimate: None,
            case: None,
            last_seen: None,
            refilled: None,
            wear: None,
            forecast: &forecast,
            settings: &store.settings,
            now: 0.0,
            clock: 0.0,
            tell: shell::time_of_day,
        });
        let on = |v: bool| Tween::at(v as u8 as f32);
        let autostart = STARTUP.enabled();
        let auto = store.settings.auto_update;
        let updater = updates.and_then(|fetch| Updater::start(PROGRAM, fetch, auto, move || post(WM_UPDATE)));
        let mut app = App {
            gfx: Gfx::new(lang.tag)?,
            theme: Theme::current(),
            hub,
            taskbar_created: RegisterWindowMessageW(w!("TaskbarCreated")),
            shell_hook: RegisterWindowMessageW(w!("SHELLHOOK")),
            events,
            wake,
            radio: RadioWatch::new(hub),
            toggles: [store.settings.signal, autostart, auto, store.settings.hide_when_away].map(on),
            store,
            forecast,
            countdown: Countdown::default(),
            history,
            headset: None,
            waiting: Waiting::Away,
            status: None,
            source: None,
            view,
            was: None,
            change: Tween::at(1.0),
            alarm: Alarm::default(),
            autostart,
            updater,
            news: None,
            restart: false,
            taskbar: None,
            watch: None,
            guests: Vec::new(),
            neighbors,
            buttons: Vec::new(),
            buttons_stale: false,
            widget: None,
            fit: Fit::Full,
            widget_center: 0,
            widget_place: None,
            widget_canvas: None,
            widget_hover: Tween::at(0.0),
            widget_press: Tween::at(0.0),
            widget_slot: [(0, 0); 2],
            flyout,
            layer: None,
            backdrop: false,
            flyout_canvas: None,
            open: Tween::at(0.0),
            page: Page::Main,
            before: Page::Main,
            turn: None,
            settled: false,
            height: Tween::at(0.0),
            size: (0, 0),
            anchor: 0,
            bars: Tween::at(0.0),
            list: Tween::at(0.0),
            glow: Vec::new(),
            slide: None,
            told: (None, None, Tween::at(1.0)),
            moving: Moving::default(),
            copied: false,
            pointer: Pointer::default(),
            captured: None,
            hits: Vec::new(),
        };
        app.style_flyout();
        app.attach();
        app.refresh();
        APP.set(Some(app));
        pump();
        restart = with(|app| app.restart) == Some(true);
        APP.set(None);
    }
    Ok(if restart { Exit::Restart } else { Exit::Quit })
}

fn pump() {
    let mut msg = MSG::default();
    unsafe {
        loop {
            if with(|app| app.animating()).unwrap_or(false) {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_QUIT {
                        return;
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
                with(App::frame);
                // Wait for the next frame of the compositor, so animations run at the refresh rate of the monitor.
                let _ = DwmFlush();
            } else {
                if GetMessageW(&mut msg, None, 0, 0).0 <= 0 {
                    return;
                }
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

/// While the program moves its own windows, Windows calls the window procedure from inside that call.
/// Such nested messages go to the default handler.
fn with<R>(f: impl FnOnce(&mut App) -> R) -> Option<R> {
    APP.with(|cell| cell.try_borrow_mut().ok()?.as_mut().map(f))
}

impl App {
    // ------------------------------------------------------------ data

    fn receive(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::Absent => self.wait(Waiting::Away),
                Event::Connecting(headset) => {
                    self.switch(headset);
                    self.wait(Waiting::Connecting);
                }
                Event::Silent(headset) => {
                    self.switch(headset);
                    self.wait(Waiting::Silent);
                }
                Event::Status(headset, status, source) => {
                    self.switch(headset);
                    self.source = Some(source);
                    self.on_status(status);
                }
            }
        }
        self.refresh();
    }

    fn wait(&mut self, waiting: Waiting) {
        self.waiting = waiting;
        self.status = None;
        self.forecast.pause();
        self.history.record(shell::now(), 0, None);
    }

    /// Other headphones have another battery: the forecast and the signal start from their own memory.
    fn switch(&mut self, headset: Headset) {
        if self.headset.as_ref().is_none_or(|h| h.address != headset.address) {
            let memory = self.store.device(headset.address, &headset.model);
            self.forecast = Forecast::new(headset.model.hours, memory.curves.clone());
            self.countdown.reset();
            self.alarm = Alarm::default();
        }
        self.headset = Some(headset);
    }

    fn on_status(&mut self, status: Status) {
        let Some(headset) = &self.headset else { return };
        let now = shell::now();
        self.history.record(now, self.store.number(headset.address), Some(&status));
        let learned = self.forecast.observe(&status, now);
        let estimate = self.forecast.estimate(&status, now);
        self.status = Some(status);
        let memory = self.store.device(headset.address, &headset.model);
        let before = (memory.last_seen.map(|s| s.percent), memory.case);
        memory.case = status.case.or(memory.case);
        let refilled = memory.refill.observe(&Status { case: memory.case, ..status }, now);
        if let Some(e) = estimate {
            memory.last_seen = Some(Seen { percent: e.percent, at: now });
        }
        if learned || refilled || before != (memory.last_seen.map(|s| s.percent), memory.case) {
            memory.curves = self.forecast.curves.clone();
            memory.wear.note(&memory.curves, now);
            self.store.save();
        }
    }

    /// What to show right now. Also sets the timer for the moment when it goes stale.
    fn compute(&mut self) -> View {
        let now = shell::now();
        let mut estimate = self.status.as_ref().and_then(|s| self.forecast.estimate(s, now));
        let worn = self.status.is_some_and(|s| s.worn());
        let charging = self.status.is_some_and(|s| s.units().any(|(_, u)| u.charging));
        match &mut estimate {
            Some(e) if worn => e.minutes = self.countdown.update(e.minutes, now),
            // Headphones that are off hardly drain: time stands still until they are put on again.
            Some(e) if !charging => e.minutes = self.countdown.hold(e.minutes, now),
            _ => self.countdown.reset(),
        }
        let minutes_visible = self.flyout_canvas.is_some() || self.store.settings.second() == SecondLine::Time;
        unsafe {
            match estimate {
                // Wake up exactly when the minute on the screen has to change.
                Some(e) if worn && minutes_visible => {
                    let left = (e.minutes.fract() * 60_000.0) as u32 + 50;
                    SetTimer(Some(self.hub), TIMER_FORECAST, left.max(1_000), None);
                }
                Some(_) if worn => {
                    SetCoalescableTimer(Some(self.hub), TIMER_FORECAST, RELAXED_MS, None, RELAXED_SLACK_MS);
                }
                // They are off, and time stands still: the headphones will report changes themselves.
                _ => {
                    let _ = KillTimer(Some(self.hub), TIMER_FORECAST);
                }
            }
        }
        let memory = match &self.headset {
            Some(headset) => Some(&*self.store.device(headset.address, &headset.model)),
            None => self.store.latest(),
        };
        let (case, last_seen) = memory.map_or((None, None), |m| (m.case, m.last_seen));
        let wear = memory.map(|m| m.wear.clone());
        let refilled = memory.and_then(|m| m.refill.estimate(m.case, now));
        view::build(&view::Input {
            lang: self.gfx.lang(),
            look: look_of(self.headset.as_ref(), &self.store),
            waiting: self.waiting,
            status: self.status.as_ref(),
            estimate,
            case,
            last_seen,
            refilled,
            wear: wear.as_ref(),
            forecast: &self.forecast,
            settings: &self.store.settings,
            now,
            clock: shell::clock(),
            tell: shell::time_of_day,
        })
    }

    /// Works out what to show and redraws what has changed.
    fn refresh(&mut self) {
        let view = self.compute();
        // Unknown headphones have connected, there is nothing to tell about their drain yet.
        if view.usage.is_none() && self.page == Page::Usage {
            self.turn_page(Page::Main);
        }
        if view != self.view || self.widget_canvas.is_none() {
            self.change_view(view);
            self.gfx.forget();
            self.layout_widget();
            self.paint_flyout();
        } else {
            self.moved();
        }
        if self.alarm.check(&self.view) && self.store.settings.signal {
            sound::play(self.store.settings.volume);
            if !shell::fullscreen_app() && self.open.target() == 0.0 {
                self.show_flyout(Page::Main, false);
                unsafe { SetTimer(Some(self.hub), TIMER_AUTOCLOSE, AUTOCLOSE_MS, None) };
            }
        }
    }

    /// The new state comes in place of the old one, or of what was seen halfway.
    fn change_view(&mut self, view: View) {
        // The clock in the window may go on, nobody sees it while it is closed.
        let widget = |v: &View| (v.level, v.levels, v.look, v.buds, v.first.clone(), v.second.clone(), v.percent);
        if self.flyout_canvas.is_some() || widget(&view) != widget(&self.view) {
            let done = self.change.value();
            self.widget_slot[0] = self.widget_drawn(done);
            self.was = Some(self.was.take().map_or_else(|| self.view.clone(), |was| was.toward(&self.view, done)));
            self.change = Tween::at(0.0);
            self.change.go(1.0, CHANGE_MS);
        }
        self.view = view;
    }

    fn morph(&self) -> Morph<'_> {
        Morph { from: self.was.as_ref(), to: &self.view, done: self.change.value() }
    }

    // ------------------------------------------------------------ widget

    /// Creates the widget on the taskbar. Also called after explorer restarts.
    fn attach(&mut self) {
        self.detach();
        self.taskbar = Taskbar::find();
        let Some(bar) = self.taskbar else { return };
        unsafe {
            // A child window hides, slides and gets covered together with the taskbar by itself.
            self.widget = CreateWindowExW(
                WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                WIDGET_CLASS,
                w!("BudsBar"),
                WS_CHILD | WS_CLIPSIBLINGS,
                0,
                0,
                0,
                0,
                Some(bar.window),
                None,
                GetModuleHandleW(None).ok().map(Into::into),
                None,
            )
            .ok();
            if let Some(widget) = self.widget {
                neighbors::set_rank(widget, self.rank());
            }
        }
        self.meet_guests(&bar);
        self.ask_neighbors();
    }

    /// Something has changed on the taskbar. Many events in a row make one question,
    /// and a hidden widget needs no answer until it is shown again.
    fn ask_neighbors_soon(&mut self) {
        self.buttons_stale = self.hidden();
        if !self.buttons_stale {
            unsafe { SetTimer(Some(self.hub), TIMER_NEIGHBORS, NEIGHBORS_MS, None) };
        }
    }

    fn hidden(&self) -> bool {
        self.view.level == Level::Away && self.store.settings.hide_when_away
    }

    fn ask_neighbors(&self) {
        let _ = unsafe { KillTimer(Some(self.hub), TIMER_NEIGHBORS) };
        if let Some(bar) = self.taskbar {
            self.neighbors.ask(&bar);
        }
    }

    fn rank(&self) -> Rank {
        let Settings { order, corner, .. } = self.store.settings;
        Rank { order, corner }
    }

    /// Tells the widgets of other programs where this one stands in the row.
    fn tell_rank(&self) {
        if let (Some(widget), Some(bar)) = (self.widget, self.taskbar) {
            neighbors::set_rank(widget, self.rank());
            neighbors::tell_guests(&bar);
        }
    }

    /// Another program could have changed places with this one. Returns whether it has.
    fn take_rank(&mut self) -> bool {
        let order = self.store.settings.order;
        let Some(rank) = self.widget.and_then(neighbors::rank).filter(|r| r.order != order) else { return false };
        self.store.settings.order = rank.order;
        self.store.save();
        self.tell_rank();
        true
    }

    /// Finds the widgets of other programs and learns when they move, without polling. Returns whether anything is new.
    fn meet_guests(&mut self, bar: &Taskbar) -> bool {
        let guests = neighbors::guests(bar);
        let windows = |guests: &[Guest]| guests.iter().map(|g| g.window).collect::<Vec<_>>();
        if self.watch.is_none() || windows(&guests) != windows(&self.guests) {
            // The old one goes first: two of them would tell everything twice.
            self.watch = None;
            self.watch = Some(Watch::new(bar, &guests, Some(on_shell_moved)));
        }
        let new = guests != self.guests;
        self.guests = guests;
        new
    }

    /// Whom the widget can change places with.
    fn moves(&self) -> Option<Moves> {
        neighbors::moves(&self.taskbar?, self.widget?, &self.guests)
    }

    /// Changes places with the widget of another program.
    fn change_places(&mut self, right: bool) {
        let Some(widget) = self.widget else { return };
        if let Some(with) = neighbors::sides(widget, &self.guests)[right as usize] {
            neighbors::swap(widget, &with);
            self.moved();
        }
    }

    fn neighbors_changed(&mut self) {
        let answer = self.neighbors.answers().last();
        let moved = answer.is_some_and(|a| std::mem::replace(&mut self.buttons, a.buttons.clone()) != a.buttons);
        // A stranger doesn't tell that it has come.
        if self.taskbar.is_some_and(|bar| self.meet_guests(&bar)) || moved {
            self.layout_widget();
        }
    }

    fn detach(&mut self) {
        self.watch = None;
        unsafe {
            if let Some(widget) = self.widget.take().filter(|w| IsWindow(Some(*w)).as_bool()) {
                let _ = DestroyWindow(widget);
            }
        }
        self.widget_canvas = None;
    }

    fn layout_widget(&mut self) {
        let Some(widget) = self.widget else { return };
        let Some(bar) = Taskbar::find() else { return };
        self.taskbar = Some(bar);
        if self.hidden() {
            let _ = unsafe { ShowWindow(widget, SW_HIDE) };
            // There is no widget, but the window still has to open next to the clock.
            self.widget_center = bar.tray_at;
            return self.take_place(&bar, None);
        }
        if std::mem::take(&mut self.buttons_stale) {
            self.ask_neighbors();
        }
        let look = look(&bar);
        const FITS: [Fit; 3] = [Fit::Full, Fit::Percent, Fit::Icon];
        let lengths = FITS.map(|fit| (ui::widget_length(&self.gfx, &self.view, look, fit) * bar.scale).ceil() as i32);
        let (margin, spare) = ((4.0 * bar.scale) as i32, (44.0 * bar.scale) as i32);
        self.meet_guests(&bar);
        // Only those who can step aside in their turn. Strangers by the clock go around us themselves.
        let earlier = |g: &&Guest| g.rank.is_some() && g.earlier(self.store.settings.order, widget);
        let earlier: Vec<_> = self.guests.iter().filter(earlier).copied().collect();
        let all = neighbors::among(&self.buttons, &earlier, spare);
        let (fit, end) = match self.store.settings.corner {
            true => {
                let spot = neighbors::far_slot(&all, bar.tray_at, &lengths, margin, spare);
                clear_of(&self.guests, &all, bar.tray_at, spot, &lengths, margin)
            }
            false => neighbors::slot(&all, bar.tray_at, &lengths, margin),
        };
        self.fit = FITS[fit];
        let (length, thickness) = (lengths[fit], bar.thickness());
        self.widget_center = end - length / 2;
        let to = (end - length, end);
        // The window has room for the widget before and after, and the widget goes inside of it.
        let from = self.widget_slot[0];
        let near = self.change.running() && !bar.vertical() && from.0 < to.1 && to.0 < from.1;
        let from = if near { from } else { to };
        self.widget_slot = [from, to];
        let (start, end) = (from.0.min(to.0), from.1.max(to.1));
        let ((x, y), (width, height)) = match bar.vertical() {
            true => ((0, start), (thickness, end - start)),
            false => ((start, 0), (end - start, thickness)),
        };
        if self.widget_canvas.as_ref().is_none_or(|c| (c.width, c.height, c.scale) != (width, height, bar.scale)) {
            self.widget_canvas = Canvas::new(&self.gfx, width, height, bar.scale).ok();
        }
        let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
        let _ = unsafe { SetWindowPos(widget, Some(HWND_TOP), x, y, width, height, flags) };
        self.take_place(&bar, Some((start, end)));
        self.paint_widget();

        let title = match self.view.percent {
            Some(p) => {
                let lang = self.gfx.lang();
                format!("{}: {}. {}. {}", lang.headphones, lang.percent(p), self.view.title, self.view.detail)
            }
            None => format!("{}. {}", self.view.title, self.view.detail),
        };
        let _ = unsafe { SetWindowTextW(widget, &HSTRING::from(title)) };
    }

    /// Where the widget is on its way from one length to another.
    fn widget_drawn(&self, done: f32) -> (i32, i32) {
        let [from, to] = self.widget_slot;
        let mix = |a: i32, b: i32| a + ((b - a) as f32 * done).round() as i32;
        (mix(from.0, to.0), mix(from.1, to.1))
    }

    /// Widgets of other programs that go around this one have to know that it has moved.
    fn take_place(&mut self, bar: &Taskbar, place: Option<(i32, i32)>) {
        if std::mem::replace(&mut self.widget_place, place) != place {
            neighbors::tell_guests(bar);
        }
    }

    fn paint_widget(&mut self) {
        let start = self.widget_drawn(self.change.value()).0 - self.widget_place.map_or(0, |p| p.0);
        let (Some(widget), Some(bar), Some(mut canvas)) = (self.widget, self.taskbar, self.widget_canvas.take()) else {
            return;
        };
        // The button stays highlighted while the window is open.
        let hover = self.widget_hover.value().max(self.open.target());
        canvas.paint(Color(0.0, 0.0, 0.0, 0.0), |c| {
            if !bar.vertical() {
                c.shift = start as f32 / bar.scale;
            }
            let press = Press { hover, down: self.widget_press.value() };
            ui::widget(c, self.morph(), &self.theme, look(&bar), self.fit, press);
        });
        let _ = canvas.present_layered(widget);
        self.widget_canvas = Some(canvas);
    }

    fn moved(&mut self) {
        let ranked = self.take_rank();
        let Some(bar) = Taskbar::find() else { return };
        if self.taskbar != Some(bar) {
            // The clock may belong to another thread now.
            self.watch = None;
            self.layout_widget();
            self.ask_neighbors_soon();
        } else if self.meet_guests(&bar) || ranked {
            self.layout_widget();
            // The arrows may be of no use now, or the other way round.
            self.paint_flyout();
        }
    }

    // ------------------------------------------------------------ flyout

    fn style_flyout(&mut self) {
        let set = |attribute, value: i32| unsafe {
            DwmSetWindowAttribute(self.flyout, attribute, &raw const value as _, 4).is_ok()
        };
        set(DWMWA_USE_IMMERSIVE_DARK_MODE, self.theme.dark as i32);
        set(DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND.0);
        // The first version of Windows 11 (21H2) doesn't know this attribute.
        self.backdrop = set(DWMWA_SYSTEMBACKDROP_TYPE, DWMSBT_TRANSIENTWINDOW.0) && Theme::transparency();
        let all = MARGINS { cxLeftWidth: -1, cxRightWidth: -1, cyTopHeight: -1, cyBottomHeight: -1 };
        let _ = unsafe { DwmExtendFrameIntoClientArea(self.flyout, &all) };
    }

    fn show_flyout(&mut self, page: Page, activate: bool) {
        let Some(bar) = Taskbar::find() else { return };
        self.taskbar = Some(bar);
        // The answer of the last time says nothing about now.
        self.news.take_if(|news| matches!(news, News::Latest | News::Failed));
        self.autostart = STARTUP.enabled();
        self.toggles[1] = Tween::at(self.autostart as u8 as f32);
        (self.page, self.turn, self.settled) = (page, None, false);
        self.pointer = Pointer::default();
        self.list = Tween::at(0.0);
        self.glow.clear();
        self.slide = None;
        self.told = (None, None, Tween::at(1.0));
        // It has room for any page, so nothing is allocated while the window grows.
        let size = |v: f32| (v * bar.scale).round() as i32;
        let (w, h) = (size(ui::WIDTH), size(ui::TALLEST));
        self.flyout_canvas = Canvas::new(&self.gfx, w, h, bar.scale).ok();
        self.drop_layer();
        // The mouse goes through the layer, to the window.
        let (class, style, through) = (w!("STATIC"), WS_CHILD | WS_VISIBLE, WS_EX_LAYERED | WS_EX_TRANSPARENT);
        let layer =
            unsafe { CreateWindowExW(through, class, None, style, 0, 0, w, h, Some(self.flyout), None, None, None) };
        self.layer = layer.ok();
        // "15 min ago" and the end time may have gone stale while the window was closed.
        self.view = self.compute();
        self.height = Tween::at(self.page_height());
        self.anchor = self.widget_center;
        self.open.go(1.0, OPEN_MS);
        self.paint_flyout();
        self.place_flyout();
        self.paint_widget();
        unsafe {
            let _ = KillTimer(Some(self.hub), TIMER_AUTOCLOSE);
            if activate {
                let _ = SetForegroundWindow(self.flyout);
            }
        }
        self.paint_flyout();
    }

    fn drop_layer(&mut self) {
        if let Some(layer) = self.layer.take() {
            let _ = unsafe { DestroyWindow(layer) };
        }
    }

    fn close_flyout(&mut self) {
        self.open.go(0.0, CLOSE_MS);
        let _ = unsafe { KillTimer(Some(self.hub), TIMER_AUTOCLOSE) };
        self.paint_widget();
        if !self.open.running() {
            self.frame();
        }
    }

    fn flyout_size(&self, scale: f32) -> (i32, i32) {
        ((ui::WIDTH * scale).round() as i32, (self.height.value() * scale).round() as i32)
    }

    /// How tall the window has to be for the page that is open.
    fn page_height(&self) -> f32 {
        self.height_of(self.page)
    }

    fn height_of(&self, page: Page) -> f32 {
        match page {
            Page::Main => ui::main_height(&self.view),
            Page::Usage => self.view.usage.as_ref().map_or_else(|| ui::main_height(&self.view), ui::usage_height),
            Page::Settings => ui::settings_height(self.updater.is_some()),
            Page::Widget => ui::widget_height(self.moves()),
            Page::Languages => ui::LANGUAGES_HEIGHT,
        }
    }

    /// The window slides out from behind the taskbar: in the z-order it stands right below it.
    fn place_flyout(&mut self) {
        let Some(bar) = self.taskbar else { return };
        self.size = self.flyout_size(bar.scale);
        let (w, h) = self.size;
        let margin = (FLYOUT_MARGIN * bar.scale) as i32;
        let (x, y) = bar.place((w, h), self.anchor, margin, 1.0 - self.open.value());
        // ShowWindow would raise the window to the very top, and this way it never covers a game.
        let flags = SWP_NOACTIVATE | SWP_SHOWWINDOW;
        let _ = unsafe { SetWindowPos(self.flyout, Some(bar.window), x, y, w, h, flags) };
        // The picture comes to the screen a frame later than the window moves. So the layer holds on to the edge that
        // stays in place: otherwise everything on it jumps while the window grows.
        if let (Some(layer), Some(canvas)) = (self.layer, &self.flyout_canvas) {
            let top = if self.hangs() { 0 } else { h - canvas.height };
            let flags = SWP_NOACTIVATE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOREDRAW | SWP_NOCOPYBITS;
            let _ = unsafe { SetWindowPos(layer, None, 0, top, 0, 0, flags) };
        }
    }

    /// The window hangs from a taskbar at the top, everywhere else it stands on its bottom edge.
    fn hangs(&self) -> bool {
        self.taskbar.is_some_and(|b| b.edge == Edge::Top)
    }

    fn turning(&self) -> bool {
        self.turn.as_ref().is_some_and(Turn::running)
    }

    /// The light, the numbers of the chart: all that goes after the mouse.
    fn follow_pointer(&mut self) {
        let Pointer { hover, pressed, .. } = self.pointer;
        if let Some(action) = hover.filter(|h| !self.glow.iter().any(|g| g.0 == *h)) {
            self.glow.push((action, Tween::at(0.0), Tween::at(0.0)));
        }
        for (action, light, press) in &mut self.glow {
            let here = hover == Some(*action);
            light.go(here as u8 as f32, if here { HOVER_MS } else { LEAVE_MS });
            press.go((here && pressed) as u8 as f32, PRESS_MS);
        }
        let band = ui::band(self.pointer);
        if band != self.told.1 {
            // The mouse goes too fast for that: the numbers just change, otherwise they could not be read.
            let hurry = self.told.2.running();
            let mut way = Tween::at(hurry as u8 as f32);
            way.go(1.0, TOLD_MS);
            self.told = (self.told.1, band, way);
        }
    }

    fn paint_flyout(&mut self) {
        self.follow_pointer();
        let height = self.page_height();
        let Some(mut canvas) = self.flyout_canvas.take() else { return };
        match &self.turn {
            Some(turn) if turn.running() => self.height.glide(height, turn.ms()),
            _ => self.height.go(height, PAGE_MS),
        }
        self.settled = self.turning() || self.settled && self.height.running();
        // Whole pixels, the same as the window gets.
        let scale = canvas.scale;
        let whole = |v: f32| (v * scale).round() / scale;
        let shown = whole(self.height.value());
        let height = if self.settled { whole(height) } else { shown };
        let mut hits = self.paint_page(&mut canvas, self.page, height);
        if let Some(turn) = self.turn.as_ref().filter(|t| t.running()) {
            let place = turn::Place {
                ground: self.sheet_theme().sheet,
                height: if self.hangs() { canvas.height as f32 / canvas.scale } else { shown },
                footer: if self.before.footer() && self.page.footer() && !self.hangs() { ui::FOOTER } else { 0.0 },
            };
            turn.over(&mut canvas, &place);
        } else {
            self.turn = None;
        }
        if self.settled && !self.hangs() {
            hits.iter_mut().for_each(|h| h.rect.y += shown - height);
        }
        self.hits = hits;
        if let Some(layer) = self.layer {
            let _ = canvas.present_layered(layer);
        }
        self.flyout_canvas = Some(canvas);
        if self.size != self.flyout_size(self.taskbar.map_or(1.0, |b| b.scale)) {
            self.place_flyout();
        }
    }

    fn sheet_theme(&self) -> Theme {
        if self.backdrop { self.theme } else { self.theme.solid() }
    }

    /// Draws one page and tells where its buttons are.
    fn paint_page(&self, canvas: &mut Canvas, page: Page, height: f32) -> Vec<Hit> {
        let moves = self.moves();
        let [signal, autostart, update, hide] = self.toggles.map(|t| t.value());
        let on = ui::Toggles { signal, autostart, update: self.updater.is_some().then_some(update), hide };
        let notes = ui::Notes {
            copied: self.copied,
            news: self.news.as_ref(),
            list: (self.list.target() > 0.5, self.list.value()),
        };
        let name = self.headset.as_ref().map_or("", |h| h.name.as_str());
        let mut hits = Vec::new();
        let theme = self.sheet_theme();
        let glow = |(action, hover, press): &(Action, Tween, Tween)| Glow {
            action: *action,
            hover: hover.value(),
            press: press.value(),
        };
        let motion = Motion {
            glow: &self.glow.iter().map(glow).collect::<Vec<_>>(),
            slide: self.slide.map(|(from, to, way)| Slide { from, to, done: way.value() }),
            told: Some((self.told.0, self.told.2.value())),
        };
        let sheet = ui::Sheet { theme: &theme, pointer: self.pointer, height, motion };
        let state = Morph { from: self.was.as_ref(), to: &self.view, done: self.change.value() };
        canvas.drop = if self.hangs() { 0.0 } else { canvas.height as f32 / canvas.scale - height };
        canvas.paint(theme.sheet, |c| {
            let settings = &self.store.settings;
            hits = match (page, &self.view.usage) {
                (Page::Usage, Some(usage)) => ui::usage_page(c, sheet, usage, self.bars.value()),
                (Page::Main | Page::Usage, _) => ui::main_page(c, sheet, state, name),
                (Page::Settings, _) => ui::settings_page(c, sheet, settings, on, notes),
                (Page::Widget, _) => ui::widget_page(c, sheet, settings, on, moves),
                (Page::Languages, _) => ui::language_page(c, sheet, settings),
            };
        });
        hits
    }

    // ------------------------------------------------------------ animation

    fn animating(&self) -> bool {
        self.moving != Moving::default()
            || self.moving() != Moving::default()
            || (self.open.target() == 0.0 && self.flyout_canvas.is_some())
    }

    fn moving(&self) -> Moving {
        let page = [self.height, self.bars, self.list, self.told.2];
        let slide = self.slide.is_some_and(|s| s.2.running());
        let glow = self.glow.iter().any(|(_, light, press)| light.running() || press.running());
        Moving {
            window: self.open.running(),
            page: slide || glow || self.turning() || page.iter().chain(&self.toggles).any(Tween::running),
            change: self.change.running(),
            widget: self.widget_hover.running() || self.widget_press.running(),
        }
    }

    /// Touches only what moves. What has just stopped gets one more frame, to end up exactly in its place.
    fn frame(&mut self) {
        let now = self.moving();
        let before = std::mem::replace(&mut self.moving, now);
        if self.open.target() == 0.0 && !now.window && self.flyout_canvas.is_some() {
            let _ = unsafe { ShowWindow(self.flyout, SW_HIDE) };
            self.flyout_canvas = None;
            self.drop_layer();
            self.gfx.forget();
            shell::give_memory_back();
        }
        if self.flyout_canvas.is_some() {
            if now.window || before.window {
                self.place_flyout();
            }
            if now.page || before.page || now.change || before.change {
                self.paint_flyout();
            }
        }
        if before.change && !now.change {
            // The window no longer needs room for the old length.
            self.was = None;
            self.layout_widget();
        } else if now.widget || before.widget || now.change {
            self.paint_widget();
        }
        if !now.page {
            self.glow.retain(|(_, light, _)| light.target() > 0.0);
        }
    }

    // ------------------------------------------------------------ actions

    fn act(&mut self, action: Action) {
        let chosen = ui::chosen(&self.store.settings, action);
        let s = &mut self.store.settings;
        match action {
            Action::OpenSettings => return self.turn_page(Page::Settings),
            Action::OpenLanguages => return self.turn_page(Page::Languages),
            Action::OpenWidget => return self.turn_page(Page::Widget),
            Action::OpenUsage => {
                self.bars = Tween::at(0.0);
                self.bars.go(1.0, BARS_MS);
                return self.turn_page(Page::Usage);
            }
            Action::Band(_) => return,
            Action::Back => return self.turn_page(self.page.parent()),
            Action::PlaySignal => return sound::play(s.volume),
            // It has moved already, what is left is to hear it and to remember it.
            Action::Volume => sound::play(s.volume),
            Action::CopyReport => {
                self.copied = shell::copy(self.hub, &self.report());
                unsafe { SetTimer(Some(self.hub), TIMER_COPIED, COPIED_MS, None) };
                return self.paint_flyout();
            }
            Action::Quit => {
                unsafe { PostQuitMessage(0) };
                return;
            }
            Action::Autostart => {
                STARTUP.set(!self.autostart);
                self.autostart = STARTUP.enabled();
            }
            Action::List(open) => return self.show_list(open),
            Action::Activity(activity) => {
                s.activity = activity;
                self.show_list(false);
            }
            Action::InTime(in_time) => s.in_time = in_time,
            Action::Percents(percents) => s.percents = percents,
            Action::SecondLine(line) => s.second_line = line,
            Action::Corner(corner) => {
                s.corner = corner;
                self.tell_rank();
            }
            Action::Move(right) => self.change_places(right),
            Action::Shorter => s.change_enough(-5),
            Action::Longer => s.change_enough(5),
            Action::Signal => s.signal = !s.signal,
            Action::AutoUpdate => {
                s.auto_update = !s.auto_update;
                if let Some(updater) = &self.updater {
                    updater.turn(s.auto_update);
                }
            }
            Action::Version => return self.ask_for_update(),
            Action::HideWhenAway => s.hide_when_away = !s.hide_when_away,
            Action::Language(language) => {
                s.language = language;
                let lang = s.lang();
                self.speak(lang);
            }
        }
        let s = &self.store.settings;
        for (tween, on) in self.toggles.iter_mut().zip([s.signal, self.autostart, s.auto_update, s.hide_when_away]) {
            tween.go(on as u8 as f32, HOVER_MS);
        }
        if let (Some(from), Some(to)) = (chosen, ui::chosen(s, action))
            && from != to
        {
            let way = match self.slide {
                Some((before, _, way)) if before == to && way.running() => way.reversed(PAGE_MS),
                _ => {
                    let mut way = Tween::at(0.0);
                    way.go(1.0, PAGE_MS);
                    way
                }
            };
            self.slide = Some((from, to, way));
        }
        self.store.save();
        self.refresh();
        self.layout_widget();
        self.paint_flyout();
    }

    fn report(&self) -> String {
        // Phones and mice don't matter here. Headphones that never told their class have class 0.
        let devices = bluetooth::devices(false).into_iter().filter(|d| d.audio() || d.class == 0).collect();
        let hidden = self.view.level == Level::Away && self.store.settings.hide_when_away;
        report::write(&report::Facts {
            windows: shell::Windows::current(),
            adapter: self.radio.is_some(),
            headset: self.headset.as_ref().filter(|_| self.waiting != Waiting::Away || self.status.is_some()),
            status: self.status.zip(self.source),
            shown: (&self.view.title, &self.view.detail),
            devices,
            refusal: link::REFUSAL.load(Ordering::Relaxed),
            bar: self.taskbar.map(|b| (b.edge, b.thickness(), b.scale)),
            widget: match (self.widget, self.fit) {
                (None, _) => "not created",
                _ if hidden => "hidden in settings",
                (_, Fit::Full) => "full",
                (_, Fit::Percent) => "percentage only",
                (_, Fit::Icon) => "icon only",
            },
            language: self.gfx.tag,
            crash: report::last_crash(),
        })
    }

    fn show_list(&mut self, open: bool) {
        self.list.go(open as u8 as f32, PAGE_MS);
        let chosen = Action::Activity(self.store.settings.activity);
        self.pointer.focus = self.pointer.focus.map(|_| if open { chosen } else { Action::List(true) });
        self.pointer.hover = None;
        self.paint_flyout();
    }

    fn turn_page(&mut self, page: Page) {
        let back = page.depth() < self.page.depth();
        // With the keyboard the focus goes to the first button of a new page, and on the way back to where it came from.
        let focus = if back { self.page.opener() } else { Action::Back };
        self.start_turn(page);
        (self.before, self.page) = (self.page, page);
        self.pointer.focus = self.pointer.focus.map(|_| focus);
        self.pointer.hover = None;
        self.paint_flyout();
    }

    fn start_turn(&mut self, page: Page) {
        let Some(mut canvas) = self.flyout_canvas.take() else { return };
        if page == self.before && self.turning() {
            let height = (self.height_of(self.page) * canvas.scale).round() / canvas.scale;
            self.paint_page(&mut canvas, self.page, height);
            if let Some(turn) = &mut self.turn {
                turn.reverse(&canvas);
            }
        } else {
            // The last frame is the page that leaves.
            self.turn = Some(Turn::new(Way::Slide, page.depth() > self.page.depth(), &canvas));
        }
        self.flyout_canvas = Some(canvas);
    }

    /// A click on the version. Where the program can't replace itself, the page with the releases has to do.
    fn ask_for_update(&mut self) {
        match (&self.updater, &self.news) {
            (None, _) | (_, Some(News::Available(_))) => shell::open(PCWSTR(PROGRAM.releases().as_ptr())),
            (_, Some(News::Looking)) => {}
            (_, Some(News::Installed)) => self.restart_now(),
            (Some(updater), _) => {
                self.news = Some(updater.look());
                self.paint_flyout();
            }
        }
    }

    fn restart_now(&mut self) {
        self.restart = true;
        unsafe { PostQuitMessage(0) };
    }

    /// The new version is on the disk. It takes over when nobody will notice that the widget is gone for a moment.
    fn take_over(&mut self) {
        if let Some(news) = self.updater.as_ref().and_then(Updater::news) {
            let asked = self.news.replace(news) == Some(News::Looking);
            self.paint_flyout();
            // Whoever has asked waits for it.
            if asked && self.news == Some(News::Installed) && self.flyout_canvas.is_some() {
                return self.restart_now();
            }
        }
        if self.news != Some(News::Installed) {
            return;
        }
        // The signal about a low charge has just been given, a new start would repeat it.
        let warned = self.view.level == Level::Low && self.view.worn;
        if self.flyout_canvas.is_some() || warned || shell::fullscreen_app() {
            unsafe { SetTimer(Some(self.hub), TIMER_UPDATE, UPDATE_MS, None) };
        } else {
            self.restart_now();
        }
    }

    fn hit(&self, lparam: LPARAM) -> Option<Action> {
        let scale = self.taskbar.map_or(1.0, |b| b.scale);
        let (x, y) = (lparam.0 as i16 as f32 / scale, (lparam.0 >> 16) as i16 as f32 / scale);
        // A button inside a row wins over the row, and it is added later.
        self.hits.iter().rev().find(|h| h.rect.contains(x, y)).map(|h| h.action)
    }

    fn drag_volume(&mut self, lparam: LPARAM) {
        let volume = ui::volume_at(lparam.0 as i16 as f32 / self.taskbar.map_or(1.0, |b| b.scale));
        if volume != self.store.settings.volume {
            self.store.settings.volume = volume;
            self.paint_flyout();
        }
    }

    fn point(&mut self, hover: Option<Action>, pressed: bool) {
        if (self.pointer.hover, self.pointer.pressed) != (hover, pressed) {
            (self.pointer.hover, self.pointer.pressed) = (hover, pressed);
            self.paint_flyout();
        }
    }

    fn key(&mut self, key: VIRTUAL_KEY) {
        match key {
            VK_ESCAPE if self.list.target() > 0.5 => self.show_list(false),
            VK_ESCAPE if self.page != Page::Main => self.turn_page(self.page.parent()),
            VK_ESCAPE => self.close_flyout(),
            VK_LEFT | VK_RIGHT if self.pointer.focus == Some(Action::Volume) => {
                self.store.settings.change_volume(if key == VK_LEFT { -2.0 } else { 2.0 });
                self.act(Action::Volume);
            }
            VK_TAB | VK_DOWN | VK_UP | VK_RIGHT | VK_LEFT if !self.hits.is_empty() => {
                let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;
                // The room around an open list only closes it.
                let places: Vec<_> = self.hits.iter().map(|h| h.action).filter(|a| *a != Action::List(false)).collect();
                let count = places.len();
                let current = places.iter().position(|a| Some(*a) == self.pointer.focus);
                let next = match (current, matches!(key, VK_UP | VK_LEFT) || key == VK_TAB && shift) {
                    (None, _) => 0,
                    (Some(i), false) => (i + 1) % count,
                    (Some(i), true) => (i + count - 1) % count,
                };
                self.pointer.focus = Some(places[next]);
                self.paint_flyout();
            }
            VK_RETURN | VK_SPACE => {
                if let Some(action) = self.pointer.focus {
                    self.act(action);
                }
            }
            _ => {}
        }
    }

    fn click_widget(&mut self, page: Page) {
        if self.open.target() > 0.5 {
            self.close_flyout();
        } else {
            self.show_flyout(page, true);
        }
    }

    /// Every text on the screen is rebuilt by the `refresh` that follows.
    fn speak(&mut self, lang: Lang) {
        if self.gfx.lang() != lang {
            self.gfx.tag = lang.tag;
            self.widget_canvas = None;
            if let Some(canvas) = &self.flyout_canvas {
                self.flyout_canvas = Canvas::new(&self.gfx, canvas.width, canvas.height, canvas.scale).ok();
            }
        }
    }

    fn theme_changed(&mut self) {
        anim::ENABLED.store(shell::animations_enabled(), Ordering::Relaxed);
        self.theme = Theme::current();
        self.style_flyout();
        let lang = self.store.settings.lang();
        if self.gfx.lang() != lang {
            self.speak(lang);
            self.refresh();
        }
        self.paint_widget();
        self.paint_flyout();
    }
}

/// Which headphones to draw: the connected ones, or else the last known.
fn look_of(headset: Option<&Headset>, store: &Store) -> &'static Look {
    headset.map(|h| h.model.look).or_else(|| store.latest().map(|m| m.look)).unwrap_or(&OVER_EAR)
}

/// The taskbar as the drawing code sees it: no coordinates, units that don't depend on the scale.
fn look(bar: &Taskbar) -> Bar {
    Bar { thickness: bar.thickness() as f32 / bar.scale, vertical: bar.vertical() }
}

const WIDGET_CLASS: PCWSTR = w!("BudsBar.Widget");
const FLYOUT_CLASS: PCWSTR = w!("BudsBar.Flyout");

/// Moves or shortens the widget at the far end so that it doesn't cover strangers: the row that grows from the clock
/// doesn't see it there. It never joins that row because of them: they would make room there, the far end would
/// get free, and everybody would jump back and forth. `spot` is the look and the end from `far_slot`.
fn clear_of(
    guests: &[Guest],
    taken: &[Button],
    tray_at: i32,
    spot: (usize, i32),
    lengths: &[i32],
    margin: i32,
) -> (usize, i32) {
    let (start, end) = (spot.1 - lengths[spot.0], spot.1);
    // An invisible window over much of the taskbar is not a widget.
    let widest = tray_at / 3;
    let widgets = || guests.iter().filter(|g| g.end - g.start <= widest);
    let covers = widgets().any(|g| g.rank.is_none() && g.start < end && start < g.end);
    if !covers || spot == neighbors::slot(taken, tray_at, lengths, margin) {
        return spot;
    }
    let from = taken.iter().filter(|b| b.start < start).map(|b| b.end).fold(0, i32::max);
    let until = taken.iter().filter(|b| b.start >= end).map(|b| b.start).fold(tray_at, i32::min);
    // Those that stand at this end and come later make room themselves.
    let stays = |g: &&Guest| g.rank.is_none_or(|rank| !rank.corner) && from < g.end && g.start < until;
    let mut stops: Vec<_> = widgets().filter(stays).map(|g| (g.start, g.end)).collect();
    stops.push((until, until));
    stops.sort();
    let mut free = from;
    for (stop, next) in stops {
        // Behind a stranger on the way to the clock, a gap where a widget would fit is most likely a place in the row
        // that is about to close, or is taken by a window floating over the taskbar, which is not among the guests.
        let row = if free > from && until == tray_at { widest } else { 0 };
        let fits = |length: &i32| stop - free >= length + 2 * margin + row;
        if let Some(fit) = (spot.0..lengths.len()).find(|fit| fits(&lengths[*fit])) {
            let length = lengths[fit];
            return (fit, start.clamp(free + margin, stop - margin - length) + length);
        }
        free = free.max(next);
    }
    let last = lengths.len() - 1;
    (last, from + margin + lengths[last])
}

unsafe extern "system" fn on_shell_moved(_: HWINEVENTHOOK, _: u32, window: HWND, object: i32, _: i32, _: u32, _: u32) {
    if object != OBJID_WINDOW.0 {
        return;
    }
    with(|app| {
        let guest = app.guests.iter().any(|g| g.window == window.0 as isize);
        if guest || app.taskbar.is_some_and(|b| window == b.tray || window == b.window) {
            let _ = unsafe { PostMessageW(Some(app.hub), WM_LAYOUT, WPARAM(0), LPARAM(0)) };
        }
    });
}

unsafe extern "system" fn hub_proc(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    with(|app| match msg {
        WM_LINK => app.receive(),
        WM_LAYOUT | WM_DISPLAYCHANGE | WM_DPICHANGED => app.moved(),
        WM_OPEN => app.show_flyout(Page::Main, wparam.0 == 0),
        WM_NEIGHBORS => app.neighbors_changed(),
        WM_UPDATE => app.take_over(),
        WM_TIMER if wparam.0 == TIMER_UPDATE => app.take_over(),
        WM_TIMER if wparam.0 == TIMER_FORECAST => app.refresh(),
        WM_TIMER if wparam.0 == TIMER_NEIGHBORS => app.ask_neighbors(),
        // Don't close the window under the mouse: someone is reading it.
        WM_TIMER if wparam.0 == TIMER_AUTOCLOSE && app.pointer.hover.is_none() => app.close_flyout(),
        WM_TIMER if wparam.0 == TIMER_COPIED => {
            let _ = unsafe { KillTimer(Some(window), TIMER_COPIED) };
            app.copied = false;
            app.paint_flyout();
        }
        WM_SETTINGCHANGE | WM_DWMCOLORIZATIONCOLORCHANGED => app.theme_changed(),
        WM_DEVICECHANGE => match radio::radio_event(wparam, lparam) {
            Some(RadioEvent::Link) => drop(app.wake.send(())),
            Some(RadioEvent::AdapterAdded) => {
                app.radio = RadioWatch::new(window);
                let _ = app.wake.send(());
            }
            Some(RadioEvent::AdapterGone) => app.radio = None,
            None => {}
        },
        _ if msg == app.taskbar_created => {
            app.attach();
            app.layout_widget();
        }
        _ if msg == app.shell_hook && matches!(wparam.0 as u32, HSHELL_WINDOWCREATED | HSHELL_WINDOWDESTROYED) => {
            app.ask_neighbors_soon();
        }
        _ => {}
    });
    unsafe { DefWindowProcW(window, msg, wparam, lparam) }
}

fn track_leave(window: HWND) {
    let mut track = TRACKMOUSEEVENT {
        cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: TME_LEAVE,
        hwndTrack: window,
        dwHoverTime: 0,
    };
    let _ = unsafe { TrackMouseEvent(&mut track) };
}

unsafe extern "system" fn widget_proc(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        // A click doesn't take the focus from what is open.
        WM_MOUSEACTIVATE => return LRESULT(MA_NOACTIVATE as isize),
        WM_MOUSEMOVE => {
            with(|app| {
                if app.widget_hover.target() == 0.0 {
                    track_leave(window);
                    app.widget_hover.go(1.0, HOVER_MS);
                }
            });
            return LRESULT(0);
        }
        WM_MOUSELEAVE => {
            with(|app| {
                app.widget_press.go(0.0, LEAVE_MS);
                app.widget_hover.go(0.0, LEAVE_MS);
                app.paint_widget();
            });
            return LRESULT(0);
        }
        WM_LBUTTONDOWN => {
            with(|app| {
                app.widget_press.go(1.0, PRESS_MS);
                app.paint_widget();
            });
            return LRESULT(0);
        }
        WM_LBUTTONUP => {
            with(|app| {
                if app.widget_press.target() > 0.0 {
                    app.widget_press.go(0.0, LEAVE_MS);
                    app.click_widget(Page::Main);
                    app.paint_widget();
                }
            });
            return LRESULT(0);
        }
        // The right button goes straight to the settings.
        WM_RBUTTONUP => {
            with(|app| app.click_widget(Page::Settings));
            return LRESULT(0);
        }
        _ if msg == neighbors::moved_message() => {
            with(App::moved);
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(window, msg, wparam, lparam) }
}

unsafe extern "system" fn flyout_proc(window: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ERASEBKGND => return LRESULT(1),
        // Only the compositor needs the frame: it takes no space and can't be dragged.
        WM_NCCALCSIZE => return LRESULT(0),
        WM_NCHITTEST => return LRESULT(HTCLIENT as isize),
        // The old frame would be drawn into the window and shine through: a stripe for every step it grows.
        WM_NCPAINT => return LRESULT(0),
        // Windows turns the blur off for inactive windows, and the signal opens this one without focus.
        // -1 is there for the same frame.
        WM_NCACTIVATE => return unsafe { DefWindowProcW(window, msg, WPARAM(1), LPARAM(-1)) },
        WM_ACTIVATE => {
            if wparam.0 as u32 & 0xFFFF == WA_INACTIVE {
                with(App::close_flyout);
            } else {
                // The signal opened the window by itself, but now it is in use.
                with(|app| unsafe { KillTimer(Some(app.hub), TIMER_AUTOCLOSE) });
            }
        }
        WM_MOUSEMOVE => {
            with(|app| {
                track_leave(window);
                if app.captured == Some(Action::Volume) {
                    if wparam.0 & MK_LBUTTON != 0 {
                        return app.drag_volume(lparam);
                    }
                    // Another window took the mouse away, and the button went up there.
                    app.captured = None;
                    app.store.save();
                }
                let hover = app.hit(lparam);
                let hover = hover.filter(|h| app.captured.is_none_or(|c| c == *h));
                app.point(hover, app.captured.is_some());
            });
        }
        WM_MOUSELEAVE => {
            with(|app| app.point(None, false));
        }
        WM_LBUTTONDOWN => {
            with(|app| {
                app.pointer.focus = None;
                app.captured = app.hit(lparam);
                unsafe { SetCapture(window) };
                app.point(app.captured, true);
                if app.captured == Some(Action::Volume) {
                    app.drag_volume(lparam);
                }
            });
        }
        WM_LBUTTONUP => {
            with(|app| {
                let _ = unsafe { ReleaseCapture() };
                let target = app.captured.take();
                // The slider may be let go anywhere.
                let target = target.filter(|a| *a == Action::Volume || app.hit(lparam) == Some(*a));
                app.point(app.hit(lparam), false);
                if let Some(action) = target {
                    app.act(action);
                }
            });
        }
        WM_KEYDOWN => {
            with(|app| app.key(VIRTUAL_KEY(wparam.0 as u16)));
        }
        _ => {}
    }
    unsafe { DefWindowProcW(window, msg, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: [i32; 3] = [100, 70, 38];

    /// Apps from the edge up to `apps`, the clock at 1600.
    fn place(apps: i32, strangers: &[(i32, i32)]) -> (usize, i32) {
        let taken = [Button { start: 0, end: apps, app: true }];
        let guest = |&(start, end): &(i32, i32)| Guest { window: 1, process: 1, thread: 1, start, end, rank: None };
        let strangers: Vec<_> = strangers.iter().map(guest).collect();
        let spot = neighbors::far_slot(&taken, 1600, &SIZES, 4, 44);
        clear_of(&strangers, &taken, 1600, spot, &SIZES, 4)
    }

    #[test]
    fn keeps_clear_of_strangers_at_the_far_end() {
        assert_eq!(place(500, &[]), (0, 644));
        assert_eq!(place(500, &[(900, 1200)]), (0, 644), "far away");
        assert_eq!(place(500, &[(0, 1600)]), (0, 644), "an invisible window over the whole taskbar");
        assert_eq!(place(500, &[(620, 900)]), (0, 616), "gives up the room for one more button first");
        assert_eq!(place(500, &[(590, 900)]), (1, 586), "then gets shorter");
        assert_eq!(place(500, &[(510, 700)]), (0, 804), "goes behind one that stands by the apps");
    }

    #[test]
    fn does_not_leave_for_the_clock_because_of_strangers() {
        assert_eq!(place(1000, &[(1020, 1300), (1300, 1600)]), (2, 1042), "no room at all");
        assert_eq!(place(1000, &[(1020, 1300), (1300, 1450)]), (2, 1042), "a gap in the row by the clock");
        // Apps leave no room at the far end, so it stands by the clock, and there strangers go around it.
        assert_eq!(place(1490, &[(1500, 1590)]), (0, 1600));
    }
}
