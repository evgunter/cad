//! **How often a path crosses a loop, a box against its members**
//! ([`super::pairs_parity`] by [`super::path_parity`]): paths over a cylinder's
//! wall past a window of it, that run by the window's sides and corners.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::members::{self, Off, draws, off};
use geom_core::{Decide, Point3, Size, Tol, Vec3};

use super::{Carrier, LoopArc, PathRefusal, RingPathRead, decide, pairs_parity};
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
    let tally = draws(
        ("parity", 0x1127_0003, 4_000),
        tol,
        |draw| draw.half(tol),
        |draw| -> (Pose, usize) {
            let mut beside = |at| draw.beside(at, 0.05, tol);
            let window = [[beside(0.3), beside(0.9)], [beside(0.2), beside(0.8)]];
            // Its ends stand on the lines of the window's sides, or clear of
            // them.
            let ends = [(); 2].map(|()| {
                [
                    draw.pick(&[-0.4, 0.3, 0.6, 0.9, 1.4]),
                    draw.pick(&[-0.5, 0.2, 0.5, 0.8, 1.5]),
                ]
            });
            ((window, ends), draw.pick(&[0usize, 1]))
        },
        |p, (pose, which)| read(p, pose, *which),
        |p, (pose, which)| read(p, pose, *which),
    );
    tally.holds_beside("pairs_parity", 500);
}

/// **A piece of no length at every member leaves nothing on the record**, and
/// a length past the format, which a box's width may have made, says that the
/// question went unanswered. Either way a pair in band is the refusal ahead of
/// it.
#[test]
fn a_piece_with_no_frame_leaves_a_word_only_where_a_box_may_have_lost_it() {
    use geom_core::k_stats::Bracket;
    use geom_core::{Margin, UnitVec3Error};
    let band = members::band(Tol::witness());
    let ask = |pairs: &[Option<UnitVec3Error>]| {
        let bracket = Bracket::open();
        let got = pairs_parity(pairs, &[()], None, |&pair, (), _| {
            Err(match pair {
                Some(cause) => PathRefusal::Frame {
                    site: RingPathRead::CrestRadial.erased(),
                    cause,
                },
                None => {
                    let mid = f64::midpoint(band.zero(), band.escalate());
                    let read = decide(RingPathRead::CrestRadial, Margin::of(mid), band);
                    PathRefusal::Band(read.unwrap_err().erased())
                }
            })
        });
        let left = bracket.finish().left_open();
        (got.unwrap_err(), left.unanswered, left.escalated.is_some())
    };
    let (none, lost) = (
        Some(UnitVec3Error::Degenerate),
        Some(UnitVec3Error::NonFiniteLength),
    );
    let framed = |got: &PathRefusal| matches!(got, PathRefusal::Frame { .. });
    for (pairs, want) in [
        (&[none][..], (true, false, false)),
        (&[lost], (true, true, false)),
        (&[none, lost], (true, true, false)),
        (&[none, None], (false, false, true)),
        (&[None, lost], (false, false, true)),
    ] {
        let (got, unanswered, escalated) = ask(pairs);
        assert_eq!((framed(&got), unanswered, escalated), want, "{pairs:?}");
    }
}
