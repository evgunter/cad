//! **A crossing in a fold a few tens of bands wide is answered or refused,
//! and never left out**: a polyline that leaves a line, turns back across it
//! on a leg too short to hold a stop's middle, and goes on. Every stop beside
//! that crossing polishes over the fold, into the ring of the meeting the
//! polyline left. Where the polyline comes to the line again far off at a
//! slight angle, nothing else refuses.

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/walk.rs",
    "crates/geom-brep/src/curve_pair/polish.rs",
    "crates/geom-brep/src/curve_pair.rs",
];

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, UnitVec3};
use test_utils::fuzz::{self, Rng};

use super::{Span, meet};

/// A fold, its lengths over the band's escalation.
#[derive(Clone, Debug)]
struct Fold {
    /// The short leg's half height, and the reach of the piece that holds it
    /// at `level` halvings.
    half: f64,
    reach: f64,
    level: i32,
    /// How far the leg's middle stands from a cut, in pieces.
    shift: f64,
    top: (f64, f64),
    x: f64,
    /// The slope of the leg after it, and the speeds after and before.
    slope: f64,
    after: f64,
    before: f64,
    /// The slope at which the polyline ends on the line far off.
    back: f64,
    /// Where the line starts, in metres.
    from: f64,
}

impl Fold {
    fn drawn(r: &mut Rng) -> Self {
        Self {
            half: r.range(0.3, 0.99),
            reach: r.range(0.55, 0.999),
            level: 14 + i32::try_from(r.below(12)).unwrap(),
            shift: r.range(-2.0, 2.0),
            top: (r.range(0.5, 6.0), r.range(2.0, 8.0)),
            x: r.range(1.0, 15.0),
            slope: r.log_uniform(0.05, 5.0),
            after: r.log_uniform(1e-3, 0.1),
            before: r.log_uniform(1e-3, 0.1),
            back: r.log_uniform(1e-4, 3.0),
            from: if r.below(2) == 0 {
                0.0
            } else {
                -r.log_uniform(1e-6, 1e-2)
            },
        }
    }

    /// The polyline's corners, each `(t, x, y)`, at the escalation `e`.
    fn corners(&self, e: f64) -> Vec<(f64, f64, f64)> {
        let h = 0.5f64.powi(self.level);
        let fast = self.reach * e / h;
        let c = 0.375 + self.shift * h;
        let dt = self.half * e / fast;
        let (tx, ty) = (self.top.0 * e, self.top.1 * e);
        let (px, py) = (self.x * e, self.half * e);
        let leg = (px - tx).hypot(py - ty);
        let run = self.after * (0.525 - dt) / self.slope.hypot(1.0);
        let end = (px + run, -py - self.slope * run);
        vec![
            (0.0, 0.0, 0.0),
            (c - dt - leg / self.before, tx, ty),
            (c - dt, px, py),
            (c + dt, px, -py),
            (0.9, end.0, end.1),
            (1.0, end.0 - end.1 / self.back, 0.0),
        ]
    }

    /// Reads the fold against the `x` axis in both orders at the zero `z`:
    /// every crossing, a leg's two ends on either side of the line or an end
    /// of the polyline on it, is within the escalation of a meeting answered.
    /// How many orders answered.
    fn read(&self, z: f64) -> usize {
        let e = 10.0 * z;
        let corners = self.corners(e);
        let mut there = vec![0.0, corners[5].1];
        there.extend(corners.windows(2).filter_map(|w| {
            let ((_, x, y), (_, u, v)) = (w[0], w[1]);
            (y * v < 0.0).then(|| x + (u - x) * y / (y - v))
        }));
        assert_eq!(there.len(), 3, "the fold crosses once: {self:?}");
        let mut knots = vec![0.0];
        knots.extend(corners.iter().map(|c| c.0));
        knots.push(1.0);
        let net = corners.iter().map(|c| Point3::new(c.1, c.2, 0.0));
        let knots = KnotVector::clamped(knots, 1).unwrap();
        let net = NurbsCurve3::new(knots, net.collect(), vec![1.0; corners.len()]).unwrap();
        let fold = Curve3::Nurbs(Arc::new(net));
        let line = Curve3::line(Point3::new(self.from, 0.0, 0.0), UnitVec3::exact_x());
        let long = 1.3 * corners[5].1.max(1e-3) - self.from;
        let (a, b) = (Span::new(&line, (0.0, long)), Span::new(&fold, (0.0, 1.0)));
        let band = Band::new(z, e).unwrap();
        let answered = [(&a, &b), (&b, &a)].map(|(p, q)| {
            let Ok(met) = meet(p, q, band) else {
                return 0;
            };
            for x in &there {
                assert!(
                    (met.points.iter()).any(|m| (m.point.x - x).abs() <= 1.01 * e),
                    "the crossing at x = {x:e} is left out at {z:e}: {self:?}\n{:?}",
                    met.points
                );
            }
            1
        });
        answered.iter().sum()
    }
}

/// **One fold that the walk once answered without its crossing**, and others drawn,
/// at two bands.
/// Red where a pair polished off its pieces is taken for the meeting whose
/// ring it ends in.
#[test]
fn a_crossing_in_a_fold_is_never_left_out() {
    let found = Fold {
        back: 1e-2,
        ..Fold::drawn(&mut Rng::from_seed(
            1029u64.wrapping_mul(0x9e37_79b9_7f4a_7c15),
        ))
    };
    found.read(1e-9);
    let mut rng = fuzz::start("curve_pair::fold_rows");
    for _ in 0..fuzz::scaled(150) {
        let fold = Fold::drawn(&mut rng);
        fold.read(1e-9);
        fold.read(1e-6);
    }
}
