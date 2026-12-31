//! Films the interface for the README: the same drawing code, timings and clicks as in the program, frame by frame.
//! Nothing is taken from the screen, so there is no foreign cursor and no windows of other people in it.
//!   cargo run --release --example film -- <scale> <round|square> <en|ru|...> [ad|widget] > frames.bgra
//! With `ad` it is the short part for `promo/ad`, and the times of its scenes and clicks go to stderr too.
//! With `widget` it is one transparent picture of the widget under the mouse, for the same ad.
//! The size of a frame goes to stderr. Sixty frames a second, BGRA with premultiplied alpha.

mod shared;

use budsbar::anim::spring;
use budsbar::forecast::Forecast;
use budsbar::gfx::{Canvas, Color, Gfx, Image, Rect};
use budsbar::lang::{Lang, Speaks};
use budsbar::models::recognize;
use budsbar::refill::Refilled;
use budsbar::settings::{Activity, Percents, Settings, parse_curve};
use budsbar::status::{LEFT, Placement, RIGHT, Status, Unit};
use budsbar::theme::Theme;
use budsbar::turn::{self, Place, Way};
use budsbar::ui::{self, Action, Bar, Fit, Glow, Hit, Morph, Motion, Notes, Pointer, Press, Sheet, Slide, Toggles};
use budsbar::view::{self, View, Waiting};
use budsbar::wear::{Mark, Wear};
use shared::Picture;
use std::io::Write;
use windows::core::Result;

const FPS: f32 = 60.0;
const MINE: &str = "Galaxy Buds2 Pro";
/// Earbuds that look nothing like each other.
const MODELS: [&str; 6] =
    ["AirPods Pro", "Galaxy Buds Live", "Powerbeats Pro 2", "Nothing Ear", "LinkBuds", "HUAWEI FreeClip"];
const NOTHING: Color = Color(0.0, 0.0, 0.0, 0.0);
const WHITE: Color = Color(1.0, 1.0, 1.0, 1.0);

/// The frame, in the units of the interface. The window has room for the tallest page.
const MARGIN: f32 = 28.0;
const GAP: f32 = 12.0;
const BAR: f32 = 48.0;
const WIDTH: f32 = ui::WIDTH + 2.0 * MARGIN;
const FLOOR: f32 = MARGIN + ui::TALLEST;
const HEIGHT: f32 = FLOOR + GAP + BAR;

/// The timings of the program, see `app.rs`.
const OPEN_MS: f32 = 260.0;
const CLOSE_MS: f32 = 140.0;
const PAGE_MS: f32 = 220.0;
const BARS_MS: f32 = 700.0;
const HOVER_MS: f32 = 120.0;
const LEAVE_MS: f32 = 220.0;
const PRESS_MS: f32 = 80.0;
const CHANGE_MS: f32 = 360.0;
const TOLD_MS: f32 = 110.0;

/// A battery about three years old: holds evenly and falls off a cliff at the end.
const CURVES: [&str; 3] = [
    "40/0.6 40/1.1 38/2 28/2 27/2 27/2 26/2 26/2 29/2 31/2",
    "40/0.5 40/0.9 36/2 30/2 30/2 29/2 27/2 27/2 31/2 33/2",
    "40/7 40/9 40/11 40/11 40/11 40/11 40/11 40/11 40/11 40/11",
];

/// The same movement as `anim::Tween`, but by the clock of the film.
#[derive(Clone, Copy)]
struct Tween {
    from: f32,
    to: f32,
    start: f32,
    ms: f32,
    heavy: bool,
}

impl Tween {
    fn at(value: f32) -> Self {
        Self { from: value, to: value, start: 0.0, ms: 0.0, heavy: false }
    }

    fn go(&mut self, to: f32, ms: f32, now: f32) {
        if to != self.to {
            *self = Self { from: self.value(now), to, start: now, ms, heavy: false };
        }
    }

    fn glide(&mut self, to: f32, ms: f32, now: f32) {
        if to != self.to {
            self.go(to, ms, now);
            self.heavy = true;
        }
    }

    fn running(&self, now: f32) -> bool {
        (now - self.start) * 1000.0 < self.ms
    }

    /// From 0 to 1, starting now.
    fn way(ms: f32, now: f32) -> Self {
        Self { from: 0.0, to: 1.0, start: now, ms, heavy: false }
    }

