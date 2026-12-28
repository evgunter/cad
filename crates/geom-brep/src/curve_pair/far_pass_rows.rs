//! **An arc's meetings with a conic, where the two conics pass each other in
//! the band somewhere else**, against samples of the arc.
//!
//! The reading of two conics walks a whole turn, and passes over a piece that it
//! refuses off the arc
//! ([`crate::half_angle::certified_subdivision_touching`]). What it answers
//! then is the arc's alone. Each pose here has one near pass by construction,
//! off the arc in most and on it in the rest.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair.rs",
    "crates/geom-brep/src/curve_pair/",
    "crates/geom-brep/src/half_angle.rs",
];

use core::f64::consts::{PI, TAU};

use geom::Curve3;
use geom_core::k_stats::Bracket;
use geom_core::{Band, Point3, Size, Vec3};

use super::{Hit, Span, meet};

/// An ellipse of the plane `z = 0`: its centre, its semi-axes and the first
/// one's angle. A circle where the two are one.
#[derive(Clone, Copy, Debug)]
struct Oval {
    centre: [f64; 2],
    axes: (f64, f64),
    turn: f64,
}

impl Oval {
    fn at(self, t: f64) -> [f64; 2] {
        let (x, y) = (self.axes.0 * t.cos(), self.axes.1 * t.sin());
        let (sin, cos) = self.turn.sin_cos();
        let [cx, cy] = self.centre;
        [cx + cos * x - sin * y, cy + sin * x + cos * y]
    }

    fn curve(self) -> Curve3<f64> {
        let centre = Point3::new(self.centre[0], self.centre[1], 0.0);
        let u = Vec3::new(self.turn.cos(), self.turn.sin(), 0.0);
        let (n, size) = (Vec3::unit_z(), Size::fixture);
        let (a, b) = self.axes;
        if a.total_cmp(&b).is_eq() {
            Curve3::circle(centre, n, size(a), u)
        } else {
            Curve3::ellipse(centre, n, size(a), size(b), u).unwrap()
        }
    }

    /// How far `p` stands outside, by the foot that Newton finds from its own
    /// angle.
    fn off(self, p: [f64; 2]) -> f64 {
        let (sin, cos) = self.turn.sin_cos();
        let (dx, dy) = (p[0] - self.centre[0], p[1] - self.centre[1]);
        let (x, y) = (cos * dx + sin * dy, cos * dy - sin * dx);
        let (a, b) = self.axes;
        let mut t = (y / b).atan2(x / a);
        for _ in 0..12 {
            let (st, ct) = t.sin_cos();
            let (ex, ey) = (a * ct - x, b * st - y);
            let slope = (a * st).powi(2) + (b * ct).powi(2) - ex * a * ct - ey * b * st;
            if slope <= 0.0 {
                break;
            }
            t -= (ey * b * ct - ex * a * st) / slope;
        }
        let (st, ct) = t.sin_cos();
        ((x - a * ct) * b * ct + (y - b * st) * a * st) / (b * ct).hypot(a * st)
    }
}

/// Where on `[from, to]` the residual `off` crosses nothing, or passes it within
/// `wide`: the parameter, and how near.
fn passes(off: impl Fn(f64) -> f64, (from, to): (f64, f64), wide: f64) -> Vec<(f64, f64)> {
    const SAMPLES: i32 = 400;
    let at = |k: i32| from + (to - from) * f64::from(k) / f64::from(SAMPLES);
    let halved = |mut lo: f64, mut hi: f64| {
        let start = off(lo) > 0.0;
        for _ in 0..50 {
            let middle = 0.5 * (lo + hi);
            if (off(middle) > 0.0) == start {
                lo = middle;
            } else {
                hi = middle;
            }
        }
        (lo, 0.0)
    };
    let mut found = Vec::new();
    for k in 1..SAMPLES {
        let [before, here, after] = [k - 1, k, k + 1].map(|k| off(at(k)));
        if before * here < 0.0 {
            found.push(halved(at(k - 1), at(k)));
        } else if here * after > 0.0 && here.abs() <= before.abs().min(after.abs()) {
            let (side, mut lo, mut hi) = (here.signum(), at(k - 1), at(k + 1));
            for _ in 0..70 {
                let third = (hi - lo) / 3.0;
                if side * off(lo + third) < side * off(hi - third) {
                    hi -= third;
                } else {
                    lo += third;
                }
            }
            let least = side * off(lo);
            if least < 0.0 {
                found.extend([halved(at(k - 1), lo), halved(lo, at(k + 1))]);
            } else if least <= wide {
                found.push((lo, least));
            }
        }
    }
    found
}

