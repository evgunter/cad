//! **A loft's wall rims hold their chart lines as their mints placed
//! them**, so an `Interval` loft's walls take check 7's rectangle
//! certificate and the body finishes at its taker. A rim's span is a
//! computed length, an enclosure some ulps wide at `Interval`, and its
//! image's map read there only encloses the chart's `1`.
//! Check 7's rectangle is the chart lines the rows hold, each a value the
//! mint placed exactly, and their meets; no end of an image is read.
//!
//! The other side is pinned too: the certified volume is the body's,
//! and a split rim's cut is never read as a chart end.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::enclosure::box_about;
use geom_core::test_support::RawEnds as _;
use geom_core::{Bounds, Decide, Interval, Point2, Point3, Real, Tol};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use topo::construction::Construct;
use topo::{Body, Pcurve};

fn tol() -> Tol {
    Tol::witness()
}

/// The quadrilateral `(−1, −1), (1, −1), (h, 1), (−1, 1)`: every side a
/// line, its area `2·(2 + (h + 1))/2`.
fn quad<T: geom_core::Decide>(h: T) -> Vec<ProfileLoop<T>> {
    let corner = |x: T, y: f64| (Point2::new(x, T::from_f64(y)), T::zero());
    vec![bulge_loop(vec![
        corner(T::from_f64(-1.0), -1.0),
        corner(T::one(), -1.0),
        corner(h, 1.0),
        corner(T::from_f64(-1.0), 1.0),
    ])]
}

/// Sections at heights `0`, `1` and `2`.
fn places<T: Real>() -> [SketchPlane<T>; 3] {
    [0.0, 1.0, 2.0].map(|z| SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), T::from_f64(z))))
}