    fn value(&self, now: f32) -> f32 {
        let t = if self.ms <= 0.0 { 1.0 } else { ((now - self.start) * 1000.0 / self.ms).clamp(0.0, 1.0) };
        let way = if self.heavy { spring(t) } else { 1.0 - (1.0 - t).powi(4) };
        self.from + (self.to - self.from) * way
    }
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
    fn footer(self) -> bool {
        matches!(self, Page::Main | Page::Usage | Page::Settings)
    }

    fn depth(self) -> u8 {
        match self {
            Page::Main => 0,
            Page::Usage | Page::Settings => 1,
            Page::Widget | Page::Languages => 2,
        }
    }
}

struct Film<W: Write> {
    out: W,
    scale: f32,
    round: bool,
    gfx: Gfx,
    home: Lang,
    now: f32,
    /// What the headphones report.
    name: &'static str,
    status: Option<Status>,
    refilled: Option<Refilled>,
    /// Minutes since midnight.
    clock: f32,
    forecast: Forecast,
    wear: Wear,
    settings: Settings,
    dark: bool,
    /// The last frame of the other theme fades away over the new one.
    fading: Option<(Picture, Tween)>,
    view: View,
    /// What was seen before while `change` goes from 0 to 1.
    was: Option<View>,
    change: Tween,
    /// Hours go by in seconds: only a new state is worth a transition, not every percent.
    lapse: bool,
    page: Page,
    before: Page,
    /// How deep the window is, see `turn`.
    turn: Tween,
    settled: bool,
    height: Tween,
    open: Tween,
    bars: Tween,
    list: Tween,
    over: Tween,
    down: Tween,
    glow: Vec<(Action, Tween, Tween)>,
    slide: Option<(Action, Action, Tween)>,
    told: (Option<usize>, Option<usize>, Tween),
    cursor: (f32, f32),
    pressed: bool,
    /// Clickable areas in the coordinates of the film.
    hits: Vec<Hit>,
    button: Rect,
}

fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let scale = args.next().and_then(|a| a.parse().ok()).unwrap_or(2.5);
    let round = args.next().is_none_or(|a| a != "square");
    let lang = args.next().map_or(Lang::ENGLISH, |tag| Lang::find(&tag).expect("a language from src/lang"));
    let part = args.next();
    let mut film = Film::new(std::io::BufWriter::new(std::io::stdout().lock()), scale, round, lang)?;
    match part.as_deref() {
        Some("ad") => film.play_ad(),
        Some("widget") => film.shoot_widget(),
        _ => film.play(),
    }
}

fn pair(left: u8, right: u8, placement: Placement) -> Status {
    let unit = |percent| Unit { percent, placement, charging: placement == Placement::InCase };
    Status::pair(unit(left), unit(right), Some(64))
}

impl<W: Write> Film<W> {
    fn new(out: W, scale: f32, round: bool, lang: Lang) -> Result<Self> {
        let model = recognize(MINE, 0, None).unwrap();
        let forecast = Forecast::new(model.hours, CURVES.map(parse_curve));
        let mark = |month, minutes: [f32; 3]| Mark { month, minutes: minutes.map(Some) };
        let settings = Settings::default();
        let status = Some(pair(80, 78, Placement::Worn));
        let mut film = Self {
            out,
            scale,
            round,
            gfx: Gfx::new(lang.tag)?,
            home: lang,
            now: 0.0,
            name: MINE,
            clock: 21.0 * 60.0 + 40.0,
            refilled: None,
            wear: Wear { marks: vec![mark(680, [300.0, 300.0, 1500.0]), mark(692, [264.0, 285.0, 1390.0])] },
            view: view::build(&view::Input {
                lang,
                look: model.look,
                waiting: Waiting::Away,
                status: None,
                estimate: None,
                case: None,
                last_seen: None,
                refilled: None,
                wear: None,
                forecast: &forecast,
                settings: &settings,
                now: 0.0,
                clock: 0.0,
                tell: |_| String::new(),
            }),
            was: None,
            change: Tween::at(1.0),
            lapse: false,
            status,
            forecast,
            settings,
            dark: true,
            fading: None,
            page: Page::Main,
            before: Page::Main,
            turn: Tween::at(0.0),
            settled: false,
            height: Tween::at(0.0),
            open: Tween::at(0.0),
            bars: Tween::at(1.0),
            list: Tween::at(0.0),
            over: Tween::at(0.0),
            down: Tween::at(0.0),
            glow: Vec::new(),
            slide: None,
            told: (None, None, Tween::at(1.0)),
            cursor: (WIDTH - 62.0, HEIGHT - 20.0),
            pressed: false,
            hits: Vec::new(),
            button: Rect::new(0.0, 0.0, 0.0, 0.0),
        };
        film.refresh();
        // Nothing was there before the first frame.
        (film.was, film.height) = (None, Tween::at(film.page_height()));
        let size = film.size();
        eprintln!("{}x{}", size.0, size.1);
        Ok(film)
    }

