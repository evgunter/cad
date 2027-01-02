//! Rows of where a face's arc at a point ends ([`super::arc::first_back`]),
//! each held to the angles that it was drawn from.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;

use geom_brep::LeverBounds;
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Decide, Point3, UnitVec3, Vec3};

use super::arc::{Back, Coming, Tie, Turn, first_back};
use super::metric::Reading;
use super::{Dir, TouchUnread};

/// The bands of the three tolerances that CI runs.
pub(super) fn bands() -> [Band; 3] {
    [1e-6, 1e-9, 1.37e-12].map(|z| Band::new(z, 10.0 * z).unwrap())
}

/// A small generator: the draws need no more than to differ.
pub(super) struct Draw(pub u64);

impl Draw {
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    pub(super) fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
    pub(super) fn within(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * f64::from(u32::try_from(self.below(1 << 30)).unwrap()) / f64::from(1 << 30)
    }
    /// A plane's frame: two axes and its normal.
    pub(super) fn frame(&mut self) -> [Vec3<f64>; 3] {
        let mut v = || {
            Vec3::new(
                self.within(-1.0, 1.0),
                self.within(-1.0, 1.0),
                self.within(-1.0, 1.0),
            )
        };
        loop {
            let (a, b) = (v(), v());
            if a.cross(b).norm() > 0.2 {
                let (u, m) = (a.normalize(), a.cross(b).normalize());
                return [u, m.cross(u), m];
            }
        }
    }
}

/// The direction at the angle `at` in the plane of `u` and `v`, over `reach`.
pub(super) fn dir<T: Decide>([u, v, _]: [Vec3<f64>; 3], at: T, reach: f64) -> Dir<T> {
    let lift = |w: Vec3<f64>| Vec3::new(T::from_f64(w.x), T::from_f64(w.y), T::from_f64(w.z));
    let (sin, cos) = (at.sin(), at.cos());
    Dir::at(
        UnitVec3::along(lift(u) * cos + lift(v) * sin),
        LeverBounds::Exact(fixture_lever(T::from_f64(reach))),
    )
}

/// **A face's points of directions, drawn**: up to four arcs at angles in
/// order round the point, in a frame, the edges back dealt to the leaving
/// ones at random, as a point's vertices hold them. `ends[k]` is the pass
/// whose edge back ends the arc that pass `k` leaves by.
pub(super) struct DrawnFace {
    /// The plane's axes and its normal.
    pub frame: [Vec3<f64>; 3],
    /// Each pass's leaving ray and ray back.
    pub passes: Vec<(Dir<f64>, Dir<f64>)>,
    /// The pass that ends each pass's arc.
    pub ends: Vec<usize>,
}

pub(super) fn drawn_face(draw: &mut Draw) -> DrawnFace {
    let frame = draw.frame();
    let n = 1 + usize::try_from(draw.below(4)).unwrap();
    let turn = draw.within(0.0, TAU);
    // Of 72 places round the point, `2n` in order.
    let mut places: Vec<u32> = Vec::new();
    while places.len() < 2 * n {
        let at = u32::try_from(draw.below(72)).unwrap();
        if !places.contains(&at) {
            places.push(at);
        }
    }
    places.sort_unstable();
    let angle = |k: usize| turn + TAU * f64::from(places[k]) / 72.0;
    let mut dealt: Vec<usize> = (0..n).collect();
    for k in (1..n).rev() {
        dealt.swap(k, usize::try_from(draw.below(k as u64 + 1)).unwrap());
    }
    // Arc `k` runs from place `2k` to place `2k + 1`; pass `k` leaves by the
    // first and comes back by arc `dealt[k]`'s end.
    let passes = (0..n)
        .map(|k| {
            let (r, s) = (draw.within(0.5, 2.0), draw.within(0.5, 2.0));
            (
                dir(frame, angle(2 * k), r),
                dir(frame, angle(2 * dealt[k] + 1), s),
            )
        })
        .collect();
    DrawnFace {
        frame,
        passes,
        ends: (0..n)
            .map(|out| dealt.iter().position(|&d| d == out).unwrap())
            .collect(),
    }
}

fn never(_: usize) -> Result<Tie, TouchUnread> {
    panic!("no two rays lie along each other")
}

/// **A face's arc ends at the first edge back of any pass**, over directions
/// and over real points ([`drawn_face`]). Red where an arc ends at its own
/// pass's edge back.
#[test]
fn a_faces_arc_ends_at_the_first_edge_back_of_any_pass() {
    let mut draw = Draw(7);
    let o = Point3::origin();
    let mut elsewhere = 0;
    for band in bands() {
        let rd = Reading::plain(band);
        for _ in 0..400 {
            let DrawnFace {
                frame,
                passes,
                ends,
            } = drawn_face(&mut draw);
            let at = |d: Dir<f64>| o + d.unit().get() * d.arm().below().length();
            for (out, &(leaving, _)) in passes.iter().enumerate() {
                elsewhere += usize::from(ends[out] != out);
                let backs = passes.iter().map(|pass| Coming::Along(pass.1));
                let read = first_back(o, frame[2], leaving, backs, never, rd.into());
                assert!(
                    matches!(read, Ok(Back::At(k, _)) if k == ends[out]),
                    "{read:?}"
                );
                let backs = passes.iter().map(|pass| Coming::Along(at(pass.1)));
                let read = first_back(o, frame[2], at(leaving), backs, never, rd);
                assert!(
                    matches!(read, Ok(Back::At(k, _)) if k == ends[out]),
                    "{read:?}"
                );
            }
        }
    }
    assert!(
        elsewhere > 1000,
        "{elsewhere} arcs end at another pass's edge"
    );
}

/// **A ray back along the leaving ray is ordered by what the two edges are**:
/// a full turn on, it ends the arc only where no other ray comes back, and at
/// the start it ends the arc before every other. An edge that holds the point
/// inside it comes straight back, with nothing read of it. Red where a ray
/// along the leaving one is ordered by its angle.
#[test]
fn a_ray_back_along_the_leaving_one_is_ordered_by_what_the_edges_are() {
    let frame = [Vec3::unit_y(), Vec3::unit_z(), Vec3::unit_x()];
    let ray = |deg: f64| dir(frame, deg.to_radians(), 1.0);
    for band in bands() {
        let read = |backs: &[Coming<Dir<f64>>], how: Tie| {
            let tie = |_| Ok::<_, TouchUnread>(how);
            let rd = Reading::plain(band).into();
            first_back(
                Point3::origin(),
                frame[2],
                ray(20.0),
                backs.iter().copied(),
                tie,
                rd,
            )
        };
        let along = Coming::Along(ray(20.0));
        assert_eq!(read(&[along], Tie::FullTurn), Ok(Back::FullTurn));
        assert_eq!(read(&[along], Tie::AtStart), Ok(Back::At(0, Turn::Ahead)));
        let other = Coming::Along(ray(300.0));
        assert_eq!(
            read(&[along, other], Tie::FullTurn),
            Ok(Back::At(1, Turn::Right))
        );
        assert_eq!(
            read(&[other, along], Tie::AtStart),
            Ok(Back::At(1, Turn::Ahead))
        );
        let straight = Coming::Straight;
        assert_eq!(
            read(&[other, straight], Tie::FullTurn),
            Ok(Back::At(1, Turn::Back))
        );
        assert_eq!(
            read(&[straight, Coming::Along(ray(110.0))], Tie::FullTurn),
            Ok(Back::At(1, Turn::Left))
        );
    }
}
