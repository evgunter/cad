//! **Two bounds of a corner that are one edge** ([`super::where_one_edge`]):
//! what the corner's readers answer of two copies, over a box and at a point of
//! it, and what the question leaves on the record where it has no answer.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    BoolSector, BoundCarriers, BoundCurve, BoundSupport, BoundsOverlap, ReadBy, bounds_overlap,
    runs_into, within_curve, within_curve_signs,
};
use crate::boolean::Operand;
use crate::boolean::overlap::ladder_question_rows::sector;
use crate::entity::FaceKey;
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, Interval, Point3, Real, Sign, Tol, Vec3};

fn v(x: f64, y: f64, z: f64) -> Vec3<Interval> {
    Vec3::new(x, y, z).map(Interval::from_f64)
}

type Boxed = (f64, f64);

/// The cubic of `control`, a box in each place.
fn cubic(control: [Point3<Interval>; 4]) -> geom::Curve3<Interval> {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
    let knots = geom_core::spline::Knots::from(knots).fixture_at(Interval::from_f64);
    let weights = vec![Interval::from_f64(1.0); 4];
    let net = geom::NurbsCurve3::new(knots, control.to_vec(), weights).unwrap();
    geom::Curve3::Nurbs(std::sync::Arc::new(net))
}

/// The corner's edge, out of the origin along `x`, its control point `nth`
/// lifted off `z = 0` by a length in `lift`: the last is its far end.
fn lifted(nth: usize, lift: Boxed) -> geom::Curve3<Interval> {
    let f = Interval::from_f64;
    let mut control = [[0.0, 0.0], [0.4, 0.0], [0.8, 0.3], [1.0, 0.7]]
        .map(|[x, y]| Point3::new(f(x), f(y), f(0.0)));
    control[nth].z = Interval::from_bounds(lift.0, lift.1);
    cubic(control)
}

/// [`lifted`] at its far end.
fn spline(lift: Boxed) -> geom::Curve3<Interval> {
    lifted(3, lift)
}

fn over(
    carrier: geom::Curve3<Interval>,
    params: Boxed,
) -> BoundCurve<Interval, super::PartnerFace> {
    BoundCurve {
        carrier,
        params: (Interval::from_f64(params.0), Interval::from_f64(params.1)),
        from: SpanEnd::Start,
        recorded: Vec::new(),
        rims: Vec::new(),
    }
}

