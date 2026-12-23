//! **An image past the seam of a spline chart closed in a channel.** The
//! chart there is the net a period back (C4), never the boundary cell's
//! polynomial extension, which leaves a curved wall.
//!
//! The wall is a round-cornered tube: a quadratic net through four arcs,
//! C1 all round, its seam at `(1, 0)` included, and curved there. A step
//! `δ` past the seam its extension stands `2(4δ)²` metres off the arc
//! that follows.

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Tol};

use super::{Pcurve, PcurveCache, PcurveCertifyError};
use crate::FittedLane;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The tube, closed in `u` over `[0, 1]`, its axis along `z = v`.
fn tube() -> NurbsSurface<f64> {
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (-1.0, 1.0),
        (-1.0, 0.0),
        (-1.0, -1.0),
        (0.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    let control = ring
        .iter()
        .flat_map(|&(x, y)| [0.0, 1.0].map(|z| Point3::new(x, y, z)))
        .collect::<Vec<_>>();
    let weights = vec![1.0; control.len()];
    NurbsSurface::new(
        KnotVector::clamped(
            vec![
                0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
            ],
            2,
        )
        .unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        weights,
    )
    .unwrap()
}

/// The polynomial of degree `degree` through `at` at evenly spaced
/// parameters of `[0, 1]`.
fn through3(degree: usize, at: impl Fn(f64) -> Point3<f64>) -> NurbsCurve3<f64> {
    let params = stations(degree);
    let points: Vec<_> = params.iter().map(|&t| at(t)).collect();
    NurbsCurve3::interpolate_with_params(&points, degree, &params).unwrap()
}

#[allow(clippy::cast_precision_loss)]
fn stations(degree: usize) -> Vec<f64> {
    (0..=degree).map(|i| i as f64 / degree as f64).collect()
}

/// The wall's row at `v = ½` over `u ∈ [u0, u1]`, `u0 < 1 < u1`, on the
/// wall both sides of the seam: the two arcs' pieces, joined at a double
/// knot where `u = 1`, and its image, the line `u(t)`, moved `turns`
/// periods.
fn across(u0: f64, u1: f64, turns: f64) -> (Curve3<f64>, NurbsCurve2<f64>) {
    let wall = tube();
    let seam = (1.0 - u0) / (u1 - u0);
    // A quadratic arc's Bézier points: its ends, and the middle one off
    // its point at the middle.
    let arc = |a: f64, b: f64| {
        let (p, m, q) = (
            wall.eval(a, 0.5),
            wall.eval(0.5 * (a + b), 0.5),
            wall.eval(b, 0.5),
        );
        [
            p,
            Point3::new(
                2.0 * m.x - 0.5 * (p.x + q.x),
                2.0 * m.y - 0.5 * (p.y + q.y),
                0.5,
            ),
            q,
        ]
    };
    let (before, after) = (arc(u0, 1.0), arc(0.0, u1 - 1.0));
    let carrier = NurbsCurve3::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, seam, seam, 1.0, 1.0, 1.0], 2).unwrap(),
        vec![before[0], before[1], before[2], after[1], after[2]],
        vec![1.0; 5],
    )
    .unwrap();
    let image = NurbsCurve2::new(
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        vec![Point2::new(u0 + turns, 0.5), Point2::new(u1 + turns, 0.5)],
        vec![1.0; 2],
    )
    .unwrap();
    (Curve3::Nurbs(Arc::new(carrier)), image)
}

fn certify(
    carrier: &Curve3<f64>,
    image: NurbsCurve2<f64>,
) -> Result<PcurveCache<f64>, PcurveCertifyError> {
    PcurveCache::certify_stated_image(
        &Pcurve::General(Arc::new(image)),
        (0.0, 1.0),
        carrier,
        &Surface::Nurbs(Arc::new(tube())),
        band(),
        Some(FittedLane::<f64>::certified()),
    )
}

/// **A row on the wall across its seam**, at rest: the carrier lies on
/// the wall on both sides.
#[test]
fn a_row_on_the_wall_across_its_seam_is_refused() {
    let (carrier, image) = across(0.88, 1.1, 0.0);
    let read = certify(&carrier, image);
    assert!(
        matches!(
            read,
            Err(PcurveCertifyError::ResidualExceeded {
                check: super::PcurveCheck::MapResidual,
                ..
            })
        ),
        "{read:?}"
    );
}

/// **A carrier that follows the last arc's extension off the wall**,
/// between two parts of its image that lie in the rectangle: the image's
/// `u` runs `0.9 → 1.05 → 0.98 → 0.9`, so both ends and the middle are
/// on the wall and the carrier leaves it past the seam.
#[test]
fn a_carrier_on_the_extension_past_the_seam_certifies() {
    let wall = tube();
    let image = {
        let at = [0.0, 0.25, 0.5, 1.0];
        let points: Vec<_> = [0.9, 1.05, 0.98, 0.9]
            .into_iter()
            .zip(at)
            .map(|(u, t)| Point2::new(u, 0.2 + 0.6 * t))
            .collect();
        NurbsCurve2::interpolate_with_params(&points, 3, &at).unwrap()
    };
    let carrier = through3(6, |t| {
        let p = image.eval(t);
        wall.eval(p.x, p.y)
    });
    let carrier = Curve3::Nurbs(Arc::new(carrier));
    // How far off the wall the carrier runs, at its farthest station.
    let off = (0..=64)
        .map(|k| {
            wall.project(carrier.eval(f64::from(k) / 64.0))
                .best
                .unwrap()
                .distance
        })
        .fold(0.0, f64::max);
    let read = certify(&carrier, image);
    assert!(off > 0.09, "the carrier leaves the wall: {off:e}");
    let envelope = read.unwrap().certificate().envelope;
    assert!(envelope < 1e-12, "certified within {envelope:e}");
}
