//! Review 12141, claims 2 to 4: what the corner's readers answer of two copies
//! of one bound, and what they leave on the record.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    BoolSector, BoundCarriers, BoundCurve, BoundsOverlap, bounds_overlap, runs_into, within_curve,
};
use crate::boolean::Operand;
use crate::boolean::overlap::ladder_question_rows::sector;
use crate::entity::FaceKey;
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, Interval, Point3, Real, Tol, Vec3};

fn v(x: f64, y: f64, z: f64) -> Vec3<Interval> {
    Vec3::new(x, y, z).map(Interval::from_f64)
}

fn spline(lift: f64) -> geom::Curve3<Interval> {
    let control = [[0.0, 0.0], [0.4, 0.0], [0.8, 0.3], [1.0, 0.7]];
    let control = control.map(|[x, y]| Point3::new(x, y, lift * x));
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
    let net = geom::NurbsCurve3::new(knots, control.to_vec(), vec![1.0; 4]).unwrap();
    geom::Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed)
}

fn bound(lift: f64) -> BoundCurve<Interval, super::PartnerFace> {
    BoundCurve {
        carrier: spline(lift),
        params: (Interval::from_f64(0.0), Interval::from_f64(1.0)),
        from: SpanEnd::Start,
        recorded: Vec::new(),
        rims: Vec::new(),
    }
}

/// A corner of `z = 0` with one spline bound out along `x`, its start or its
/// end, and a straight one across it.
fn corner(lift: f64, above: bool) -> BoolSector<Interval> {
    let own = Some(bound(lift));
    let (start, end) = if above { (own, None) } else { (None, own) };
    let carried = Some(std::sync::Arc::new(BoundCarriers {
        clear: [false; 2],
        start,
        end,
        face: None,
        at: Point3::new(0.0, 0.0, 0.0).map(Interval::from_f64),
        arm: None,
        who: (Operand::B, FaceKey::default()),
    }));
    let (along, up, down) = (v(1.0, 0.0, 0.0), v(0.0, 1.0, 0.0), v(0.0, -1.0, 0.0));
    let (s, e) = if above { (along, up) } else { (down, along) };
    BoolSector {
        carried,
        ..sector(s, e, v(0.0, 0.0, 1.0))
    }
}

/// `work`'s answer and how many readings it left undecided on the record.
fn left<R>(work: impl FnOnce() -> R) -> (R, usize) {
    let log = geom_core::k_stats::Bracket::open();
    let got = work();
    (got, log.finish().escalations.len())
}

/// **A question that goes unanswered leaves nothing on the record where the
/// directions answer.** Two copies whose far ends part by three zeros: a leaf
/// that reads them is told of a terminal sliver, though both corner readers
/// answer, as they do with no question asked. Red at 488da9b9ec.
#[test]
fn an_undecided_one_edge_leaves_nothing_beside_an_answer() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (face, own) = (corner(0.0, true), bound(3.0 * band.zero()));
    let edge = (face.start, face.start_reach, Some(&own));
    let (held, open) = left(|| within_curve(&face, edge, band));
    let (runs, open_runs) = left(|| runs_into(&face, edge, band));
    assert!(held.unwrap() && !runs.unwrap());
    assert_eq!([open, open_runs], [0, 0], "readings left undecided");
}

/// **One region bounded by two copies of an edge is one region, and an edge
/// runs into no face along its own copy**, where a copy's direction leans into
/// the band's gap. Red where `bounds_overlap`'s pairing, or `runs_into`, reads
/// the directions without the question.
#[test]
fn two_copies_pair_and_do_not_run_in_though_a_direction_leans_in_band() {
    let band = Band::linear(Tol::witness()).unwrap();
    let face = corner(0.0, true);
    let mut leaning = corner(0.0, true);
    leaning.start = v(1.0, 3.0 * band.zero(), 0.0);
    for (a, b) in [(&face, &leaning), (&leaning, &face)] {
        assert_eq!(bounds_overlap(a, b, band).unwrap(), BoundsOverlap::Overlap);
    }
    let own = bound(0.0);
    let edge = (leaning.start, leaning.start_reach, Some(&own));
    assert!(!runs_into(&face, edge, band).unwrap());
}
