//! The pre-boot menu (G5 M8, 29 Oct 2026; Karl's standing rule of 14 Oct), the native game's front door: shown at every
//! start, a 30 second countdown that starts the game by itself, paused by any input other than start and resumed after
//! 10 s idle, the controller and keyboard panels from the game's control sheet, and Start game, Controls and Quit by
//! pad, keys, mouse, touch and TV remote. The same Controls screen serves the in-game pause menu.

use super::pad::{draw_keyboard_panel, draw_pad_panel, panel, CONTROLS_LINES, MENU_LINES};
use super::ripple;
use super::theme::{
    fit, fit_lines, measure, png, Canvas, Fonts, AMIGA_BLUE, CYAN, DARK, DESIGN_W, LIGHT, MAGENTA,
    ORANGE, R, SOFT, TEXT,
};
use super::title::{clean, DisplayTitle};
use super::ControlSheet;
use crate::input::Host;

pub const COUNTDOWN_MS: u32 = 30_000;
/// The subtitle's colour: between the title's and the hint's.
const LIGHT_TEXT: u32 = 0xFFC4CAD2;
pub const RESUME_IDLE_MS: u32 = 10_000;

/// The countdown: runs down unless paused; a pause ends after RESUME_IDLE_MS with no input.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Countdown {
    pub left_ms: u32,
    /// Milliseconds idle since the last input, while paused.
    pub paused: Option<u32>,
}

impl Default for Countdown {
    fn default() -> Self {
        Countdown {
            left_ms: COUNTDOWN_MS,
            paused: None,
        }
    }
}

impl Countdown {
    pub fn touch(&mut self) {
        self.paused = Some(0);
    }

    /// Advances by `ms`; true when the countdown has run out.
    pub fn advance(&mut self, ms: u32) -> bool {
        match self.paused {
            Some(idle) if idle + ms < RESUME_IDLE_MS => self.paused = Some(idle + ms),
            Some(_) => self.paused = None,
            None => self.left_ms = self.left_ms.saturating_sub(ms),
        }
        self.left_ms == 0
    }