    // ------------------------------------------------------------ the scenario

    fn play(&mut self) -> Result<()> {
        let start = self.cursor;
        self.wait(0.35)?;

        // The window.
        self.move_to(self.middle_of_widget(), 0.45)?;
        self.click()?;
        self.wait(1.2)?;

        // The chart and what stands behind its bars.
        self.press(Action::OpenUsage)?;
        self.wait(0.75)?;
        self.point(Action::Band(9))?;
        self.wait(0.1)?;
        let end = self.center(Action::Band(0));
        self.move_to(end, 1.3)?;
        self.wait(0.5)?;
        self.press(Action::Back)?;

        // The look of the widget.
        self.press(Action::OpenSettings)?;
        self.wait(0.25)?;
        self.press(Action::OpenWidget)?;
        self.press(Action::Percents(Percents::Both))?;
        self.wait(0.3)?;
        self.press(Action::Back)?;

        // The languages.
        self.press(Action::OpenLanguages)?;
        self.wait(0.15)?;
        for lang in [Lang::find("de"), Lang::find("ja"), Some(self.home)] {
            self.press(Action::Language(lang))?;
            self.wait(0.3)?;
        }
        self.press(Action::Back)?;

        // Not only time: episodes, games and the rest.
        self.press(Action::InTime(false))?;
        self.press(Action::List(true))?;
        self.wait(0.3)?;
        self.press(Action::Activity(Activity::Episode))?;
        self.wait(0.15)?;
        self.press(Action::Back)?;
        self.move_to(start, 0.4)?;
        self.wait(0.6)?;

        // An evening in three seconds: the time goes at the pace that the forecast tells.
        self.drain(12, 3.0)?;
        self.wait(1.1)?;

        // Into the case, and the lid closes.
        let clock = self.clock;
        let (left, right) = self.charge();
        self.over_time(1.3, |film, t| {
            let add = (t * 26.0) as u8;
            film.status = Some(pair(left + add, right + add, Placement::InCase));
            film.refilled = Some(Refilled { percents: [left + add, right + add], minutes: Some(66.0 - 18.0 * t) });
            film.clock = clock + 18.0 * t;
        })?;
        self.wait(0.5)?;
        self.over_time(1.5, |film, t| {
            film.status = None;
            let percents = [left, right].map(|p| p + 26 + (t * 47.0) as u8);
            film.refilled = Some(Refilled { percents, minutes: Some(48.0 - 34.0 * t) });
            film.clock = clock + 18.0 + 34.0 * t;
        })?;
        self.wait(0.5)?;

        // The light theme and other headphones: every model has a picture of its own.
        self.refilled = None;
        self.clock = 18.0 * 60.0 + 5.0;
        self.repaint(false, |film| {
            film.name = MODELS[0];
            film.status = Some(pair(90, 80, Placement::Worn));
        })?;
        self.wait(1.0)?;
        for name in &MODELS[1..] {
            self.name = name;
            self.refresh();
            self.wait(0.75)?;
        }
        for name in ["WH-1000XM5", "Nothing Headphone (1)"] {
            self.name = name;
            self.status = Some(Status::whole(70));
            self.refresh();
            self.wait(0.9)?;
        }

        // Back to the first frame.
        self.repaint(true, |film| {
            film.name = MINE;
            film.status = Some(pair(80, 78, Placement::Worn));
            film.settings = Settings::default();
            film.clock = 21.0 * 60.0 + 40.0;
        })?;
        self.wait(0.6)?;
        self.open.go(0.0, CLOSE_MS, self.now);
        self.wait(0.7)
    }

