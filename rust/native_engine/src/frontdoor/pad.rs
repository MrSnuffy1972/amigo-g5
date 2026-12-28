//! The controls panels of the pre-boot: a pad drawn in code (vector shapes only, no copied artwork, no logos) with a
//! leader line and arrow from each mapped control to a label naming what it does in this game, and the keyboard and
//! mouse list. Both come from the game's `ControlSheet`; a control with no action is drawn dimmed and has no label.

use super::theme::{fit_lines, measure, wrap, Canvas, Fitted, Fonts, CYAN, DIM, MAGENTA, R, TEXT};
use super::ControlSheet;

/// Each control's place on the pad, in pad units (the pad is 1000 x 640), and the side its label goes.
const PARTS: [(&str, &str, f32, f32, bool); 15] = [
    ("lt", "LT", 265.0, 28.0, true),
    ("lb", "LB", 270.0, 85.0, true),
    ("left_stick", "Left stick", 300.0, 240.0, true),
    ("ls", "Left stick click", 300.0, 280.0, true),
    ("back", "Back", 430.0, 240.0, true),
    ("dpad", "D-pad", 400.0, 380.0, true),
    ("rt", "RT", 735.0, 28.0, false),
    ("rb", "RB", 730.0, 85.0, false),
    ("y", "Y", 720.0, 175.0, false),
    ("start", "Start", 570.0, 240.0, false),
    ("x", "X", 655.0, 215.0, false),
    ("b", "B", 785.0, 240.0, false),
    ("a", "A", 720.0, 305.0, false),
    ("right_stick", "Right stick", 600.0, 380.0, false),
    ("rs", "Right stick click", 600.0, 415.0, false),
];

const LABEL: f32 = 28.0;
/// The smallest a label may shrink to before it wraps or is cut (M11a: still readable from the couch at 1080p).
pub const LABEL_FLOOR: f32 = 20.0;
const GAP: f32 = 6.0;

fn line_h(size: f32) -> f32 {
    size * 34.0 / 28.0
}

/// One label: its text box (design units), the control it points at, and its text as fitted.
#[derive(Debug, Clone)]
pub struct Label {
    pub control: &'static str,
    /// The whole text ("A: fire").
    pub text: String,
    pub fitted: Fitted,
    pub r: R,
    pub anchor: (f32, f32),
    pub left: bool,
}

/// Fits a column of texts into width `w` and height `h` the M11a way, all at one size so the column reads as one:
/// one line each, shrinking from LABEL to LABEL_FLOOR; then up to two lines (and up to `max_lines` where there is
/// room, as on the Controls screen), again from LABEL down; an ellipsis only when nothing else fits.
pub fn fit_column(
    texts: &[String],
    f: &Fonts,
    w: f32,
    h: f32,
    max_lines: usize,
    s: f32,
) -> Vec<Fitted> {
    let height = |v: &[Fitted]| {
        v.iter()
            .map(|x| x.lines.len() as f32 * line_h(x.size))
            .sum::<f32>()
            + GAP * v.len().saturating_sub(1) as f32
    };
    for lines in 1..=max_lines.max(1) {
        let mut z = LABEL;
        while z >= LABEL_FLOOR {
            let v: Option<Vec<Fitted>> = texts
                .iter()
                .map(|t| {
                    wrap(&f.body, z * s, t, w * s, lines).map(|l| Fitted {
                        size: z,
                        lines: l,
                        cut: false,
                    })
                })
                .collect();
            if let Some(v) = v.filter(|v| height(v) <= h) {
                return v;
            }
            z -= 1.0;
        }
    }
    // the last resort: cut, with fewer lines until the column fits
    let mut lines = max_lines.max(1);
    loop {
        let v: Vec<Fitted> = texts
            .iter()
            .map(|t| fit_lines(&f.body, LABEL_FLOOR, LABEL_FLOOR, t, w, lines, s))
            .collect();
        if lines == 1 || height(&v) <= h {
            return v;
        }
        lines -= 1;
    }
}