    /// Whole seconds left, rounded up (30 at the start, 1 in the last second).
    pub fn seconds(&self) -> u32 {
        self.left_ms.div_ceil(1000)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Item {
    Start,
    Controls,
    Quit,
}

const ITEMS: [(Item, &str); 3] = [
    (Item::Start, "Start game"),
    (Item::Controls, "Controls"),
    (Item::Quit, "Quit"),
];

/// What the player did, in the menu's terms. Mouse positions are in design units.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Nav {
    Prev,
    Next,
    Choose,
    Start,
    Back,
    Point(f32, f32),
    Click(f32, f32),
    Other,
}

/// A key or pad press as menu navigation: arrows and D-pad move, Enter / Space / A / the TV remote's centre (SDL's
/// Select) choose, Start starts, Escape / B / Back / the remote's Back go back. Releases and small stick moves are
/// nothing; any other press is `Other` (it still pauses the countdown).
pub fn nav_of(h: &Host) -> Option<Nav> {
    match h {
        Host::Key(n, true) | Host::Pad(n, true) => Some(match n.as_str() {
            "Up" | "Left" | "dpad_up" | "dpad_left" => Nav::Prev,
            "Down" | "Right" | "Tab" | "dpad_down" | "dpad_right" => Nav::Next,
            "Return" | "Keypad Enter" | "Space" | "Select" | "a" => Nav::Choose,
            "start" => Nav::Start,
            "Escape" | "AC Back" | "back" | "b" => Nav::Back,
            _ => Nav::Other,
        }),
        Host::Axis(_, x, y) if x.abs() > 16_000 || y.abs() > 16_000 => Some(Nav::Other),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Menu,
    Controls,
}

/// The menu screen's panels (controller, keyboard) and the Controls screen's, in design units.
pub const MENU_PANELS: (R, R) = (
    R::new(60.0, 250.0, 1300.0, 610.0),
    R::new(1400.0, 250.0, 460.0, 610.0),
);
pub const CONTROLS_PANELS: (R, R) = (
    R::new(60.0, 170.0, 1300.0, 830.0),
    R::new(1400.0, 170.0, 460.0, 830.0),
);
const BAR: R = R::new(560.0, 906.0, 800.0, 18.0);
/// The "On-screen controls" checkbox (phones), right of the countdown bar: focus item 3.
pub const CHECK: R = R::new(1420.0, 868.0, 440.0, 60.0);

fn button(i: usize) -> R {
    R::new(410.0 + i as f32 * 380.0, 950.0, 340.0, 80.0)
}

/// The space between the title bar and the panels that the title, subtitle and start hint share, and the widest
/// any of them may be (M11a: never clipped at the screen edge).
pub const HEADING_TOP: f32 = 64.0;
pub const HEADING_BOTTOM: f32 = 246.0;
pub const HEADING_W: f32 = DESIGN_W - 160.0;
/// The title's sizes: one line from TITLE_MAX down to TITLE_FLOOR, then two lines from TITLE_TWO_MAX down.
const TITLE_MAX: f32 = 76.0;
const TITLE_TWO_MAX: f32 = 48.0;
const TITLE_FLOOR: f32 = 44.0;
const SMALL: f32 = 30.0;

/// Which font a heading line uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Face {
    Title,
    Body,
}

/// One line of the heading as laid out: centred on the screen at baseline `base`.
#[derive(Debug, Clone, PartialEq)]
pub struct HeadLine {
    pub face: Face,
    pub size: f32,
    pub base: f32,
    /// Its height band (top, bottom) in design units, for the layout tests.
    pub band: (f32, f32),
    pub text: String,
    pub col: u32,
    pub cut: bool,
}

pub struct Preboot {
    fonts: Fonts,
    sheet: ControlSheet,
    title: DisplayTitle,
    /// Milliseconds the pre-boot has been on screen, paused or not (the ripple's clock).
    pub elapsed_ms: u64,
    /// Set once Start or Quit ends the pre-boot: the ripple stops for good (the same Preboot still draws the
    /// Controls screen for the pause menu in game).
    pub done: bool,
    pub sel: usize,
    pub countdown: Countdown,
    pub screen: Screen,
    /// The "On-screen controls" checkbox: None hides it.
    pub touch: Option<bool>,
    base: Option<(usize, usize, Screen, Vec<u32>)>,
}

impl Preboot {
    /// A pre-boot for the game named `title`, cleaned for display (`title::clean`).
    pub fn new(title: &str, sheet: &ControlSheet) -> Result<Preboot, String> {
        Preboot::titled(clean(title), sheet)
    }

    /// A pre-boot showing `title` as given (the pack's `display_title`, see `title::display`).
    pub fn titled(title: DisplayTitle, sheet: &ControlSheet) -> Result<Preboot, String> {
        Ok(Preboot {
            fonts: Fonts::load()?,
            sheet: sheet.clone(),
            title,
            elapsed_ms: 0,
            done: false,
            sel: 0,
            countdown: Countdown::default(),
            screen: Screen::Menu,
            touch: None,
            base: None,
        })
    }

    /// One input; `Some(Start)` or `Some(Quit)` ends the pre-boot.
    pub fn handle(&mut self, n: Nav) -> Option<Item> {
        let r = self.handle_nav(n);
        self.done |= r.is_some();
        r
    }

    fn handle_nav(&mut self, n: Nav) -> Option<Item> {
        if n == Nav::Start {
            return Some(Item::Start);
        }
        // a mouse merely passing over the window is not a player reading the screen: only hovering a button counts
        if !matches!(n, Nav::Point(..)) {
            self.countdown.touch();
        }
        if self.screen == Screen::Controls {
            if matches!(n, Nav::Choose | Nav::Back | Nav::Click(..)) {
                self.screen = Screen::Menu;
            }
            return None;
        }
        let count = ITEMS.len() + self.touch.is_some() as usize;
        let check = self.touch.is_some().then_some(CHECK);
        let hit = |x, y| {
            (0..ITEMS.len())
                .find(|&i| button(i).contains(x, y))
                .or(check.filter(|c| c.contains(x, y)).map(|_| ITEMS.len()))
        };
        let pick = |p: &mut Preboot, i: usize| match ITEMS.get(i) {
            Some(it) => Some(it.0),
            None => {
                p.touch = p.touch.map(|t| !t);
                None
            }
        };
        let chosen = match n {
            Nav::Prev => {
                self.sel = (self.sel + count - 1) % count;
                None
            }
            Nav::Next => {
                self.sel = (self.sel + 1) % count;
                None
            }
            Nav::Choose => {
                let i = self.sel;
                pick(self, i)
            }
            Nav::Back => Some(Item::Quit),
            Nav::Point(x, y) => {
                if let Some(i) = hit(x, y) {
                    self.sel = i;
                    self.countdown.touch();
                }
                None
            }
            Nav::Click(x, y) => hit(x, y).and_then(|i| pick(self, i)),
            _ => None,
        };
        if chosen == Some(Item::Controls) {
            self.screen = Screen::Controls;
            return None;
        }
        chosen
    }