    /// Only what the ad shows: the window, the chart and other headphones.
    fn play_ad(&mut self) -> Result<()> {
        let start = self.cursor;
        self.charge_of_ad();
        self.mark("window");
        self.wait(0.3)?;
        self.move_to(self.middle_of_widget(), 0.45)?;
        self.click()?;
        self.wait(2.0)?;

        self.mark("chart");
        self.press(Action::OpenUsage)?;
        self.wait(0.6)?;
        self.point(Action::Band(9))?;
        let end = self.center(Action::Band(0));
        self.move_to(end, 1.4)?;
        self.wait(1.0)?;
        self.press(Action::Back)?;

        self.mark("models");
        self.move_to(start, 0.3)?;
        for name in MODELS {
            self.name = name;
            self.refresh();
            self.wait(0.42)?;
        }
        for name in ["WH-1000XM5", "Nothing Headphone (1)"] {
            self.name = name;
            self.status = Some(Status::whole(70));
            self.refresh();
            self.wait(0.6)?;
        }
        self.mark("end");
        Ok(())
    }

    /// The same charge as Windows shows in promo/ad/settings.js.
    fn charge_of_ad(&mut self) {
        self.status = Some(pair(70, 68, Placement::Worn));
        self.refresh();
        self.was = None;
    }

    fn shoot_widget(&mut self) -> Result<()> {
        self.charge_of_ad();
        let bar = Bar { thickness: BAR, vertical: false };
        let (s, theme) = (self.scale, Theme::new(true, None));
        let length = ui::widget_length(&self.gfx, self.morph(), bar, Fit::Full);
        let mut c = Canvas::new(&self.gfx, (length * s).ceil() as i32, (BAR * s).round() as i32, s)?;
        let press = Press { hover: 1.0, down: 0.0 };
        c.paint(NOTHING, |c| ui::widget(c, self.morph(), &theme, bar, Fit::Full, press));
        let mut picture = Picture::from(&c);
        // PNG wants colors that are not multiplied by the alpha.
        for [b, g, r, a] in &mut picture.pixels {
            for v in [b, g, r] {
                *v = (*v as u32 * 255 / (*a).max(1) as u32).min(255) as u8;
            }
        }
        eprintln!("widget {}x{}", picture.width, picture.height);
        self.out.write_all(picture.pixels.as_flattened()).expect("somebody reads the picture");
        Ok(())
    }

    fn mark(&self, scene: &str) {
        eprintln!("{scene} {:.3}", self.now);
    }

    /// The charge goes down to this percent.
    fn drain(&mut self, to: u8, seconds: f32) -> Result<()> {
        let (left, right) = self.charge();
        let rates = [LEFT, RIGHT].map(|side| self.forecast.stretches(side).map(|s| s.minutes / 10.0));
        // Minutes from this charge down to another one.
        let spent =
            |side: usize, from: u8, to: u8| -> f32 { (to..from).map(|p| rates[side][(p as usize / 10).min(9)]).sum() };
        let whole = spent(RIGHT, right, to);
        let clock = self.clock;
        let after = move |side: usize, from: u8, minutes: f32| {
            (0..=from).find(|&p| spent(side, from, p) <= minutes).unwrap_or(from)
        };
        let marks: Vec<(u8, u8)> = (0..=(seconds * FPS) as usize)
            .map(|i| {
                let minutes = whole * i as f32 / (seconds * FPS);
                (after(LEFT, left, minutes), after(RIGHT, right, minutes).max(to))
            })
            .collect();
        self.over_time(seconds, move |film, t| {
            let (left, right) = marks[(t * (marks.len() - 1) as f32) as usize];
            film.status = Some(pair(left, right, Placement::Worn));
            film.clock = clock + whole * t;
        })
    }

    fn charge(&self) -> (u8, u8) {
        let mut units = self.status.as_ref().unwrap().units().map(|(_, u)| u.percent);
        (units.next().unwrap(), units.next().unwrap())
    }

    // ------------------------------------------------------------ the hand

    fn middle_of_widget(&self) -> (f32, f32) {
        (WIDTH / 2.0 + 14.0, FLOOR + GAP + BAR / 2.0 + 4.0)
    }

    fn center(&self, action: Action) -> (f32, f32) {
        let hit = self.hits.iter().find(|h| h.action == action).unwrap_or_else(|| panic!("no {action:?} here"));
        let r = hit.rect;
        // A long row is pressed on its text, not in the empty middle.
        (r.x + (r.w / 2.0).min(60.0), r.y + r.h / 2.0 + 2.0)
    }

    fn point(&mut self, action: Action) -> Result<()> {
        let to = self.center(action);
        let far = (to.0 - self.cursor.0).hypot(to.1 - self.cursor.1);
        self.move_to(to, 0.2 + far / 1000.0)
    }

