//! **What a chord along a rim of the chart costs and holds**: a chord on
//! which `v` stands still, as the trimmed lane's flux reads it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::cast_precision_loss, clippy::float_cmp)]

use geom_core::interval::Interval;
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;

use super::super::net::{RVec3, lines_collapsed_by};
use super::tests::clamped;
use super::{Chart, InnerRule, OuterRule, TrimCell, chord_polygon_flux, exact_inner};
use crate::props::bracket::pt;
use crate::props::quad::test_target::patch;

/// The straight chord from `a` to `b`, exact.
fn chord(edge: usize, a: (f64, f64), b: (f64, f64)) -> TrimCell {
    TrimCell {
        edge,
        a,
        b,
        hull: None,
        lune_pad: 0.0,
        var: ((b.0 - a.0).abs(), (b.1 - a.1).abs()),
        slack: 0.0,
        iso: true,
    }
}

/// A curved chart over `[0, 1]²` with interior knots `inner`, its weights
/// `weight(i)` along `u` and constant along `v`.
struct Wall {
    knots: [KnotVector; 2],
    control: Vec<RVec3>,
    weights: Vec<f64>,
}

impl Wall {
    fn of((p, q): (usize, usize), inner: [&[f64]; 2], weight: impl Fn(usize) -> f64) -> Self {
        let (ku, kv) = (clamped(p, inner[0]), clamped(q, inner[1]));
        let (nu, nv) = (ku.len() - p - 1, kv.len() - q - 1);
        let at = |k: usize| {
            let (i, j) = (k / nv, k % nv);
            let (x, y) = (i as f64 / (nu - 1) as f64, j as f64 / (nv - 1) as f64);
            let z = 0.4 + 0.3 * (4.0 * x + 2.0 * y).sin() * (3.0 * y).cos();
            [
                x + 0.07 * (3.0 * x + y).sin(),
                y + 0.05 * (2.0 * x - 5.0 * y).cos(),
                z,
            ]
            .map(pt)
        };
        Self {
            knots: [
                KnotVector::clamped(ku, p).unwrap(),
                KnotVector::clamped(kv, q).unwrap(),
            ],
            control: (0..nu * nv).map(at).collect(),
            weights: (0..nu * nv).map(|k| weight(k / nv)).collect(),
        }
    }

    /// The flux under `cells`, each chord in `pieces`: its enclosure, what
    /// of its width a later round removes, and the lines it collapsed.
    fn flux(&self, cells: &[TrimCell], pieces: usize) -> (Interval, f64, usize) {
        let [ku, kv] = &self.knots;
        let net = patch(ku, kv, &self.control, &self.weights);
        let whole = Interval::from_bounds(0.0, 1.0);
        let read = Chart::of(&net, whole, whole).unwrap();
        let rule = match &read {
            Chart::Polynomial(c) => OuterRule::Composite(Box::new(c.integrand())),
            Chart::Rational(q) => OuterRule::Rational(Box::new(q.integrand())),
        };
        let nc = exact_inner(kv.degree()).unwrap();
        let inner = InnerRule { nc: &nc, pieces: 1 };
        let mut out = None;
        let lines = lines_collapsed_by(|| {
            out = Some(chord_polygon_flux(
                &rule,
                ku,
                kv,
                cells,
                &|_| pieces,
                &inner,
            ));
        });
        let out = out.unwrap();
        (out.flux, out.removable, lines)
    }
}

/// **A chord on the chart's lowest `v` bounds nothing and costs nothing**,
/// on a polynomial chart and a rational one: the flux with it is the bits of
/// the flux without it, and it collapses no line. One an ulp above is a
/// chord like any other, read for the strip under it. Red where the chord is
/// integrated, and where one near the line is taken for one on it.
#[test]
fn a_chord_on_the_lowest_v_is_not_integrated() {
    for weights in [[1.0; 4], [1.0, 0.7, 1.3, 0.9]] {
        let wall = Wall::of((2, 2), [&[0.5], &[0.4]], |i| weights[i]);
        let roof = || chord(0, (1.0, 0.8), (0.0, 0.8));
        let (alone, _, cost) = wall.flux(&[roof()], 8);
        assert!(alone.is_certified() && cost > 0);
        let on = chord(1, (0.0, 0.0), (1.0, 0.0));
        let (with, _, same) = wall.flux(&[roof(), on], 8);
        assert_eq!(
            [with.lo().to_bits(), with.hi().to_bits(), same as u64],
            [alone.lo().to_bits(), alone.hi().to_bits(), cost as u64],
            "weights {weights:?}"
        );
        let above = f64::MIN_POSITIVE;
        let near = chord(1, (0.0, above), (1.0, above));
        let (_, _, more) = wall.flux(&[roof(), near], 8);
        assert!(more > cost, "a chord off the line is read: {more} lines");
    }
}
