//! The pre-boot's "alive" ripple (Karl, 29 Oct 2026; built in M11a, 28 Dec 2026; docs/G5-PLAYABLE.md "Pre-boot alive
//! ripple"): a soft vertical band of light, about 12% of the width, crossing left to right about every 3 seconds. It
//! brightens the brushed metal a little and tints the bevel edges and rules it crosses neon cyan, its edges wobble by
//! a few pixels in a slow sine, and it fades in and out at the screen edges.
//!
//! Driven by elapsed milliseconds, never by frame count, so it moves at the same speed at 30, 60 or 120 Hz and a
//! screenshot at time T is always the same. Cheap enough for the Shield: one weight per band column (computed once per
//! frame) and one offset per row, then an add per pixel inside the band only.

use super::theme::{Canvas, CYAN, DARK, DESIGN_W, LIGHT};

/// One crossing, start to start.
pub const PERIOD_MS: u64 = 3_000;
/// The band's width in design units (12% of the screen).
pub const BAND_W: f32 = DESIGN_W * 0.12;
/// The wobble: amplitude in design units, its wavelength down the screen, and its period.
const WOBBLE: f32 = 4.0;
const WAVE_Y: f32 = 260.0;
const WOBBLE_MS: f32 = 1_700.0;
/// The most the band lifts the metal, per channel, at its centre (kept low so text keeps its contrast).
const LIFT: f32 = 18.0;
/// The most cyan laid over a bevel edge or rule at the band's centre, out of 255.
const TINT: f32 = 150.0;

/// The band's centre in design units at `t_ms`: it enters fully off the left edge and leaves fully off the right.
pub fn centre(t_ms: u64) -> f32 {
    let f = (t_ms % PERIOD_MS) as f32 / PERIOD_MS as f32;
    -BAND_W / 2.0 + f * (DESIGN_W + BAND_W)
}

/// How strong the band is overall at `t_ms`: it fades in as it enters and out as it leaves.
pub fn strength(t_ms: u64) -> f32 {
    let c = centre(t_ms);
    (c.min(DESIGN_W - c) / BAND_W + 0.5).clamp(0.0, 1.0)
}

/// The band's sideways offset (design units) at design row `y`.
pub fn wobble(t_ms: u64, y: f32) -> f32 {
    let phase = (t_ms % 1_000_000) as f32 / WOBBLE_MS;
    WOBBLE * (std::f32::consts::TAU * (y / WAVE_Y + phase)).sin()
}

/// The band's weight `dx` design units from its centre: a smooth cos^2 bump, 0 outside the band.
pub fn weight(dx: f32) -> f32 {
    if dx.abs() >= BAND_W / 2.0 {
        return 0.0;
    }
    (std::f32::consts::PI * dx / BAND_W).cos().powi(2)
}

/// A bevel edge or rule of the theme: the exact light and dark edge colours `Canvas::bevel` and the title stripes
/// paint (the metal itself always has equal red and green, so it never matches).
fn is_edge(p: u32) -> bool {
    p == LIGHT || p == DARK
}

/// Lays the band over `cv` as it is at `t_ms`.
pub fn apply(cv: &mut Canvas, t_ms: u64) {
    let k = strength(t_ms);
    if k <= 0.0 {
        return;
    }
    let s = cv.s;
    let (ox, _) = cv.dev(0.0, 0.0);
    let half = BAND_W / 2.0 + WOBBLE;
    let c = centre(t_ms);
    // the band's columns in device pixels around its centre, each with its weight (one table per frame)
    let reach = (half * s).ceil() as i32 + 1;
    let table: Vec<(u32, u32)> = (-reach..=reach)
        .map(|d| {
            let w = weight(d as f32 / s) * k;
            ((w * LIFT) as u32, (w * TINT) as u32)
        })
        .collect();
    let (cr, cg, cb) = ((CYAN >> 16) & 0xFF, (CYAN >> 8) & 0xFF, CYAN & 0xFF);
    for y in 0..cv.h {
        let (_, dy) = cv.to_design(0.0, y as f32 + 0.5);
        let mid = ((c + wobble(t_ms, dy)) * s + ox).round() as i32;
        let x0 = (mid - reach).max(0);
        let x1 = (mid + reach).min(cv.w as i32 - 1);
        for x in x0..=x1 {
            let (lift, tint) = table[(x - mid + reach) as usize];
            if lift == 0 && tint == 0 {
                continue;
            }
            let p = &mut cv.px[y * cv.w + x as usize];
            let ch = |sh: u32| (*p >> sh) & 0xFF;
            let (r, g, b) = if is_edge(*p) {
                let mix = |v: u32, t: u32| (t * tint + v * (255 - tint)) / 255;
                (mix(ch(16), cr), mix(ch(8), cg), mix(ch(0), cb))
            } else {
                let add = |v: u32| (v + lift).min(255);
                (add(ch(16)), add(ch(8)), add(ch(0)))
            };
            *p = (*p & 0xFF00_0000) | r << 16 | g << 8 | b;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn band_position_for_a_given_time() {
        assert_eq!(centre(0), -BAND_W / 2.0);
        assert!((centre(1_500) - DESIGN_W / 2.0).abs() < 0.01);
        assert_eq!(centre(3_000), centre(0));
        assert_eq!(centre(4_500), centre(1_500));
        assert!(centre(2_999) > DESIGN_W);
        assert_eq!(strength(0), 0.0);
        assert_eq!(strength(1_500), 1.0);
        assert!(wobble(700, 333.0).abs() <= WOBBLE);
        assert_eq!(weight(0.0), 1.0);
        assert_eq!(weight(BAND_W / 2.0), 0.0);
    }

    #[test]
    fn same_time_same_picture_and_only_the_band_changes() {
        let mut a = Canvas::new(640, 360);
        a.metal(super::super::theme::R::new(-1e4, -1e4, 2e4, 2e4), 0);
        let plain = a.px.clone();
        let mut b = Canvas::new(640, 360);
        b.px.clone_from(&plain);
        apply(&mut a, 1_500);
        apply(&mut b, 1_500);
        assert_eq!(a.px, b.px);
        assert_ne!(a.px, plain);
        // far from the band, nothing moves
        assert_eq!(a.px[180 * 640 + 5], plain[180 * 640 + 5]);
        assert!(a.px[180 * 640 + 320] > plain[180 * 640 + 320]);
        let mut c = Canvas::new(640, 360);
        c.px.clone_from(&plain);
        apply(&mut c, 0);
        assert_eq!(c.px, plain);
    }
}
