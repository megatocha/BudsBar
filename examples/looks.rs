//! The list of models that have a picture of their own: `docs/headphones.md` in three languages and its pictures.
//!   cargo run --release --example looks
//! Or one sheet with everything that is drawn, to look at while drawing: large, with the case, and as on the taskbar.
//!   cargo run --release --example looks -- <folder> [parts of names,with commas] [level from 0 to 1] [scale]

mod shared;

use budsbar::catalog::BRANDS;
use budsbar::gfx::{Align, Canvas, Color, Font, Gfx};
use budsbar::icons::{self, Fill};
use budsbar::looks::{self as art, ALL, Look};
use budsbar::models::Form;
use budsbar::theme::Theme;
use shared::save;
use std::fmt::Write;
use windows::core::Result;

const NOTHING: Color = Color(0.0, 0.0, 0.0, 0.0);
const FOLDER: &str = "docs/images/headphones";

fn main() -> Result<()> {
    let gfx = Gfx::new("en")?;
    let mut args = std::env::args().skip(1);
    if let Some(folder) = args.next() {
        let names = args.next().unwrap_or_default();
        let mut number = || args.next().and_then(|v| v.parse().ok()).unwrap_or(1.0);
        return sheet(&gfx, &folder, &names, number(), number());
    }
    for (theme, ink) in [("dark", 0xF0F6FC), ("light", 0x1F2328)] {
        let ink = Color::hex(ink, 1.0);
        for look in BRANDS.iter().flat_map(|b| b.models).map(|m| m.0) {
            save(&small(&gfx, look, ink)?, &format!("{FOLDER}/{theme}"), look.name);
        }
        save(&showcase(&gfx, ink)?, FOLDER, &format!("all-{theme}"));
    }
    for page in &PAGES {
        std::fs::write(page.file, page.text())?;
    }
    Ok(())
}

/// The headphones and their case, for a row of the table.
fn small(gfx: &Gfx, look: &'static Look, ink: Color) -> Result<Canvas> {
    const SCALE: f32 = 2.0;
    const K: f32 = 2.0;
    let mut c = Canvas::new(gfx, (WIDTH * SCALE) as i32, (HEIGHT * SCALE) as i32, SCALE)?;
    let fill = Fill { level: 1.0, color: ink, empty: ink.fade(0.45) };
    c.paint(NOTHING, |c| {
        icons::whole(c, look, ((74.0 - icons::whole_width(look) * K) / 2.0, 2.0), K, [fill; 2]);
        if look.form != Form::OverEar {
            icons::case(c, look, 100.0, 4.0, 1.8, fill);
        }
    });
    Ok(c)
}

const WIDTH: f32 = 120.0;
const HEIGHT: f32 = 40.0;

/// Some of the best known ones side by side, for the README. Few of them, each with a shape one can tell at a glance.
fn showcase(gfx: &Gfx, ink: Color) -> Result<Canvas> {
    const SCALE: f32 = 2.0;
    const CELL: (f32, f32) = (140.0, 116.0);
    const K: f32 = 3.4;
    const ROWS: [[(&Look, &str); 6]; 2] = [
        [
            (&art::AIRPODS_PRO_3, "AirPods Pro 3"),
            (&art::AIRPODS_MAX, "AirPods Max"),
            (&art::BUDS2_PRO, "Galaxy Buds2 Pro"),
            (&art::BUDS_LIVE, "Galaxy Buds Live"),
            (&art::WF_XM5, "WF-1000XM5"),
            (&art::WH_XM5, "WH-1000XM5"),
        ],
        [
            (&art::NOTHING_EAR, "Nothing Ear"),
            (&art::NOTHING_HEADPHONE, "Nothing Headphone (1)"),
            (&art::POWERBEATS, "Powerbeats Pro 2"),
            (&art::FREECLIP, "HUAWEI FreeClip"),
            (&art::BOSE_EARBUDS, "Bose QC Ultra Earbuds"),
            (&art::MARSHALL_MAJOR, "Marshall Major V"),
        ],
    ];
    let size = |v: f32| (v * SCALE) as i32;
    let mut c = Canvas::new(gfx, size(CELL.0 * 6.0), size(CELL.1 * ROWS.len() as f32), SCALE)?;
    let fill = Fill { level: 1.0, color: ink, empty: ink.fade(0.45) };
    c.paint(NOTHING, |c| {
        for (row, cells) in ROWS.into_iter().enumerate() {
            for (column, (look, name)) in cells.into_iter().enumerate() {
                let (middle, y) = ((column as f32 + 0.5) * CELL.0, row as f32 * CELL.1);
                icons::whole(c, look, (middle - icons::whole_width(look) * K / 2.0, y + 10.0), K, [fill; 2]);
                c.text(name, Font::text(12.0), middle, y + 87.0, Align::Center, ink.fade(0.75));
            }
        }
    });
    Ok(c)
}