    /// Advances the clock by `ms`; `Some(Start)` when the countdown runs out on the menu.
    pub fn advance(&mut self, ms: u32) -> Option<Item> {
        if !self.done {
            self.elapsed_ms += ms as u64;
        }
        let r = (self.countdown.advance(ms) && self.screen == Screen::Menu).then_some(Item::Start);
        self.done |= r.is_some();
        r
    }

    /// The screen at `w` x `h` pixels.
    pub fn render(&mut self, w: usize, h: usize) -> Canvas {
        let mut cv = Canvas::new(w, h);
        match &self.base {
            Some((bw, bh, s, px)) if (*bw, *bh, *s) == (w, h, self.screen) => cv.px.clone_from(px),
            _ => {
                self.draw_base(&mut cv);
                self.base = Some((w, h, self.screen, cv.px.clone()));
            }
        }
        if self.screen == Screen::Menu {
            self.draw_live(&mut cv);
        }
        if !self.done {
            ripple::apply(&mut cv, self.elapsed_ms);
        }
        cv
    }

    /// The heading at canvas scale `s`: on the menu, the title (one line shrinking to a floor, then two, then an
    /// ellipsis), the subtitle (publisher and year) and the start hint, centred in the space above the panels; on the
    /// Controls screen one line, "Controls: name".
    pub fn heading(&self, s: f32) -> Vec<HeadLine> {
        let f = &self.fonts;
        let line = |face, size: f32, text: String, col, cut| HeadLine {
            face,
            size,
            base: 0.0,
            band: (0.0, size * 1.15),
            text,
            col,
            cut,
        };
        if self.screen == Screen::Controls {
            let t = format!("Controls: {}", self.title.name);
            let z = fit_lines(&f.title, 52.0, 32.0, &t, HEADING_W, 1, s);
            let mut l = line(Face::Title, z.size, z.lines.concat(), TEXT, z.cut);
            l.base = 132.0;
            l.band = (132.0 - z.size * 0.85, 132.0 + z.size * 0.3);
            return vec![l];
        }
        let mut t = fit_lines(
            &f.title,
            TITLE_MAX,
            TITLE_FLOOR,
            &self.title.name,
            HEADING_W,
            1,
            s,
        );
        if t.cut {
            t = fit_lines(
                &f.title,
                TITLE_TWO_MAX,
                TITLE_FLOOR,
                &self.title.name,
                HEADING_W,
                2,
                s,
            );
        }
        let mut out: Vec<HeadLine> = t
            .lines
            .iter()
            .map(|l| line(Face::Title, t.size, l.clone(), TEXT, t.cut))
            .collect();
        let small = |text: &str, col| {
            let cut = measure(&f.body, SMALL * s, text) / s > HEADING_W;
            line(
                Face::Body,
                SMALL,
                fit(&f.body, SMALL * s, text, HEADING_W * s),
                col,
                cut,
            )
        };
        if let Some(sub) = &self.title.subtitle {
            out.push(small(sub, LIGHT_TEXT));
        }
        if let Some(hint) = &self.sheet.start_hint {
            out.push(small(hint, SOFT));
        }
        let total: f32 = out.iter().map(|l| l.band.1).sum();
        let mut top = HEADING_TOP + (HEADING_BOTTOM - HEADING_TOP - total).max(0.0) / 2.0;
        for l in &mut out {
            let h = l.band.1;
            l.band = (top, top + h);
            l.base = top + h * 0.78;
            top += h;
        }
        out
    }

    /// The design point under device pixel (x, y) of a `w` x `h` screen.
    pub fn to_design(w: usize, h: usize, x: f32, y: f32) -> (f32, f32) {
        Canvas::new(w.max(1), h.max(1)).to_design(x, y)
    }