    fn press(&mut self, action: Action) -> Result<()> {
        self.point(action)?;
        self.wait(0.05)?;
        self.click()?;
        self.wait(0.22)
    }

    fn move_to(&mut self, to: (f32, f32), seconds: f32) -> Result<()> {
        let from = self.cursor;
        self.over_time(seconds, move |film, t| {
            let t = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
            film.cursor = (from.0 + (to.0 - from.0) * t, from.1 + (to.1 - from.1) * t);
        })
    }

    fn click(&mut self) -> Result<()> {
        self.mark("click");
        self.pressed = true;
        self.wait(0.08)?;
        self.pressed = false;
        let on = |r: &Rect| r.contains(self.cursor.0, self.cursor.1);
        if on(&self.button) {
            self.open.go(1.0, OPEN_MS, self.now);
        } else if let Some(action) = self.hits.iter().rev().find(|h| on(&h.rect)).map(|h| h.action) {
            self.act(action);
        }
        Ok(())
    }

    fn act(&mut self, action: Action) {
        let chosen = ui::chosen(&self.settings, action);
        match action {
            Action::OpenUsage => {
                self.bars = Tween::at(0.0);
                self.bars.go(1.0, BARS_MS, self.now);
                self.turn_page(Page::Usage);
            }
            Action::OpenSettings => self.turn_page(Page::Settings),
            Action::OpenWidget => self.turn_page(Page::Widget),
            Action::OpenLanguages => self.turn_page(Page::Languages),
            Action::Back => self.turn_page(if self.page.depth() == 2 { Page::Settings } else { Page::Main }),
            Action::InTime(on) => self.settings.in_time = on,
            Action::List(open) => self.list.go(open as u8 as f32, PAGE_MS, self.now),
            Action::Activity(activity) => {
                self.settings.activity = activity;
                self.list.go(0.0, PAGE_MS, self.now);
            }
            Action::Percents(percents) => self.settings.percents = percents,
            Action::Language(lang) => {
                self.settings.language = lang;
                self.gfx.tag = lang.unwrap_or(self.home).tag;
            }
            _ => {}
        }
        if let (Some(from), Some(to)) = (chosen, ui::chosen(&self.settings, action))
            && from != to
        {
            self.slide = Some((from, to, Tween::way(PAGE_MS, self.now)));
        }
        self.refresh();
    }

    fn turn_page(&mut self, page: Page) {
        let deeper = page.depth() > self.page.depth();
        self.turn = Tween::at(!deeper as u8 as f32);
        self.turn.glide(deeper as u8 as f32, Way::Slide.ms(), self.now);
        (self.before, self.page) = (self.page, page);
    }

    // ------------------------------------------------------------ frames

    fn wait(&mut self, seconds: f32) -> Result<()> {
        for _ in 0..(seconds * FPS).round() as usize {
            self.shoot()?;
        }
        Ok(())
    }

    fn over_time(&mut self, seconds: f32, change: impl Fn(&mut Self, f32)) -> Result<()> {
        let count = (seconds * FPS).round() as usize;
        for i in 1..=count {
            change(self, i as f32 / count as f32);
            self.lapse = true;
            self.refresh();
            self.lapse = false;
            self.shoot()?;
        }
        Ok(())
    }

    fn repaint(&mut self, dark: bool, change: impl Fn(&mut Self)) -> Result<()> {
        let old = self.draw()?;
        let mut fade = Tween::at(1.0);
        fade.go(0.0, 450.0, self.now);
        self.fading = Some((old, fade));
        self.dark = dark;
        change(self);
        self.refresh();
        (self.was, self.height) = (None, Tween::at(self.page_height()));
        Ok(())
    }

    fn refresh(&mut self) {
        let model = recognize(self.name, 0, None).unwrap();
        let view = view::build(&view::Input {
            lang: self.gfx.lang(),
            look: model.look,
            waiting: Waiting::Away,
            status: self.status.as_ref(),
            estimate: self.status.as_ref().and_then(|s| self.forecast.estimate(s, 0.0)),
            case: Some(64),
            last_seen: None,
            refilled: self.refilled,
            wear: Some(&self.wear),
            forecast: &self.forecast,
            settings: &self.settings,
            now: 0.0,
            clock: self.clock,
            tell: |minutes| format!("{:02}:{:02}", minutes / 60 % 24, minutes % 60),
        });
        if view != self.view && !(self.lapse && view.level == self.view.level) {
            let done = self.change.value(self.now);
            self.was = Some(self.was.take().map_or_else(|| self.view.clone(), |was| was.toward(&self.view, done)));
            self.change = Tween::way(CHANGE_MS, self.now);
        }
        self.view = view;
    }