fn bound(lift: f64) -> BoundCurve<Interval, super::PartnerFace> {
    over(spline((lift, lift)), (0.0, 1.0))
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

/// A direction in `z = 0` and a centimetre along it: near enough the vertex that
/// what the splines bend is small beside a lean of a half.
fn near(x: f64, y: f64) -> (Vec3<Interval>, BoundSupport<Interval>) {
    let base = Point3::new(0.0, 0.0, 0.0).map(Interval::from_f64);
    let far = base + v(x, y, 0.0) * Interval::from_f64(1e-2);
    (v(x, y, 0.0), BoundSupport::Chord { base, far })
}

/// `work`'s answer and how many readings it left undecided on the record.
fn left<R>(work: impl FnOnce() -> R) -> (R, usize) {
    let log = geom_core::k_stats::Bracket::open();
    let got = work();
    (got, log.finish().escalations.len())
}

/// **A question that goes unanswered leaves nothing on the record where the
/// directions answer.** Two copies whose far ends part by three zeros: a leaf
/// that reads them would be told of a terminal sliver, though both corner
/// readers answer, as they do with no question asked. Red where the question's
/// own readings stay.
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

/// A copy lifted at its control point `nth` by a box, in zeros, its direction
/// leaning by `lean`: the side it answers, whether as one edge, and how many
/// questions it leaves on the record.
fn told(nth: usize, lift: Boxed, lean: f64) -> (Sign, bool, usize) {
    told_of(lifted, nth, lift, lean)
}

/// [`told`] of the copy that `copy` makes.
fn told_of(
    copy: impl Fn(usize, Boxed) -> geom::Curve3<Interval>,
    nth: usize,
    lift: Boxed,
    lean: f64,
) -> (Sign, bool, usize) {
    let band = Band::linear(Tol::witness()).unwrap();
    let z = band.zero();
    let own = over(copy(nth, (lift.0 * z, lift.1 * z)), (0.0, 1.0));
    let (dir, reach) = near(1.0, lean);
    let edge = (dir, reach, Some(&own));
    let (read, open) = left(|| within_curve_signs(&corner(0.0, true), edge, band));
    let [(side, by), _] = read.unwrap().unwrap();
    (side, by == ReadBy::OneEdge, open)
}

/// The control points of a copy that [`told`] lifts: between its ends, and its
/// far end.
const BETWEEN: usize = 2;
const FAR: usize = 3;

/// **Over a box some of whose members show one edge, the question goes on the
/// record where the box is answered otherwise, and nowhere else.** The copy is
/// lifted by a box, at its far end or between its ends. With its direction
/// turned well into the face a member that shows one edge has no side, and the
/// box has one: told, the box is split. Untold are a box with no such member,
/// clear of the zero or in the gap throughout, and one whose directions tie,
/// which answers as they do. Red where the question leaves nothing, or leaves it
/// whatever the members show.
#[test]
fn a_box_is_told_of_members_that_show_one_edge_where_it_answers_otherwise() {
    let both = [BETWEEN, FAR].as_slice();
    for (what, nths, lift, lean, want) in [
        (
            "some members one edge",
            both,
            (0.0, 20.0),
            0.5,
            (Sign::Positive, false, 1),
        ),
        (
            "and answered alike",
            both,
            (0.0, 20.0),
            0.0,
            (Sign::Zero, false, 0),
        ),
        (
            "none, in the gap",
            both,
            (3.0, 4.0),
            0.5,
            (Sign::Positive, false, 0),
        ),
        (
            "none, past the zero",
            both,
            (3.0, 20.0),
            0.5,
            (Sign::Positive, false, 0),
        ),
        // `BETWEEN` is the next row's, which the walk takes seconds over.
        (
            "none, apart",
            &[FAR],
            (20.0, 30.0),
            0.5,
            (Sign::Positive, false, 0),
        ),
        ("all", both, (0.0, 0.5), 0.5, (Sign::Zero, true, 0)),
    ] {
        for &nth in nths {
            assert_eq!(told(nth, lift, lean), want, "{what}, {nth}");
        }
    }
}

/// [`lifted`] on a net of its own, one degree up.
fn raised(nth: usize, lift: Boxed) -> geom::Curve3<Interval> {
    let geom::Curve3::Nurbs(net) = lifted(nth, lift) else {
        unreachable!("a cubic is a net")
    };
    geom::Curve3::Nurbs(std::sync::Arc::new(net.elevate_degree(1).unwrap()))
}

/// [`a_box_is_told_of_members_that_show_one_edge_where_it_answers_otherwise`],
/// of a copy on a net of its own: no member's nets are one, and some run in
/// step. Red where the question asks after one net alone.
#[test]
fn a_box_is_told_of_members_that_run_in_step_on_two_nets() {
    for (what, lift, want) in [
        ("some in step", (0.0, 20.0), (Sign::Positive, false, 1)),
        (
            "none, past the zero",
            (3.0, 20.0),
            (Sign::Positive, false, 0),
        ),
        ("all", (0.0, 0.5), (Sign::Zero, true, 0)),
    ] {
        assert_eq!(told_of(raised, FAR, lift, 0.5), want, "{what}");
    }
}

/// [`a_box_is_told_of_members_that_show_one_edge_where_it_answers_otherwise`],
/// of two copies that end together and part past the band between.
#[test]
fn a_box_whose_copies_part_between_their_ends_is_told_nothing() {
    let got = told(BETWEEN, (20.0, 30.0), 0.5);
    assert_eq!(got, (Sign::Positive, false, 0));
}

/// **Two copies of a loop that leave its vertex opposite ways are no one edge
/// there**, though they are one curve and end together: one leaves along the
/// corner's start and the other along its end. Red where which way the run goes
/// is not asked.
#[test]
fn a_loop_run_the_other_way_has_its_own_side() {
    let band = Band::linear(Tol::witness()).unwrap();
    let f = Interval::from_f64;
    let round = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [0.0, 0.0]];
    let round = || cubic(round.map(|[x, y]| Point3::new(f(x), f(y), f(0.0))));
    let mut face = corner(0.0, true);
    face.carried = Some(std::sync::Arc::new(BoundCarriers {
        clear: [false; 2],
        start: Some(over(round(), (0.0, 1.0))),
        end: None,
        face: None,
        at: Point3::new(0.0, 0.0, 0.0).map(f),
        arm: None,
        who: (Operand::B, FaceKey::default()),
    }));
    let read = |own: BoundCurve<_, _>, (dir, reach)| {
        let edge = (dir, reach, Some(&own));
        within_curve_signs(&face, edge, band).unwrap().unwrap()[0]
    };
    let same = read(over(round(), (0.0, 1.0)), near(1.0, 0.0));
    assert_eq!(same, (Sign::Zero, ReadBy::OneEdge));
    let back = read(over(round().reversed(), (-1.0, 0.0)), near(0.0, 1.0));
    assert_eq!(back.0, Sign::Positive, "{back:?}");
}