    fn draw_base(&self, cv: &mut Canvas) {
        let f = &self.fonts;
        cv.metal(R::new(-1e4, -1e4, 2e4, 2e4), 0);
        title_bar(cv, f);
        let (panels, lines) = match self.screen {
            Screen::Menu => (MENU_PANELS, MENU_LINES),
            Screen::Controls => (CONTROLS_PANELS, CONTROLS_LINES),
        };
        for l in self.heading(cv.s) {
            let font = match l.face {
                Face::Title => &f.title,
                Face::Body => &f.body,
            };
            let w = measure(font, l.size * cv.s, &l.text) / cv.s;
            cv.text(
                font,
                l.size,
                DESIGN_W / 2.0 - w / 2.0,
                l.base,
                &l.text,
                l.col,
            );
        }
        if self.screen == Screen::Controls {
            cv.text_mid(
                &f.mono,
                32.0,
                DESIGN_W / 2.0,
                1050.0,
                "Back, B or A: return",
                SOFT,
            );
        }
        let pad = panel(cv, panels.0, "Controller", f);
        draw_pad_panel(cv, pad, &self.sheet, f, lines);
        let kb = panel(cv, panels.1, "Keyboard and mouse", f);
        draw_keyboard_panel(cv, kb, &self.sheet, f, lines);
    }

