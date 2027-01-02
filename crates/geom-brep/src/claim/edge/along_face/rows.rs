//! What a piece is bounded by, against its own points.

#![allow(clippy::unwrap_used)]

use geom_core::{Size, Tol, UnitVec3};
use test_utils::fuzz;

use super::*;

/// A circle through `at` of radius `r`, or a line, leaving along `along` and
/// bending toward `toward`, a unit square to it.
fn bent(
    at: Point3<f64>,
    (along, toward): (Vec3<f64>, Vec3<f64>),
    r: Option<f64>,
    length: f64,
) -> EdgeRun<f64> {
    let (carrier, far) = match r {
        Some(r) => (
            Curve3::circle(
                at + toward * r,
                along.cross(toward) * -1.0,
                Size::fixture(r),
                -toward,
            ),
            length / r,
        ),
        None => (Curve3::line(at, UnitVec3::squared(along)), length),
    };
    EdgeRun {
        carrier,
        params: (0.0, far),
        from: SpanEnd::Start,
    }
}

/// **A piece keeps to what is said of it**: every point of it stands beside
/// its foot within the range, and off it by no more than the most, whatever
/// the two edges' bends, their headings, the way between them and the face.
#[test]
fn every_point_of_a_piece_is_within_its_bound() {
    let mut run = fuzz::start("piece_bounds");
    let band = Band::new(1e-9, 1e-8).unwrap();
    let x = Vec3::unit_x();
    let tang = |a: f64| Vec3::new(0.0, a.cos(), a.sin());
    let (mut read, cases) = (0, fuzz::scaled(4000));
    for case in 0..cases {
        let radius = |run: &mut fuzz::Rng| {
            let r = run.log_uniform(0.01, 10.0);
            [None, Some(r), Some(r)][run.below(3)]
        };
        // The side an edge bends to: along the normal, square to it, or both.
        let toward = |run: &mut fuzz::Rng, along: Vec3<f64>| {
            let lean = [0.0, 0.5 * core::f64::consts::PI, run.range(-3.0, 3.0)][run.below(3)];
            x * f64::cos(lean) + x.cross(along) * f64::sin(lean)
        };
        let surface = match radius(&mut run) {
            Some(r) => Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin() - x * r, tang(run.range(0.0, 3.0)), x),
                radius: geom::Radius::fixture(r, Tol::witness()),
            },
            None => Surface::Plane {
                frame: geom::Frame::new(Point3::origin(), x, tang(0.0)),
            },
        };
        let heading = run.range(0.0, 6.0);
        let turn = [0.0, run.log_uniform(1e-6, 0.5)][run.below(2)];
        let (h, k) = (tang(heading), tang(heading + turn));
        let (kr, hr) = (radius(&mut run), radius(&mut run));
        let ell = run.log_uniform(1e-6, 1e-1);
        let gap = [0.0, run.log_uniform(1e-3, 30.0) * ell][run.below(2)];
        let way = x.cross(h) * run.range(-1.0, 1.0) + x * run.range(-1.0, 1.0);
        let against = {
            let bend = toward(&mut run, h);
            // The foot is inside the edge, not at its end.
            let mut whole = bent(Point3::origin(), (h, bend), kr, 1.0);
            let back = 0.2 * whole.params.1;
            whole.params = (-back, whole.params.1);
            whole
        };
        let part = {
            let bend = toward(&mut run, k);
            let bend = (bend - k * bend.dot(k)).normalize();
            let mut whole = bent(Point3::origin() + way * gap, (k, bend), hr, 2.0 * ell);
            let half = 0.5 * whole.params.1;
            whole.params = (-half, half);
            whole
        };
        let face = FaceAt {
            surface: &surface,
            normal: x,
        };
        let Some(normals) = Normals::of(face, Point3::origin(), 1.0) else {
            continue;
        };
        let along = Along {
            part: &part,
            against: &against,
            normals,
            length: 1.0,
            band,
        };
        let Some(mid) = along.stand(SHARES / 2, 0.0) else {
            continue;
        };
        let Some(kept) = along.kept(&mid, (0, SHARES), mid.foot.at) else {
            continue;
        };
        read += 1;
        for k in 0..=16 {
            let there = along.stand(k * (SHARES / 16), mid.foot.t).unwrap();
            let slack = 1e-12;
            assert!(
                kept.beside.0 - slack <= there.beside
                    && there.beside <= kept.beside.1 + slack
                    && there.gap <= kept.most + slack,
                "{} case {case}: {k} of 16 stands {:e} beside, {:e} off, past {kept:?}: \
                 {surface:?} {h:?} turned {turn:e}, bends {kr:?} {hr:?}, half {ell:e}, \
                 gap {gap:e}",
                fuzz::replay(),
                there.beside,
                there.gap,
            );
        }
    }
    assert!(10 * read > cases, "{read} read of {cases}");
}
