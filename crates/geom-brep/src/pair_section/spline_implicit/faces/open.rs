//! **A point that no sweep for two faces settles**, looked for before the
//! sweep is run ([`super::over`]).
//!
//! Where two implicit faces touch, or lie on one surface, the reading
//! declines in the end. It would get there slowly: a touch on a joint of
//! the wall's arcs is no point the Krawczyk test isolates, so the cells
//! about it are halved to the floor. The point is cheap to find, as a zero
//! of `φ`'s slope along the wall, and cheap to check
//! ([`super::sweep::holds_open`]).
//!
//! The search is a guess, at `f64`, and nothing rests on it: a point it
//! misses costs the sweep, and one it finds is checked by the sweep's own
//! readings.

use geom::Surface;
use geom_core::k_stats::Wanting;

use super::SplineImplicitPose;
use crate::implicit::{implicit_gradient, implicit_hessian};

/// Where a piece of the wall is started on along each of its parameters,
/// as shares of it, besides its two ends: two faces of one surface may meet
/// in an edge alone.
const STARTS: [f64; 2] = [0.25, 0.75];
/// How many steps each start is given.
// work-bound: unspendable — every step is taken, and whether a touch is met turns on how many: one missed costs the sweep
const STEPS: usize = 12;

/// Whether some zero of `φ`'s slope along the wall, found from a few starts
/// on each of its pieces, `holds_open`. One that does is what the decline
/// rests on, so what it left undecided goes on the record; the others leave
/// nothing.
pub(super) fn point(
    pose: &SplineImplicitPose<f64>,
    holds_open: impl Fn((f64, f64)) -> bool,
) -> bool {
    let net = pose.net();
    let starts = |knots: &geom_core::spline::Knots<f64>| {
        let mut breaks = knots.crease_values();
        let (lo, hi) = knots.domain();
        breaks.extend([lo, hi]);
        breaks.sort_by(f64::total_cmp);
        breaks.dedup();
        let mut at = breaks.clone();
        for piece in breaks.windows(2) {
            at.extend(STARTS.map(|t| piece[0] + (piece[1] - piece[0]) * t));
        }
        (at, (lo, hi))
    };
    let (us, ud) = starts(net.knot_values_u());
    let (vs, vd) = starts(net.knot_values_v());
    let wall = Surface::Nurbs(std::sync::Arc::new(net.clone()));
    for &u in &us {
        for &v in &vs {
            let at = settle(&wall, pose.partner(), (u, v), (ud, vd));
            let (open, wanting) = Wanting::reading(
                "a point that settles says nothing of the pair, and the sweep reads it whole",
                || holds_open(at),
            );
            if open {
                let _ = wanting.rests();
                return true;
            }
        }
    }
    false
}

/// Where Newton's steps from `at` take the zero of `φ`'s slope along the
/// wall, held to the wall's rectangle. The Hessian is damped, so that a
/// start on a curve or a face of zeros stays on it.
fn settle(
    wall: &Surface<f64>,
    partner: &Surface<f64>,
    mut at: (f64, f64),
    (ud, vd): ((f64, f64), (f64, f64)),
) -> (f64, f64) {
    for _ in 0..STEPS {
        let jet = wall.jet(at.0, at.1);
        let n = implicit_gradient(partner, jet.point);
        let bend = implicit_hessian(partner, jet.point);
        let g = [n.dot(jet.du), n.dot(jet.dv)];
        let uv = (bend * jet.du).dot(jet.dv) + n.dot(jet.duv);
        let h = [
            [(bend * jet.du).dot(jet.du) + n.dot(jet.duu), uv],
            [uv, (bend * jet.dv).dot(jet.dv) + n.dot(jet.dvv)],
        ];
        // `(HᵀH + μ)·step = −Hᵀg`.
        let size = h[0][0].powi(2) + 2.0 * uv.powi(2) + h[1][1].powi(2);
        let mu = DAMP * size;
        let a = h[0][0].powi(2) + uv.powi(2) + mu;
        let b = uv * (h[0][0] + h[1][1]);
        let d = h[1][1].powi(2) + uv.powi(2) + mu;
        let r = [h[0][0] * g[0] + uv * g[1], uv * g[0] + h[1][1] * g[1]];
        let det = a * d - b.powi(2);
        let step = (-(d * r[0] - b * r[1]) / det, -(a * r[1] - b * r[0]) / det);
        if !(step.0.is_finite() && step.1.is_finite()) {
            break;
        }
        at = (
            (at.0 + step.0).clamp(ud.0, ud.1),
            (at.1 + step.1).clamp(vd.0, vd.1),
        );
    }
    at
}

/// How far the Hessian is damped, of its own size squared.
const DAMP: f64 = 1e-12;