    /// The countdown and the three buttons, which change from frame to frame.
    fn draw_live(&self, cv: &mut Canvas) {
        let f = &self.fonts;
        let c = &self.countdown;
        let line = match c.paused {
            Some(_) => format!("PAUSED  {} s  (resumes when idle)", c.seconds()),
            None => format!("Game starts in {} s", c.seconds()),
        };
        let col = if c.paused.is_some() { MAGENTA } else { ORANGE };
        cv.text_mid(&f.mono, 36.0, DESIGN_W / 2.0, 894.0, &line, col);
        cv.fill(BAR, DARK);
        cv.bevel(BAR, false);
        let frac = c.left_ms as f32 / COUNTDOWN_MS as f32;
        cv.fill(
            R::new(BAR.x + 2.0, BAR.y + 2.0, (BAR.w - 4.0) * frac, BAR.h - 4.0),
            col,
        );
        for (i, (_, name)) in ITEMS.iter().enumerate() {
            let r = button(i);
            let on = i == self.sel;
            if on {
                cv.glow(r, CYAN, 22.0);
            }
            cv.metal(r, if on { 0x1C } else { 0x0C });
            if on {
                cv.outline(r, CYAN, 3.0);
            } else {
                cv.bevel(r, true);
            }
            cv.text_mid(&f.body, 32.0, r.x + r.w / 2.0, r.y + 52.0, name, TEXT);
        }
        if let Some(on) = self.touch {
            if self.sel == ITEMS.len() {
                cv.glow(CHECK, CYAN, 16.0);
                cv.outline(CHECK, CYAN, 2.0);
            }
            let b = R::new(CHECK.x + 14.0, CHECK.y + 12.0, 36.0, 36.0);
            cv.fill(b, DARK);
            cv.bevel(b, false);
            if on {
                cv.line((b.x + 8.0, b.y + 19.0), (b.x + 15.0, b.y + 27.0), 5.0, CYAN);
                cv.line((b.x + 15.0, b.y + 27.0), (b.x + 29.0, b.y + 9.0), 5.0, CYAN);
            }
            cv.text(
                &f.body,
                30.0,
                b.right() + 16.0,
                CHECK.y + 41.0,
                "On-screen controls",
                TEXT,
            );
        }
    }
}

/// The title bar: the "Ami-Go" badge, drag-bar stripes, the build line and two gadgets.
fn title_bar(cv: &mut Canvas, f: &Fonts) {
    let bar = R::new(0.0, 0.0, DESIGN_W, 56.0);
    cv.metal(bar, 0x14);
    cv.bevel(bar, true);
    let badge = R::new(16.0, 9.0, 220.0, 38.0);
    cv.fill(badge, AMIGA_BLUE);
    cv.bevel(badge, true);
    cv.text_mid(&f.mono, 34.0, badge.x + badge.w / 2.0, 38.0, "Ami-Go", TEXT);
    let build = format!(
        "native rev {}  {}",
        option_env!("NATIVE_REV").unwrap_or("dev"),
        option_env!("NATIVE_BUILD_DATE").unwrap_or("")
    );
    let bw = measure(&f.mono, 30.0, &build);
    let stripes_end = 1780.0 - bw - 30.0;
    for i in 0..5 {
        let y = 14.0 + i as f32 * 6.0;
        cv.fill(R::new(260.0, y, stripes_end - 260.0, 2.0), LIGHT);
        cv.fill(R::new(260.0, y + 2.0, stripes_end - 260.0, 2.0), DARK);
    }
    cv.text(&f.mono, 30.0, 1780.0 - bw, 38.0, &build, CYAN);
    for x in [1800.0, 1856.0] {
        let g = R::new(x, 9.0, 44.0, 38.0);
        cv.bevel(g, true);
        cv.bevel(R::new(x + 12.0, 18.0, 20.0, 20.0), false);
    }
}

/// The menu `at_s` seconds into the countdown, as a 1920x1080 PNG (no display needed).
pub fn shot(
    title: DisplayTitle,
    c: &ControlSheet,
    touch: Option<bool>,
    at_s: f32,
    out: &std::path::Path,
) -> Result<(), String> {
    let mut p = Preboot::titled(title, c)?;
    p.touch = touch;
    p.countdown.advance((at_s * 1000.0) as u32);
    let cv = p.render(1920, 1080);
    std::fs::write(out, png(cv.w, cv.h, &cv.px)).map_err(|e| format!("{}: {e}", out.display()))
}

/// Everything the menu screen at `w` x `h` would have to cut with an ellipsis for the game named `title` with sheet
/// `c`: the title, subtitle and hint lines, the controller labels and the keyboard lines. M11a: empty for every
/// shipped game, which each game's own tests check.
pub fn cut_items(title: &str, c: &ControlSheet, w: usize, h: usize) -> Result<Vec<String>, String> {
    let p = Preboot::new(title, c)?;
    let s = Canvas::new(w, h).s;
    let mut out: Vec<String> = p
        .heading(s)
        .into_iter()
        .filter(|l| l.cut)
        .map(|l| l.text)
        .collect();
    out.extend(super::pad::cut_labels(c, w, h)?);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_starts_the_game_after_30_s_untouched() {
        let mut c = Countdown::default();
        assert_eq!(c.seconds(), 30);
        for _ in 0..1499 {
            assert!(!c.advance(20));
        }
        assert_eq!(c.seconds(), 1);
        assert!(c.advance(20));
    }

    #[test]
    fn input_pauses_the_countdown_until_10_s_idle() {
        let mut c = Countdown::default();
        c.advance(5_000);
        c.touch();
        c.advance(9_000);
        assert_eq!((c.left_ms, c.paused), (25_000, Some(9_000)));
        c.touch();
        c.advance(9_999);
        assert!(c.paused.is_some());
        c.advance(1);
        assert_eq!(c.paused, None);
        c.advance(1_000);
        assert_eq!(c.left_ms, 24_000);
    }

    #[test]
    fn menu_navigation_by_pad_keys_mouse_and_remote() {
        let mut p = Preboot::new("Test", &ControlSheet::default()).unwrap();
        let key = |n: &str| nav_of(&Host::Key(n.into(), true)).unwrap();
        let pad = |n: &str| nav_of(&Host::Pad(n.into(), true)).unwrap();
        assert_eq!(nav_of(&Host::Key("Return".into(), false)), None);
        assert_eq!(p.handle(key("F5")), None);
        assert!(p.countdown.paused.is_some());
        p.handle(pad("dpad_down"));
        assert_eq!(p.handle(key("Select")), None);
        assert_eq!(p.screen, Screen::Controls);
        p.countdown.left_ms = 0;
        p.countdown.paused = None;
        assert_eq!(p.advance(20), None);
        p.handle(key("AC Back"));
        assert_eq!(p.screen, Screen::Menu);
        assert_eq!(p.advance(20), Some(Item::Start));
        p.handle(key("Up"));
        assert_eq!(p.sel, 0);
        assert_eq!(p.handle(pad("a")), Some(Item::Start));
        assert_eq!(p.handle(pad("start")), Some(Item::Start));
        assert_eq!(p.handle(key("Escape")), Some(Item::Quit));
        let q = button(2);
        p.handle(Nav::Point(q.x + 5.0, q.y + 5.0));
        assert_eq!(p.sel, 2);
        assert_eq!(p.handle(Nav::Click(q.x + 5.0, q.y + 5.0)), Some(Item::Quit));
        assert_eq!(p.handle(Nav::Click(5.0, 5.0)), None);
    }

    #[test]
    fn touch_checkbox_is_a_fourth_item_only_when_shown() {
        let mut p = Preboot::new("Test", &ControlSheet::default()).unwrap();
        p.handle(Nav::Prev);
        assert_eq!(p.sel, 2);
        assert_eq!(p.handle(Nav::Click(CHECK.x + 5.0, CHECK.y + 5.0)), None);
        assert_eq!(p.touch, None);
        p.touch = Some(true);
        p.handle(Nav::Next);
        assert_eq!(p.sel, 3);
        assert_eq!(p.handle(Nav::Choose), None);
        assert_eq!(p.touch, Some(false));
    }

    #[test]
    fn screens_render_with_countdown_bar() {
        let c = ControlSheet {
            pad: vec![("a", "click".into())],
            keys: vec!["Mouse: pointer".into()],
            start_hint: Some("Click to start".into()),
            ..Default::default()
        };
        let mut p = Preboot::new("Synthetic", &c).unwrap();
        p.countdown.advance(15_000);
        let cv = p.render(1280, 720);
        let at = |x: f32, y: f32| {
            let (s, ox) = (cv.s, (cv.w as f32 - DESIGN_W * cv.s) / 2.0);
            cv.px[(y * s) as usize * cv.w + (x * s + ox) as usize]
        };
        assert_eq!(at(BAR.x + BAR.w * 0.25, BAR.y + 9.0), ORANGE);
        assert_ne!(at(BAR.x + BAR.w * 0.75, BAR.y + 9.0), ORANGE);
        let distinct: std::collections::HashSet<_> = cv.px.iter().collect();
        assert!(distinct.len() > 500);
        p.screen = Screen::Controls;
        assert_ne!(p.render(1280, 720).px, cv.px);
    }

    /// The countdown line's box at 1080p, in device pixels (the band, 230 px wide, covers its middle).
    fn countdown_box() -> (usize, usize, usize, usize) {
        (850, 860, 1070, 902)
    }

    fn lum(p: u32) -> f32 {
        let c = |sh: u32| {
            let v = ((p >> sh) & 0xFF) as f32 / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * c(16) + 0.7152 * c(8) + 0.0722 * c(0)
    }

    #[test]
    fn ripple_crosses_the_menu_and_keeps_the_countdown_readable() {
        let c = ControlSheet {
            pad: vec![("a", "fire".into())],
            ..Default::default()
        };
        for paused in [false, true] {
            let mut p = Preboot::new("Synthetic", &c).unwrap();
            p.advance(9_000);
            if paused {
                p.countdown.touch();
            }
            // band centred on the screen (and on the countdown) at 1.5 s into a crossing
            p.advance(1_500);
            assert_eq!(p.countdown.paused.is_some(), paused);
            assert_eq!(p.elapsed_ms, 10_500);
            assert!((ripple::centre(p.elapsed_ms) - DESIGN_W / 2.0).abs() < 0.01);
            let lit = p.render(1920, 1080);
            p.elapsed_ms = 9_000; // the band off screen, the countdown text the same
            let dark = p.render(1920, 1080);
            assert_ne!(lit.px, dark.px, "the band shows");
            let ink = if paused { MAGENTA } else { ORANGE };
            let (x0, y0, x1, y1) = countdown_box();
            // the contrast of the text's ink (its mean over the glyph pixels) against the brightest background pixel
            // round it, with and without the band over it
            let contrast = |cv: &Canvas| {
                let (mut text, mut back) = (Vec::new(), Vec::new());
                for y in y0..y1 {
                    for x in x0..x1 {
                        let (d, l) = (dark.px[y * 1920 + x], cv.px[y * 1920 + x]);
                        let near = |a: u32, b: u32| {
                            [16, 8, 0].iter().all(|&sh| {
                                (((a >> sh) & 0xFF) as i32 - ((b >> sh) & 0xFF) as i32).abs() < 48
                            })
                        };
                        if near(d, ink) {
                            text.push(lum(l));
                        } else if (d >> 16) & 0xFF == (d >> 8) & 0xFF {
                            back.push(lum(l));
                        }
                    }
                }
                assert!(
                    text.len() > 100 && back.len() > 1000,
                    "{} {} {paused}",
                    text.len(),
                    back.len()
                );
                let t = text.iter().sum::<f32>() / text.len() as f32;
                let b = back.iter().copied().fold(0.0, f32::max);
                (t + 0.05) / (b + 0.05)
            };
            let (with, without) = (contrast(&lit), contrast(&dark));
            // 3:1 is WCAG AA for large text, which the 36 px countdown is at 1080p
            assert!(
                with >= 3.0,
                "contrast {with} under the band (paused {paused})"
            );
            assert!(
                with >= without * 0.7,
                "contrast {with} against {without} without the band"
            );
        }
    }

    #[test]
    fn ripple_is_gone_once_the_game_starts() {
        let mut p = Preboot::new("Synthetic", &ControlSheet::default()).unwrap();
        p.advance(1_500);
        let lit = p.render(640, 360);
        assert_eq!(p.handle(Nav::Start), Some(Item::Start));
        assert!(p.done);
        let after = p.render(640, 360);
        assert_ne!(lit.px, after.px);
        p.advance(5_000);
        assert_eq!(p.elapsed_ms, 1_500, "the clock stops with the game started");
        // in game the same Preboot draws the Controls screen for the pause menu, without the band
        p.screen = Screen::Controls;
        let a = p.render(640, 360);
        p.elapsed_ms = 2_000;
        assert_eq!(a.px, p.render(640, 360).px);
        // and an auto-start ends it the same way
        let mut q = Preboot::new("Synthetic", &ControlSheet::default()).unwrap();
        assert_eq!(q.advance(COUNTDOWN_MS), Some(Item::Start));
        assert!(q.done);
    }

    #[test]
    fn titles_always_fit_shrinking_then_wrapping() {
        let long = "GLOBAL THERMONUCLEAR WARFARE AND THE SYNTHETIC SEQUEL TO IT, THE SECOND ONE, NOW EVEN LONGER THAN BEFORE (1994)(SCORPIUS SOFTWARE) (CLEAN-SHEET V0 SNAPSHOT)";
        let word = "Supercalifragilisticexpialidociousandthensomemoreletterstomakeitverylong";
        let cases = [
            (long, 2usize, false),
            ("E-Motion (clean-sheet v0 snapshot)", 1, false),
            (word, 2, false),
            ("Volfied", 1, false),
        ];
        let hint = ControlSheet {
            start_hint: Some("Press fire to play".into()),
            ..Default::default()
        };
        for (w, h) in [(1920, 1080), (1280, 720)] {
            let s = Canvas::new(w, h).s;
            for (name, lines, cut) in cases {
                let p = Preboot::new(name, &hint).unwrap();
                let head = p.heading(s);
                let title: Vec<_> = head.iter().filter(|l| l.face == Face::Title).collect();
                assert_eq!(title.len(), lines, "{name}");
                for l in &head {
                    let font = if l.face == Face::Title {
                        &p.fonts.title
                    } else {
                        &p.fonts.body
                    };
                    assert!(
                        measure(font, l.size * s, &l.text) / s <= HEADING_W + 0.01,
                        "{name}"
                    );
                    assert!(
                        l.band.0 >= HEADING_TOP && l.band.1 <= HEADING_BOTTOM + 0.01,
                        "{name}"
                    );
                    assert_eq!(l.cut, cut);
                }
            }
            let short = Preboot::new("Volfied", &hint).unwrap().heading(s);
            assert_eq!(
                (short[0].text.as_str(), short[0].size),
                ("Volfied", TITLE_MAX)
            );
            let long = Preboot::new(long, &hint).unwrap().heading(s);
            assert_eq!(long[2].text, "Scorpius Software (1994)");
            assert!(long
                .iter()
                .all(|l| !l.text.to_lowercase().contains("snapshot")));
        }
        // a name too long even for two lines at the floor is cut, never clipped
        let huge = "Synthetic ".repeat(40);
        let p = Preboot::new(&huge, &ControlSheet::default()).unwrap();
        let head = p.heading(1.0);
        assert_eq!(head.len(), 2);
        assert!(head[1].cut && head[1].text.ends_with("..."));
    }
}
