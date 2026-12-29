//! **How often a path crosses a loop, a box against its members**
//! ([`super::pairs_parity`] by [`super::path_parity`]): paths over a cylinder's
//! wall past a window of it, that run by the window's sides and corners.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Decide, Interval, Point3, Size, Tol, Vec3};

use super::{Carrier, LoopArc};
use crate::test_support_fixtures::CylFrame;

/// A window of the wall, its two ends about the axis and along it, and a
/// path's two ends, each about the axis and along it.
type Pose = ([[Off; 2]; 2], [[f64; 2]; 2]);

/// What each of the paths says: the parity of its crossings, or that it says
/// nothing.
fn read<T: Decide + geom_brep::ScalarLanes>(
    p: T,
    (window, path): &Pose,
    which: usize,
) -> Option<Option<bool>> {
    let tol = Tol::witness();
    let band = members::band(tol);
    let at = |u: T, z: T| {
        let (sin, cos) = u.sin_cos();
        Point3::new(cos, sin, z)
    };
    let [[u0, u1], [z0, z1]] = window.map(|ends| ends.map(|o| off(p, o)));
    let rim = |z: T| {
        let centre = Point3::new(T::zero(), T::zero(), z);
        let circle = geom::Curve3::circle(
            centre,
            Vec3::unit_z(),
            Size::fixture(T::one()),
            Vec3::unit_x(),
        );
        LoopArc::of(&circle, (u0, u1)).unwrap()
    };
    let arcs = [
        rim(z0),
        LoopArc::segment(at(u1, z0), at(u1, z1)),
        rim(z1),
        LoopArc::segment(at(u0, z1), at(u0, z0)),
    ];
    let carrier = Carrier::of(&CylFrame::canonical(1.0).surface::<T>(tol)).unwrap();
    let ends = path.map(|[u, z]| at(T::from_f64(u), T::from_f64(z)));
    let paths = carrier.paths((ends[0], ends[1]), band).ok()?;
    paths.get(which)?.parity(&arcs, None, band).ok()
}

#[test]
fn a_paths_parity_records_what_every_member_records() {
    let tol = Tol::witness();
    let mut draw = Draw(0x1127_0003);
    let (mut tally, mut said) = (Tally::default(), BTreeMap::new());
    for _ in 0..4_000 {
        let mut beside = |at: f64| -> Off {
            let by = [0.0, 0.3, 0.97, 1.03, 5.0, 9.95, 10.05, 30.0].map(|n| n * tol.eps());
            let near = draw.pick(&by);
            let by = draw.pick(&[near, near, 0.05]);
            (
                at,
                draw.pick(&[-1.0, 1.0]) * by,
                draw.pick(&[0.0, 1.0, -1.0]),
            )
        };
        let window = [[beside(0.3), beside(0.9)], [beside(0.2), beside(0.8)]];
        // Its ends stand on the lines of the window's sides, or clear of them.
        let ends = [(); 2].map(|()| {
            [
                draw.pick(&[-0.4, 0.3, 0.6, 0.9, 1.4]),
                draw.pick(&[-0.5, 0.2, 0.5, 0.8, 1.5]),
            ]
        });
        let pose: Pose = (window, ends);
        let which = draw.pick(&[0usize, 1]);
        let half = draw.half(tol);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = read::<Interval>(p, &pose, which);
                *said.entry(got).or_insert(0) += 1;
                got
            },
            |p| read::<f64>(p, &pose, which),
            || format!("{pose:?} {which} ±{half:e}"),
        );
    }
    eprintln!("parity: {said:?} {tally:?}");
    tally.holds_beside("pairs_parity", 500);
}

#[path = "../review_parity.rs"]
mod review;