/// The pad's rectangle in `panel` and its labels, measured at the canvas scale `s`, wrapping to at most `max_lines`.
/// Labels on each side keep their anchors' order, are pushed apart so none overlap, and stay inside the panel.
pub fn layout(panel: R, c: &ControlSheet, f: &Fonts, s: f32, max_lines: usize) -> (R, Vec<Label>) {
    let pw = (panel.w * PAD_SHARE).min(panel.h * 0.9 * 1000.0 / 640.0);
    let pad = R::new(
        panel.x + (panel.w - pw) / 2.0,
        panel.y + (panel.h - pw * 0.64) / 2.0,
        pw,
        pw * 0.64,
    );
    let k = pad.w / 1000.0;
    let mut out = Vec::new();
    for left in [true, false] {
        let col_w = pad.x - panel.x - 50.0;
        let mut side: Vec<(&'static str, String, (f32, f32))> = PARTS
            .iter()
            .filter(|p| p.4 == left)
            .filter_map(|&(ctl, name, u, v, _)| {
                let what = c.pad.iter().find(|p| p.0 == ctl)?.1.clone();
                Some((
                    ctl,
                    format!("{name}: {what}"),
                    (pad.x + u * k, pad.y + v * k),
                ))
            })
            .collect();
        side.sort_by(|a, b| a.2 .1.total_cmp(&b.2 .1));
        let texts: Vec<String> = side.iter().map(|x| x.1.clone()).collect();
        let fits = fit_column(&texts, f, col_w, panel.h, max_lines, s);
        let mut side: Vec<Label> = side
            .into_iter()
            .zip(fits)
            .map(|((control, text, anchor), fitted)| {
                let w = fitted
                    .lines
                    .iter()
                    .map(|l| measure(&f.body, fitted.size * s, l) / s)
                    .fold(0.0, f32::max);
                let h = fitted.lines.len() as f32 * line_h(fitted.size);
                let x = if left {
                    pad.x - 50.0 - w
                } else {
                    pad.right() + 50.0
                };
                Label {
                    control,
                    text,
                    fitted,
                    r: R::new(x, anchor.1 - h / 2.0, w, h),
                    anchor,
                    left,
                }
            })
            .collect();
        let mut top = panel.y;
        for l in side.iter_mut() {
            l.r.y = l.r.y.max(top);
            top = l.r.bottom() + GAP;
        }
        let mut bottom = panel.bottom();
        for l in side.iter_mut().rev() {
            l.r.y = l.r.y.min(bottom - l.r.h);
            bottom = l.r.y - GAP;
        }
        out.extend(side);
    }
    (pad, out)
}

/// The pad's share of the controller panel's width; the rest is the two label columns.
const PAD_SHARE: f32 = 0.40;

/// Draws the text of a fitted label at `r`, each line right-aligned when `right` (labels left of the pad).
fn draw_fitted(cv: &mut Canvas, f: &Fonts, t: &Fitted, r: R, right: bool) {
    let lh = line_h(t.size);
    for (i, line) in t.lines.iter().enumerate() {
        let x = if right {
            r.right() - measure(&f.body, t.size * cv.s, line) / cv.s
        } else {
            r.x
        };
        let base = r.y + i as f32 * lh + t.size * 26.0 / 28.0;
        cv.text(&f.body, t.size, x, base, line, TEXT);
    }
}

/// Draws the controller panel's contents in `panel`, wrapping labels to at most `max_lines`.
pub fn draw_pad_panel(cv: &mut Canvas, panel: R, c: &ControlSheet, f: &Fonts, max_lines: usize) {
    let (pad, labels) = layout(panel, c, f, cv.s, max_lines);
    draw_pad(cv, pad, c, f);
    for l in &labels {
        let y = l.r.y + l.r.h * 0.5;
        let from = if l.left {
            (l.r.right() + 8.0, y)
        } else {
            (l.r.x - 8.0, y)
        };
        cv.arrow(from, l.anchor, CYAN & 0xC0FF_FFFF);
        draw_fitted(cv, f, &l.fitted, l.r, l.left);
    }
}

/// The pad itself: body, bumpers, triggers, sticks, D-pad, face buttons, Back and Start.
fn draw_pad(cv: &mut Canvas, pad: R, c: &ControlSheet, f: &Fonts) {
    let k = pad.w / 1000.0;
    let p = |u: f32, v: f32| (pad.x + u * k, pad.y + v * k);
    let mapped = |ctl: &str| c.pad.iter().any(|q| q.0 == ctl);
    let ink = |ctl: &str| if mapped(ctl) { TEXT } else { DIM };
    for (ctl, u, v, w, h) in [
        ("lt", 200.0, 0.0, 130.0, 56.0),
        ("rt", 670.0, 0.0, 130.0, 56.0),
        ("lb", 170.0, 60.0, 200.0, 50.0),
        ("rb", 630.0, 60.0, 200.0, 50.0),
    ] {
        let (x, y) = p(u, v);
        let r = R::new(x, y, w * k, h * k);
        cv.metal(r, if mapped(ctl) { 0x18 } else { 0x04 });
        cv.bevel(r, true);
    }
    let body = |grow: f32| {
        move |x: f32, y: f32| {
            let (u, v) = ((x - pad.x) / k, (y - pad.y) / k);
            let e = |cx: f32, cy: f32, rx: f32, ry: f32| {
                ((u - cx) / (rx + grow)).powi(2) + ((v - cy) / (ry + grow)).powi(2) <= 1.0
            };
            e(500.0, 230.0, 400.0, 160.0)
                || e(255.0, 400.0, 150.0, 210.0)
                || e(745.0, 400.0, 150.0, 210.0)
        }
    };
    let whole = R::new(pad.x, pad.y + 60.0 * k, pad.w, pad.h);
    cv.shape(whole, body(5.0), |_| CYAN & 0x90FF_FFFF);
    cv.shape(whole, body(0.0), |t| {
        let v = 0x40 - (t * 40.0) as u32;
        0xFF00_0000 | v << 16 | v << 8 | (v + 6)
    });
    for (ctl, u, v) in [("left_stick", 300.0, 240.0), ("right_stick", 600.0, 380.0)] {
        let (x, y) = p(u, v);
        cv.circle(x, y, 62.0 * k, 0xFF0C0D10);
        cv.circle(
            x,
            y,
            44.0 * k,
            if mapped(ctl) { 0xFF4A505A } else { 0xFF262A30 },
        );
        cv.circle(x, y, 30.0 * k, ink(ctl) & 0x40FF_FFFF);
    }
    let (dx, dy) = p(400.0, 380.0);
    let (arm, t) = (120.0 * k, 42.0 * k);
    let dcol = if mapped("dpad") {
        0xFF4A505A
    } else {
        0xFF262A30
    };
    cv.fill(R::new(dx - arm / 2.0, dy - t / 2.0, arm, t), dcol);
    cv.fill(R::new(dx - t / 2.0, dy - arm / 2.0, t, arm), dcol);
    for (ctl, u, v, tint) in [
        ("y", 720.0, 175.0, 0xFF8A7A20),
        ("x", 655.0, 240.0, 0xFF20508A),
        ("b", 785.0, 240.0, 0xFF8A2828),
        ("a", 720.0, 305.0, 0xFF287A30),
    ] {
        let (x, y) = p(u, v);
        cv.circle(x, y, 31.0 * k, if mapped(ctl) { tint } else { 0xFF2A2D33 });
        let size = 34.0 * k;
        cv.text_mid(
            &f.body,
            size,
            x,
            y + size * 0.36,
            &ctl.to_ascii_uppercase(),
            ink(ctl),
        );
    }
    for (ctl, u) in [("back", 430.0), ("start", 570.0)] {
        let (x, y) = p(u, 240.0);
        cv.circle(x, y, 17.0 * k, ink(ctl));
        cv.circle(x, y, 12.0 * k, 0xFF1A1C20);
    }
}

/// The keyboard and mouse lines fitted into `panel` (wrapping to at most `max_lines`), each with its box.
pub fn keyboard_layout(
    panel: R,
    c: &ControlSheet,
    f: &Fonts,
    s: f32,
    max_lines: usize,
) -> Vec<(R, Fitted)> {
    let fits = fit_column(&c.keys, f, panel.w, panel.h, max_lines, s);
    let mut y = panel.y;
    fits.into_iter()
        .map(|t| {
            let h = t.lines.len() as f32 * line_h(t.size);
            let r = R::new(panel.x, y, panel.w, h);
            y += h + GAP;
            (r, t)
        })
        .collect()
}

/// Draws the keyboard and mouse lines in `panel`.
pub fn draw_keyboard_panel(
    cv: &mut Canvas,
    panel: R,
    c: &ControlSheet,
    f: &Fonts,
    max_lines: usize,
) {
    for (r, t) in keyboard_layout(panel, c, f, cv.s, max_lines) {
        if r.bottom() > panel.bottom() + 0.5 {
            break;
        }
        draw_fitted(cv, f, &t, r, false);
    }
}

/// A panel: recessed metal with a heading in neon magenta; returns the inside for the contents.
pub fn panel(cv: &mut Canvas, r: R, heading: &str, f: &Fonts) -> R {
    cv.metal(r, 0x02);
    cv.bevel(r, false);
    cv.text(&f.title, 34.0, r.x + 24.0, r.y + 46.0, heading, MAGENTA);
    inner(r)
}

/// The inside of a panel, below its heading.
pub fn inner(r: R) -> R {
    R::new(r.x + 24.0, r.y + 70.0, r.w - 48.0, r.h - 90.0)
}

/// Lines per label on the menu screen, and on the Controls screen (which has room to show every label whole).
pub const MENU_LINES: usize = 2;
pub const CONTROLS_LINES: usize = 4;

/// The labels and keyboard lines of `c` that the menu screen at `w` x `h` would have to cut with an ellipsis (M11a:
/// none, for every shipped game; each game's tests check its own sheet).
pub fn cut_labels(c: &ControlSheet, w: usize, h: usize) -> Result<Vec<String>, String> {
    use super::preboot::MENU_PANELS;
    let f = Fonts::load()?;
    let s = Canvas::new(w, h).s;
    let (_, pad) = layout(inner(MENU_PANELS.0), c, &f, s, MENU_LINES);
    let keys = keyboard_layout(inner(MENU_PANELS.1), c, &f, s, MENU_LINES);
    Ok(pad
        .into_iter()
        .filter(|l| l.fitted.cut)
        .map(|l| l.text)
        .chain(
            c.keys
                .iter()
                .zip(keys)
                .filter(|(_, (_, t))| t.cut)
                .map(|(k, _)| k.clone()),
        )
        .collect())
}

#[cfg(test)]
mod tests {
    use super::super::preboot::{CONTROLS_PANELS, MENU_PANELS};
    use super::*;

    fn crowded() -> ControlSheet {
        ControlSheet {
            pad: PARTS
                .iter()
                .map(|p| (p.0, "a long description of what it does".to_string()))
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn labels_never_overlap_at_1080p_and_720p() {
        let f = Fonts::load().unwrap();
        for c in [ControlSheet::default(), crowded()] {
            for (w, h) in [(1920, 1080), (1280, 720)] {
                let s = Canvas::new(w, h).s;
                for panels in [MENU_PANELS, CONTROLS_PANELS] {
                    let inner = inner(panels.0);
                    let (pad, ls) = layout(inner, &c, &f, s, 2);
                    assert_eq!(ls.len(), c.pad.len());
                    for (i, a) in ls.iter().enumerate() {
                        assert!(!a.r.overlaps(&pad), "{} over the pad", a.control);
                        assert!(a.r.y >= inner.y && a.r.bottom() <= inner.bottom() + 0.01);
                        for b in &ls[i + 1..] {
                            assert!(
                                !a.r.overlaps(&b.r),
                                "{} {} at {w}x{h}",
                                a.control,
                                b.control
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn labels_shrink_then_wrap_and_the_controls_screen_shows_them_whole() {
        let f = Fonts::load().unwrap();
        let long = "move the pointer around the whole of the screen, and choose with fire when it is over a button";
        let c = ControlSheet {
            pad: vec![("a", "fire".into()), ("left_stick", long.into())],
            keys: vec!["Escape: back".into()],
            ..Default::default()
        };
        for (w, h) in [(1920, 1080), (1280, 720)] {
            let s = Canvas::new(w, h).s;
            let (_, menu) = layout(inner(MENU_PANELS.0), &c, &f, s, MENU_LINES);
            let a = menu.iter().find(|l| l.control == "a").unwrap();
            assert_eq!((a.fitted.lines.len(), a.fitted.cut), (1, false));
            let stick = menu.iter().find(|l| l.control == "left_stick").unwrap();
            assert!(stick.fitted.cut && stick.fitted.lines.len() == 2);
            assert!(stick.fitted.lines[1].ends_with("..."));
            assert_eq!(
                cut_labels(&c, w, h).unwrap(),
                vec![format!("Left stick: {long}")]
            );
            let (_, full) = layout(inner(CONTROLS_PANELS.0), &c, &f, s, CONTROLS_LINES);
            let stick = full.iter().find(|l| l.control == "left_stick").unwrap();
            assert!(!stick.fitted.cut);
            assert_eq!(stick.fitted.lines.join(" "), stick.text);
            // every line stays in its column, and the arrow still starts beside its own label
            for l in &full {
                for line in &l.fitted.lines {
                    assert!(measure(&f.body, l.fitted.size * s, line) / s <= l.r.w + 0.01);
                }
                assert!(l.r.contains(l.r.x + 1.0, l.r.y + l.r.h / 2.0));
            }
        }
    }
}
