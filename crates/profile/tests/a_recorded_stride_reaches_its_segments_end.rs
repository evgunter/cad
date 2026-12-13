//! **Every line a verb records reaches its own segment's end**: for each
//! constructed line that records a stride, `start + length·director` is
//! the segment's end to rounding at `f64`, and the same holds of every
//! validated line. A verb that states a side by direction and length
//! records what it was given, so this row goes red wherever the stored
//! segment starts somewhere other than the pen the stated length was
//! measured from: a fillet resolved at a position-binding verb leaves
//! the head on its far tangent point, behind the anchor the next stated
//! leg is measured from.
//!
//! Red under: a stated leg that keeps its stride after a fillet resolved
//! by `.angle(θ).at(p)` (the anchor bound second); `Core::set_leaving`
//! storing a stated stride whatever the pen.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{
    ConstructedLoop, ConstructedProfile, ConstructedSegment, Open, SegmentKind, SketchPlane, Start,
};

fn tol() -> Tol {
    Tol::witness()
}

/// How far each recorded stride's end lands from its segment's end.
fn recorded_misses(lp: &ConstructedLoop<f64>) -> Vec<(usize, f64)> {
    let v = lp.vertices();
    let n = v.len();
    lp.segments()
        .iter()
        .enumerate()
        .filter_map(|(k, s)| match s {
            ConstructedSegment::Line { stride: Some(st) } => {
                Some((k, (st.end_from(v[k]) - v[(k + 1) % n]).norm()))
            }
            _ => None,
        })
        .collect()
}

fn assert_reaches(lp: &ConstructedLoop<f64>, what: &str) {
    for (k, miss) in recorded_misses(lp) {
        assert!(
            miss < 1e-12,
            "{what}: segment {k}'s recorded stride misses its end by {miss:e}"
        );
    }
    let vp = ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()])
        .validate(tol())
        .expect("the profile validates");
    for (k, s) in vp.loops()[0].segments().iter().enumerate() {
        if let SegmentKind::Line { stride } = s.kind {
            let miss = (stride.end_from(s.start) - s.end).norm();
            assert!(
                miss < 1e-12,
                "{what}: validated side {k}'s stride misses its end by {miss:e}"
            );
        }
    }
}

/// The anchor bound after the direction: `.angle(north).at(p)` resolves
/// the fillet, then a stated leg `.line(len)` departs the anchor.
#[test]
fn a_stated_leg_after_a_fillet_resolved_at_its_anchor_reaches_its_end() {
    let t = tol();
    let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
    let lp = Open
        .at(Point2::new(0.0, -1.0))
        .angle(east, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .angle(north, t)
        .unwrap()
        .at(Point2::new(1.0, 0.0), t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .line_to(Point2::new(0.0, 1.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap()
        .loop_;
    assert_reaches(&lp, "angle-then-at");
}

/// The same corner with the anchor bound first (`.at(p).angle(north)`),
/// the order `pen_off_head` covers.
#[test]
fn a_stated_leg_after_a_fillet_resolved_at_its_direction_reaches_its_end() {
    let t = tol();
    let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
    let lp = Open
        .at(Point2::new(0.0, -1.0))
        .angle(east, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .at(Point2::new(1.0, 0.0), t)
        .unwrap()
        .angle(north, t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .line_to(Point2::new(0.0, 1.0), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap()
        .loop_;
    assert_reaches(&lp, "at-then-angle");
}

/// A hop trimmed by the fillet before it, and a seam fillet that retrims
/// the first side.
#[test]
fn a_trimmed_hop_and_a_retrimmed_first_side_reach_their_ends() {
    let t = tol();
    let lp = Open
        .at(Point2::new(0.5, 0.0))
        .angle(0.0, t)
        .unwrap()
        .line(1.0, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .at(Point2::new(2.0, 0.5), t)
        .unwrap()
        .line_to(Point2::new(2.0, 2.0), t)
        .unwrap()
        .line_to(Point2::new(0.0, 2.0), t)
        .unwrap()
        .line_to(Point2::new(0.0, 1.0), t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .to(Start, t)
        .unwrap()
        .loop_;
    assert_reaches(&lp, "trimmed hop + seam");
}