    fn morph(&self) -> Morph<'_> {
        Morph { from: self.was.as_ref(), to: &self.view, done: self.change.value(self.now) }
    }

    /// The same as `App::follow_pointer`.
    fn follow(&mut self, hover: Option<Action>) {
        let now = self.now;
        if let Some(action) = hover.filter(|h| !self.glow.iter().any(|g| g.0 == *h)) {
            self.glow.push((action, Tween::at(0.0), Tween::at(0.0)));
        }
        for (action, light, press) in &mut self.glow {
            let here = hover == Some(*action);
            light.go(here as u8 as f32, if here { HOVER_MS } else { LEAVE_MS }, now);
            press.go((here && self.pressed) as u8 as f32, PRESS_MS, now);
        }
        self.glow.retain(|(_, light, _)| light.to > 0.0 || light.value(now) > 0.0);
        let band = ui::band(Pointer { hover, ..Default::default() });
        if band != self.told.1 {
            let hurry = self.told.2.value(now) < 1.0;
            let way = if hurry { Tween::at(1.0) } else { Tween::way(TOLD_MS, now) };
            self.told = (self.told.1, band, way);
        }
    }

    fn page_height(&self) -> f32 {
        self.height_of(self.page)
    }

    fn height_of(&self, page: Page) -> f32 {
        match page {
            Page::Main => ui::main_height(&self.view),
            Page::Usage => ui::usage_height(self.view.usage.as_ref().unwrap()),
            Page::Settings => ui::settings_height(true),
            Page::Widget => ui::widget_height(None),
            Page::Languages => ui::LANGUAGES_HEIGHT,
        }
    }

    fn size(&self) -> (i32, i32) {
        // Video needs even sides.
        let even = |v: f32| (v * self.scale / 2.0).round() as i32 * 2;
        (even(WIDTH), even(HEIGHT))
    }

    fn shoot(&mut self) -> Result<()> {
        let mut frame = self.draw()?;
        if let Some((old, fade)) = &self.fading {
            let part = (fade.value(self.now) * 256.0) as u32;
            for (new, old) in frame.pixels.iter_mut().zip(&old.pixels) {
                *new = std::array::from_fn(|i| ((new[i] as u32 * (256 - part) + old[i] as u32 * part) / 256) as u8);
            }
            if part == 0 {
                self.fading = None;
            }
        }
        cursor(&mut frame, self.cursor, self.scale);
        if self.round {
            let mut c = Canvas::new(&self.gfx, frame.width as i32, frame.height as i32, self.scale)?;
            c.paint(NOTHING, |c| c.fill(Rect::new(0.0, 0.0, WIDTH, HEIGHT), 10.0, WHITE));
            frame.cut_out(&c);
        }
        // Whoever reads the frames may have seen enough.
        if self.out.write_all(frame.pixels.as_flattened()).is_err() {
            std::process::exit(0);
        }
        self.now += 1.0 / FPS;
        Ok(())
    }

    fn draw(&mut self) -> Result<Picture> {
        let theme = Theme::new(self.dark, None);
        let (field, taskbar, sheet) =
            if self.dark { (0x111317, 0x202020, 0x2B2B2B) } else { (0xDDE1E9, 0xF3F3F3, 0xF7F7F7) };
        let [field, taskbar, sheet] = [field, taskbar, sheet].map(|c| Color::hex(c, 1.0));
        let (s, now) = (self.scale, self.now);
        let px = |v: f32| (v * s).round() as i32;
        let (w, h) = self.size();
        let mut c = Canvas::new(&self.gfx, w, h, s)?;
        c.paint(field, |_| {});
        let mut frame = Picture::from(&c);

        let open = self.open.value(now);
        self.hits.clear();
        if open > 0.0 {
            if self.turn.running(now) {
                self.height.glide(self.page_height(), Way::Slide.ms(), now);
            } else {
                self.height.go(self.page_height(), PAGE_MS, now);
            }
            self.settled = self.turn.running(now) || self.settled && self.height.running(now);
            let height = (self.height.value(now) * s).round() / s;
            let top = FLOOR - height + (1.0 - open) * (height + GAP);
            let (window, hits) = self.window(&theme, sheet, height, top)?;
            overlay(&mut frame, &window, px(MARGIN), px(top));
            self.hits = hits;
        }

        // The taskbar covers the window that slides out from behind it.
        let bar = Bar { thickness: BAR, vertical: false };
        let y = px(FLOOR + GAP);
        let mut c = Canvas::new(&self.gfx, w, h - y, s)?;
        c.paint(taskbar, |c| c.fill(Rect::new(0.0, 0.0, WIDTH, 1.0), 0.0, theme.text.fade(0.08)));
        overlay(&mut frame, &Picture::from(&c), 0, y);
        let length = ui::widget_length(&self.gfx, self.morph(), bar, Fit::Full);
        self.button = Rect::new((WIDTH - length) / 2.0, FLOOR + GAP, length, BAR);
        let hover = self.button.contains(self.cursor.0, self.cursor.1);
        self.over.go(hover as u8 as f32, if hover { HOVER_MS } else { LEAVE_MS }, now);
        let down = hover && self.pressed;
        self.down.go(down as u8 as f32, if down { PRESS_MS } else { LEAVE_MS }, now);
        let press = Press { hover: self.over.value(now).max(self.open.to), down: self.down.value(now) };
        let mut c = Canvas::new(&self.gfx, (length * s).ceil() as i32, px(BAR), s)?;
        c.paint(NOTHING, |c| ui::widget(c, self.morph(), &theme, bar, Fit::Full, press));
        let widget = Picture::from(&c);
        overlay(&mut frame, &widget, (w - widget.width as i32) / 2, y);
        Ok(frame)
    }

    /// The window the way `App::paint_flyout` draws it, with the corners and the outline that Windows adds.
    fn window(&mut self, theme: &Theme, sheet: Color, height: f32, top: f32) -> Result<(Picture, Vec<Hit>)> {
        let (s, now) = (self.scale, self.now);
        let whole = Rect::new(0.0, 0.0, ui::WIDTH, height);
        // On a canvas for the tallest page they all stand on the bottom edge, like in the program.
        let snap = |v: f32| (v * s).round() / s;
        let tall = snap(ui::TALLEST);
        let own = |film: &Self, page| if film.settled { snap(film.height_of(page)) } else { height };
        let mine = own(self, self.page);
        let mouse = (self.cursor.0 - MARGIN, self.cursor.1 - top - (height - mine));
        let on = Toggles { signal: 1.0, autostart: 1.0, update: Some(1.0), hide: 0.0 };
        let notes = Notes { list: (self.list.to > 0.5, self.list.value(now)), ..Default::default() };
        let draw = |film: &Self, c: &mut Canvas, page, hover, height| {
            let pointer = Pointer { hover, pressed: film.pressed, focus: None };
            let glow = |(action, hover, press): &(Action, Tween, Tween)| Glow {
                action: *action,
                hover: hover.value(now),
                press: press.value(now),
            };
            let motion = Motion {
                glow: &film.glow.iter().map(glow).collect::<Vec<_>>(),
                slide: film.slide.map(|(from, to, way)| Slide { from, to, done: way.value(now) }),
                told: Some((film.told.0, film.told.2.value(now))),
            };
            let sheet = Sheet { theme, pointer, height, motion };
            match (page, &film.view.usage) {
                (Page::Usage, Some(usage)) => ui::usage_page(c, sheet, usage, film.bars.value(now)),
                (Page::Main | Page::Usage, _) => ui::main_page(c, sheet, film.morph(), film.name),
                (Page::Settings, _) => ui::settings_page(c, sheet, &film.settings, on, notes),
                (Page::Widget, _) => ui::widget_page(c, sheet, &film.settings, on, None),
                (Page::Languages, _) => ui::language_page(c, sheet, &film.settings),
            }
        };
        let wide = (ui::WIDTH * s).round() as i32;
        let mut c = Canvas::new(&self.gfx, wide, (tall * s).round() as i32, s)?;
        c.drop = tall - mine;
        // The first pass only tells what is under the mouse.
        let mut hits = Vec::new();
        c.paint(sheet, |c| hits = draw(self, c, self.page, None, mine));
        let hover = hits.iter().rev().find(|h| h.rect.contains(mouse.0, mouse.1)).map(|h| h.action);
        self.follow(hover);
        c.paint(sheet, |c| drop(draw(self, c, self.page, hover, mine)));
        if self.turn.running(now) {
            let new = Picture::from(&c);
            let leaving = own(self, self.before);
            c.drop = tall - leaving;
            c.paint(sheet, |c| drop(draw(self, c, self.before, None, leaving)));
            let old = Picture::from(&c);
            let (upper, deep) = if self.turn.to == 1.0 { (&old, &new) } else { (&new, &old) };
            let footer = if self.before.footer() && self.page.footer() { ui::FOOTER } else { 0.0 };
            let place = Place { ground: sheet, height, footer };
            turn::frame(&mut c, Way::Slide, self.turn.value(now), [&upper.pixels, &deep.pixels], &place);
        }
        let shown = Picture::from(&c);
        let mut c = Canvas::new(&self.gfx, wide, (height * s).round() as i32, s)?;
        let above = shown.pixels.len() - (c.width * c.height) as usize;
        let pixels = shown.pixels[above..].to_vec();
        let image = Image { width: c.width as usize, height: c.height as usize, pixels };
        c.paint(sheet, |c| {
            c.image(&image, whole, 0.0);
            c.stroke(whole, 8.0, 1.0, theme.text.fade(0.14));
        });
        let mut picture = Picture::from(&c);
        c.paint(NOTHING, |c| c.fill(whole, 8.0, WHITE));
        picture.cut_out(&c);
        for hit in &mut hits {
            (hit.rect.x, hit.rect.y) = (hit.rect.x + MARGIN, hit.rect.y + top + height - mine);
        }
        Ok((picture, hits))
    }
}