struct Page {
    file: &'static str,
    title: &'static str,
    /// The other languages.
    links: &'static str,
    /// `{}` stands for how many models there are.
    intro: &'static str,
    columns: [&'static str; 2],
}

const PAGES: [Page; 3] = [
    Page {
        file: "docs/headphones.md",
        title: "Headphones with a picture of their own",
        links: "English · [Русский](headphones.ru.md) · [Українська](headphones.uk.md)",
        intro: "There are {} models here. Press Ctrl+F and type the name of yours.\n\n\
            - **It is here.** BudsBar draws your headphones and their case on the taskbar and in the window. Models that \
            look almost the same share a picture.\n\
            - **It is not here.** BudsBar still shows the charge, only with a common picture: earbuds, earbuds with stems or \
            over-ear headphones. [Send photos of yours](../CONTRIBUTING.md#a-picture-of-your-headphones), and they will get \
            one of their own.\n\n\
            This list is only about pictures. How exactly the charge of each brand is seen is told \
            [in the README](../README.md#which-headphones-work).",
        columns: ["Picture", "Models"],
    },
    Page {
        file: "docs/headphones.ru.md",
        title: "Наушники со своей иконкой",
        links: "[English](headphones.md) · Русский · [Українська](headphones.uk.md)",
        intro: "Моделей в списке: {}. Нажми Ctrl+F и введи название своей.\n\n\
            - **Модель есть.** BudsBar рисует именно эти наушники и их кейс на панели задач и в окне. Почти одинаковые \
            внешне модели делят одну иконку.\n\
            - **Модели нет.** Заряд BudsBar всё равно покажет, но с общей иконкой: вкладыши, вкладыши с ножками или \
            полноразмерные. [Пришли фото своих наушников](../CONTRIBUTING.md#a-picture-of-your-headphones) (инструкция на \
            английском, писать можно по-русски), и для них появится своя.\n\n\
            Этот список только про иконки. Насколько точно виден заряд у каждой марки, написано \
            [в README](../README.ru.md#какие-наушники-подходят).",
        columns: ["Иконка", "Модели"],
    },
    Page {
        file: "docs/headphones.uk.md",
        title: "Навушники з власною іконкою",
        links: "[English](headphones.md) · [Русский](headphones.ru.md) · Українська",
        intro: "Моделей у списку: {}. Натисни Ctrl+F і введи назву своєї.\n\n\
            - **Модель є.** BudsBar малює саме ці навушники та їхній кейс на панелі завдань і у вікні. Майже однакові \
            зовні моделі мають спільну іконку.\n\
            - **Моделі немає.** Заряд BudsBar усе одно покаже, але із загальною іконкою: вкладиші, вкладиші з ніжками або \
            повнорозмірні. [Надішли фото своїх навушників](../CONTRIBUTING.md#a-picture-of-your-headphones) (інструкція \
            англійською, писати можна українською), і для них з'явиться власна.\n\n\
            Цей список лише про іконки. Наскільки точно видно заряд у кожної марки, написано \
            [у README](../README.uk.md#які-навушники-підходять).",
        columns: ["Іконка", "Моделі"],
    },
];

impl Page {
    fn text(&self) -> String {
        let count: usize = BRANDS.iter().flat_map(|b| b.models).map(|m| m.1.len()).sum();
        let intro = self.intro.replace("{}", &count.to_string());
        let mut out = format!(
            "<!-- Made by `cargo run --release --example looks`, the models are in src/catalog.rs -->\n\n# {}\n\n{}\n\n{intro}\n",
            self.title, self.links
        );
        for brand in BRANDS {
            let _ =
                write!(out, "\n## {}\n\n| {} | {} |\n| --- | --- |\n", brand.name, self.columns[0], self.columns[1]);
            for (look, names) in brand.models {
                let image = |theme| format!("images/headphones/{theme}/{}.png", look.name);
                let _ = writeln!(
                    out,
                    "| <picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"{}\"><img src=\"{}\" width=\"{WIDTH}\" height=\"{HEIGHT}\" alt=\"\"></picture> | {} |",
                    image("dark"),
                    image("light"),
                    names.join("<br>")
                );
            }
        }
        out
    }
}

fn sheet(gfx: &Gfx, folder: &str, names: &str, level: f32, scale: f32) -> Result<()> {
    const COLUMNS: usize = 6;
    const CELL: (f32, f32) = (230.0, 118.0);
    let size = |v: f32| (v * scale) as i32;
    let all: Vec<&'static Look> =
        ALL.iter().filter(|l| names.split(',').any(|name| l.name.contains(name))).copied().collect();
    for (number, looks) in all.chunks(COLUMNS * 6).enumerate() {
        for (dark, ground) in [(true, 0x202020), (false, 0xF3F3F3)] {
            let t = Theme::new(dark, None);
            let fill = Fill { level, color: t.text, empty: t.faint };
            let rows = looks.len().div_ceil(COLUMNS);
            let mut c = Canvas::new(gfx, size(CELL.0 * COLUMNS as f32), size(CELL.1 * rows as f32), scale)?;
            c.paint(Color::hex(ground, 1.0), |c| {
                for (i, look) in looks.iter().enumerate() {
                    let (x, y) = ((i % COLUMNS) as f32 * CELL.0, (i / COLUMNS) as f32 * CELL.1);
                    c.text(look.name, Font::text(12.0), x + 8.0, y + 104.0, Align::Left, t.muted);
                    icons::whole(c, look, (x + 8.0, y + 8.0), 4.6, [fill; 2]);
                    icons::whole(c, look, (x + 172.0, y + 8.0), 1.0, [fill; 2]);
                    if look.form != Form::OverEar {
                        icons::case(c, look, x + 194.0, y + 46.0, 2.4, fill);
                    }
                }
            });
            save(&c, folder, &format!("looks-{number}-{}", if dark { "dark" } else { "light" }));
        }
    }
    Ok(())
}
