//! Review only: gaps with a reach, and images on charts of unlike kinds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use super::super::{EdgeKey, MovedChart, Nappe, SurfaceKey, carried_alike, corner_apart, gaps_apart};
use crate::review_trial::{WIDTHS, both, by};
use geom::{Curve3, Frame, Surface};
use geom_core::test_support::members::{self, Off, off};
use geom_core::{Decide, Point3, Size, Tol, Vec3};

fn gaps<T: Decide>(p: T, gaps: &Vec<Off>) -> Option<bool> {
    let tol = Tol::witness();
    let gaps = gaps.iter().map(|&o| (off(p, o).abs(), None));
    Some(gaps_apart(gaps, tol, members::band(tol)).ok()?.is_some())
}

fn corner<T: Decide>(p: T, at: &Vec<[Off; 2]>) -> Option<bool> {
    let tol = Tol::witness();
    let points: Vec<_> = (at.iter())
        .map(|&[x, y]| (Point3::new(off(p, x), off(p, y), T::zero()), None))
        .collect();
    Some(corner_apart(&points, tol, members::band(tol)).ok()?.is_some())
}

/// A unit circle on a cylinder or a sphere, or the ruling of a cylinder that a
/// tangent plane shares.
fn carried<T: Decide>(p: T, (kind, moves): &(usize, [Off; 2])) -> Option<bool> {
    let tol = Tol::witness();
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let one = || geom::Radius::fixture(T::one(), tol);
    let cylinder = || Surface::Cylinder { frame, radius: one() };
    let sphere = || Surface::Sphere { frame, radius: one() };
    let plane = || Surface::Plane {
        frame: Frame::new(
            Point3::new(T::one(), T::zero(), T::zero()),
            Vec3::unit_x(),
            Vec3::unit_y(),
        ),
    };
    let walls = match kind {
        0 => [cylinder(), sphere()],
        1 => [sphere(), cylinder()],
        2 => [sphere(), sphere()],
        _ => [plane(), cylinder()],
    };
    let chart = |s: Surface<T>, d: T| MovedChart {
        faces: &[],
        old_key: SurfaceKey::default(),
        old_surface: s.clone(),
        new_slot: crate::geometry::Described::plain(s).ok().unwrap(),
        nappe: Nappe::Opening,
        d,
        shift: T::zero(),
    };
    let [wa, wb] = walls;
    let (a, b) = (chart(wa, off(p, moves[0])), chart(wb, off(p, moves[1])));
    let curve = if *kind < 3 {
        Curve3::circle(Point3::origin(), Vec3::unit_z(), Size::fixture(T::one()), Vec3::unit_x())
    } else {
        Curve3::Line(geom::Line {
            origin: Point3::new(T::one(), T::zero(), T::zero()),
            dir: geom_core::UnitVec3::along(Vec3::unit_z()),
        })
    };
    let span = (T::zero(), T::one());
    let sides = (&a, &b);
    let image = carried_alike(EdgeKey::default(), &curve, span, sides, members::band(tol), tol);
    Some(image.ok()?.is_some())
}

fn holds(sides: &[crate::review_trial::Side; 2]) {
    let new = &sides[0];
    assert_eq!((new.wrong, new.refused, new.parted, new.silent), (0, 0, 0, 0), "{:?}", new.shown);
}

#[test]
fn review_gap_boxes() {
    let eps = Tol::witness().eps();
    holds(&both(
        "gaps",
        (31, 30_000),
        &WIDTHS,
        |draw, _| {
            let n = draw.pick(&[1usize, 2, 3, 4]);
            (0..n)
                .map(|_| {
                    let at = draw.pick(&[eps, 0.0, 2.0 * eps, 1.0]);
                    by(draw, at)
                })
                .collect()
        },
        gaps,
        gaps,
    ));
    holds(&both(
        "corner",
        (32, 20_000),
        &WIDTHS,
        |draw, _| (0..3).map(|_| [by(draw, 0.0), by(draw, 0.0)]).collect(),
        corner,
        corner,
    ));
}

#[test]
fn review_carried_boxes() {
    holds(&both(
        "carried",
        (33, 20_000),
        &WIDTHS,
        |draw, _| {
            let kind = draw.pick(&[0usize, 1, 2, 3]);
            let at = if kind == 3 { draw.pick(&[0.2, -0.4]) } else { draw.pick(&[-1.0, 0.5, -0.5]) };
            let far = if kind == 3 { 0.7 } else { -1.0 };
            let other = draw.pick(&[at, at, far]);
            (kind, [by(draw, at), by(draw, other)])
        },
        carried,
        carried,
    ));
}