/// Puts a picture on top, what sticks out below is cut off.
fn overlay(frame: &mut Picture, part: &Picture, left: i32, top: i32) {
    let rows = part.height.min((frame.height as i32 - top).max(0) as usize);
    if rows > 0 {
        let pixels = part.pixels[..rows * part.width].to_vec();
        frame.place(&Picture { width: part.width, height: rows, pixels }, left as usize, top as usize);
    }
}

/// An arrow without a tail and with round corners, drawn by its distance to the outline.
/// The shape follows Windows 11 Cursors Concept by Jepri Creations, who asks for a credit: <https://www.deviantart.com/jepricreations>
fn cursor(frame: &mut Picture, at: (f32, f32), scale: f32) {
    /// Everything within this distance from the inner shape belongs to the arrow: that rounds the corners.
    const ROUND: f32 = 2.5;
    const ARROW: [(f32, f32); 4] = [(2.55, 2.58), (2.48, 13.92), (5.55, 11.36), (10.27, 10.02)];
    let distance = |x: f32, y: f32| {
        let (mut nearest, mut inside) = (f32::MAX, false);
        for (i, a) in ARROW.iter().enumerate() {
            let b = ARROW[(i + 1) % ARROW.len()];
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let along = (((x - a.0) * dx + (y - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            nearest = nearest.min((x - a.0 - dx * along).hypot(y - a.1 - dy * along));
            if (a.1 > y) != (b.1 > y) && x < a.0 + (y - a.1) / dy * dx {
                inside = !inside;
            }
        }
        (if inside { -nearest } else { nearest }) - ROUND
    };
    let (left, top) = (at.0 * scale, at.1 * scale);
    let size = |v: f32| (v * scale) as i32;
    for y in (top as i32 - size(5.0)).max(0)..(top as i32 + size(27.0)).min(frame.height as i32) {
        for x in (left as i32 - size(5.0)).max(0)..(left as i32 + size(24.0)).min(frame.width as i32) {
            let (dx, dy) = ((x as f32 + 0.5 - left) / scale, (y as f32 + 0.5 - top) / scale);
            let d = distance(dx, dy);
            let cover = |edge: f32| ((edge - d) * scale + 0.5).clamp(0.0, 1.0);
            let shade = 0.16 * (1.0 - distance(dx - 0.6, dy - 0.9) / 3.7).clamp(0.0, 1.0).powi(2);
            let (dark, light) = (cover(0.0), cover(-1.2));
            let pixel = &mut frame.pixels[y as usize * frame.width + x as usize];
            let mix = |under: f32| (under * (1.0 - shade) * (1.0 - dark)) * (1.0 - light) + 249.0 * light;
            *pixel = [mix(pixel[0] as f32) as u8, mix(pixel[1] as f32) as u8, mix(pixel[2] as f32) as u8, 255];
        }
    }
}