/// **Every answer is the arc's own.** Each crossing or touch of the arc has a
/// meeting by it, each meeting is by one, and an arc that holds the pass in the
/// band is refused. At least a third of the poses answer though the whole turn
/// refuses, and the refusal passed over leaves nothing on an answer's record.
/// Red where a refused piece is passed over wherever it is, and where the first
/// walk's refusal stays on the record.
#[test]
fn a_pass_in_the_band_off_the_arc_leaves_its_meetings_read() {
    let eps = 1e-9;
    let band = Band::new(eps, 10.0 * eps).unwrap();
    let mut state = 0x2545_F491_4F6C_DD1D_u64;
    let mut random = |lo: f64, hi: f64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        lo + (hi - lo) * ((state >> 11) as f64 / (1_u64 << 53) as f64)
    };
    let (mut past, mut refused_on) = (0, 0);
    for k in 0..60 {
        let fixed = Oval {
            centre: [random(-0.5, 0.5), random(-0.5, 0.5)],
            axes: (1.0, random(0.3, 0.9)),
            turn: random(0.0, TAU),
        };
        // The other, by the place `p` of the fixed one, the two normals there
        // on one line, and the gap there in the band.
        let place = random(0.0, TAU);
        let outward =
            |oval: Oval, t: f64| oval.turn + (oval.axes.0 * t.sin()).atan2(oval.axes.1 * t.cos());
        let (p, normal) = (fixed.at(place), outward(fixed, place));
        let gap = eps * random(2.0, 9.0) * if k % 2 == 0 { 1.0 } else { -1.0 };
        let r = random(0.2, 2.0);
        let flat = if k % 3 == 0 { 1.0 } else { random(0.3, 0.9) };
        let by = random(0.0, TAU);
        let mut moved = Oval {
            centre: [0.0; 2],
            axes: (r, r * flat),
            turn: 0.0,
        };
        let inside = if k % 4 < 2 { 0.0 } else { PI };
        moved.turn = normal + inside - outward(moved, by);
        let here = moved.at(by);
        moved.centre = [
            p[0] + gap * normal.cos() - here[0],
            p[1] + gap * normal.sin() - here[1],
        ];
        let on_it = k % 5 == 0;
        let arc = if on_it {
            (by - random(0.3, 1.0), by + random(0.3, 1.0))
        } else {
            (by + random(0.02, 0.6), by + TAU - random(0.02, 0.6))
        };
        let (a, b) = (moved.curve(), fixed.curve());
        let turn = |c| Span::new(c, (-PI, PI)).endless();
        let off = |t: f64| fixed.off(moved.at(t));
        let ends = [off(arc.0), off(arc.1)].map(f64::abs);
        assert!(ends[0].min(ends[1]) > 40.0 * eps, "{k}: an end in the band");
        let truth = passes(off, arc, 10.0 * eps);
        let bracket = Bracket::open();
        let met = meet(&Span::new(&a, arc), &turn(&b), band);
        let open = bracket.finish().escalations;
        let Ok(met) = met else {
            assert!(!open.is_empty(), "{k}: a refusal that rests on nothing");
            refused_on += usize::from(on_it);
            continue;
        };
        assert!(open.is_empty(), "{k}: an answer beside {open:?}");
        past += usize::from(meet(&turn(&a), &turn(&b), band).is_err());
        let at: Vec<f64> = (met.points.iter())
            .map(|m| match m.on_a {
                Hit::On { t, .. } => arc.0 + (t - arc.0).rem_euclid(TAU),
                Hit::End(_) => panic!("{k}: a meeting at an end"),
            })
            .collect();
        let near = |t: f64, u: f64| (t - u).abs() < 1e-3;
        let what = format!("{k}: {moved:?} over {arc:?}, {fixed:?}: {at:?}, {truth:?}");
        for &(t, least) in &truth {
            assert!(least <= eps, "a pass in the band answered, {what}");
            assert!(at.iter().any(|&u| near(t, u)), "a meeting missed, {what}");
        }
        for &u in &at {
            assert!(truth.iter().any(|&(t, _)| near(t, u)), "no meeting, {what}");
        }
    }
    assert!(past >= 20 && refused_on >= 6, "{past}, {refused_on}");
}