/// The `Interval` loft of `middle` between two [`quad`]s at `h = 1.2`,
/// taken through `topo::take`, and its certified volume as `[lo, hi]`.
fn taken_volume(middle: Interval) -> (f64, f64) {
    let ends = Interval::from_f64(1.2);
    let lofted = sweep::loft_body::<Interval>(
        &[quad(ends), quad(middle), quad(ends)],
        &places(),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the door builds the loft");
    let finished = topo::take::<Interval>(&std::sync::Arc::new(lofted.body), tol())
        .expect("the loft finishes at its taker");
    let m = topo::mass_properties(
        &*finished,
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("the finished loft measures")
    .enclosure;
    (
        m.enclosure().volume.expect("a certified volume").lo(),
        m.enclosure().volume.expect("a certified volume").hi(),
    )
}

/// **A point-interval loft finishes at its taker**, and the volume check
/// 7 certifies holds the prism's: three equal sections are the straight
/// prism of area `4.2` and height `2`. A wall certified over the wrong
/// part of its chart misses `8.4`.
#[test]
fn a_point_interval_loft_finishes_at_its_taker_and_holds_its_volume() {
    let (lo, hi) = taken_volume(Interval::from_f64(1.2));
    assert!(
        lo <= 8.4 && 8.4 <= hi && hi - lo < 1e-6,
        "the certified volume [{lo}, {hi}] holds the prism's 8.4"
    );
}

/// **A loft over a box finishes at its taker**: the middle section's
/// moving corner over [`box_about`]`(1.2)`, so the middle rims' spans are
/// the box's width and their images' maps read the box there. The volume
/// holds the point loft's, which is a member of the family, and stays as
/// narrow as the point loft's bound: the box moves the volume by
/// about its own width.
#[test]
fn a_loft_over_a_box_finishes_at_its_taker() {
    let (lo, hi) = box_about(1.2);
    let (vlo, vhi) = taken_volume(Interval::from_bounds(lo, hi));
    assert!(
        vlo <= 8.4 && 8.4 <= vhi && vhi - vlo < 1e-6,
        "the boxed loft's volume [{vlo}, {vhi}] holds its member's 8.4"
    );
}

/// The point loft's body at `T`, in construction state.
fn point_loft<T: Decide + Bounds + topo::AtRestPolicy>() -> Body<T> {
    let h = T::from_f64(1.2);
    sweep::test_support::loft_body_on_nets_construction::<T>(
        &[quad(h), quad(h), quad(h)],
        &places(),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the loft builds")
    .body
}

/// `x` as `[lo, hi]`.
fn bounds<T: Bounds>(x: T) -> (f64, f64) {
    (x.lo(), x.hi())
}

/// The chart points the wall row of `he` runs between, in its edge's
/// forward order, as its loop's lift reads them
/// ([`topo::pcurves::Lift::joint_point`], [`topo::pcurves::Lift::exit_point`]).
fn row_ends<T: Decide + Bounds>(body: &Body<T>, he: topo::HalfEdgeKey) -> [Point2<T>; 2] {
    let r#loop = body.get_half_edge(he).unwrap().parent_loop;
    let lift = topo::pcurves::Lift::read(body, r#loop).expect("the wall's loop stores its rows");
    let i = lift
        .rows()
        .iter()
        .position(|row| row.half_edge == he)
        .expect("the half-edge is a row of its loop's lift");
    let (entry, exit) = (lift.joint_point(i), lift.exit_point(i));
    if lift.rows()[i].plus {
        [entry, exit]
    } else {
        [exit, entry]
    }
}

/// **A split rim's cut is never read as a chart end, and its kept corner
/// always is**, at `f64` and at `Interval`. The bottom cap's rim on the
/// wall over the profile's slanted side, split at a third of its span:
/// each child's wall row runs from the rim's chart corner, which the
/// loop's lift reads as the meet of the row's held line and the seam's,
/// exactly, to the cut, a value strictly inside the chart that is the
/// row's own map there. Minted again the rows hold the same lines, so the
/// corners read the same. As split and minted again the body finishes and
/// its volume holds the prism's 8.4: check 7 reads the chart lines the
/// rows hold, never an image's end.
///
/// Red under `Lift::joint_point` reading a corner through the entering
/// image's map (the kept corner is then an enclosure at `Interval`).
#[test]
fn a_split_rims_cut_is_never_read_as_a_chart_end() {
    fn at<T: Decide + Bounds + geom_core::CertifiedBounds + topo::CertifiedPolicy>(scalar: &str) {
        let mut body = point_loft::<T>();
        let he = body
            .pcurves()
            .find_map(|(he, c)| match c.pcurve() {
                Pcurve::IsoLine { line, .. } if line.axis == geom_brep::ChartAxis::V => Some(he),
                _ => None,
            })
            .expect("a wall rim: a row of its chart");
        let [start, end] = row_ends(&body, he);
        let corners = (bounds(start.x), bounds(end.x));
        assert!(
            [((0.0, 0.0), (1.0, 1.0)), ((1.0, 1.0), (0.0, 0.0))].contains(&corners),
            "{scalar}: the rim runs from one chart corner to the other: {corners:?}"
        );
        let edge = body.get_half_edge(he).unwrap().edge;
        let wall = body.face_of_half_edge(he).unwrap();
        let (t0, t1) = body.pcurve(he).unwrap().params();
        let made = body
            .split_edge(edge, t0 + (t1 - t0) / T::from_f64(3.0), tol())
            .expect("the rim splits");
        let read = |body: &Body<T>, when: &str| {
            for piece in [edge, made.new_edge] {
                let e = body.get_edge(piece).unwrap();
                let he = [e.he_plus, e.he_minus]
                    .into_iter()
                    .find(|h| body.face_of_half_edge(*h) == Some(wall))
                    .expect("the piece bounds the wall");
                let [a, b] = row_ends(body, he);
                let (kept, cut, corner) = if piece == edge {
                    (a, b, corners.0)
                } else {
                    (b, a, corners.1)
                };
                let (lo, hi) = bounds(cut.x);
                assert!(
                    lo > 0.0 && hi < 1.0,
                    "{scalar}, {when}: {piece:?}'s cut reads inside the chart, not at its \
                     edge: [{lo}, {hi}]"
                );
                assert_eq!(
                    bounds(kept.x),
                    corner,
                    "{scalar}, {when}: {piece:?} keeps its chart corner, exactly"
                );
            }
        };
        read(&body, "as split");
        let split = body.clone();
        assert_eq!(
            topo::mint_pcurves(&mut body, tol()),
            Ok(()),
            "{scalar}: the mint pass"
        );
        read(&body, "minted again");
        for (when, body) in [("as split", split), ("minted again", body)] {
            let finished = topo::finish(topo::Built::of(body), tol())
                .unwrap_or_else(|e| panic!("{scalar}, {when}: the split body finishes: {e:?}"));
            let m = topo::mass_properties(
                &finished,
                tol(),
                topo::test_support::pinned_resolution(tol()),
            )
            .expect("the split body measures")
            .enclosure;
            let (lo, hi) = m.enclosure().volume.expect("a certified volume").pair();
            assert!(
                lo <= 8.4 && 8.4 <= hi && hi - lo < 1e-6,
                "{scalar}, {when}: the split body's volume [{lo}, {hi}] holds the prism's 8.4"
            );
        }
    }
    at::<f64>("f64");
    at::<Interval>("Interval");
}
