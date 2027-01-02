//! **The walk past a shared end over a box** ([`super::beside::past_ends`]):
//! it ends at its floor, whatever the box leaves unread, and shows a pair
//! apart where the box lets it.

#![allow(clippy::unwrap_used)]

test_utils::gated_to![
    "crates/geom-brep/src/curve_pair/beside.rs",
    "crates/geom-brep/src/curve_pair/pose.rs",
    "crates/geom-brep/src/shares.rs",
];

use geom::{Circle, Curve3, Frame};
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{Interval, ParamSymbol, Point3, Real, Size, Sym, SymBudget, SymRules, Vec3};

use super::beside::{BesideRead, past_ends};
use super::meet_rows::band;
use super::pose::parted_by_sides;
use super::{Span, SpanEnd};

type Boxed = Sym<Interval>;

/// Whether the walk shows a line and the arc it runs into apart past their
/// shared end, each against the other, and how many questions the two walks
/// asked. A fillet of radius `0.2` between the line `y = 1` and the wall
/// `x = 1`, one of the two moved by `s` in `[lo, hi]`. The arc's start is the
/// lesser of its two ends' angles, as a cut writes it, so over the box it is
/// as wide as the box.
fn walked((lo, hi): (f64, f64), radius_moves: bool) -> ([bool; 2], usize) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let k = Boxed::from_f64;
        let s = Sym::param_over(ParamSymbol::new(1), Interval::from_bounds(lo, hi), lo, hi);
        let (wall, r) = if radius_moves {
            (k(1.0), k(0.2) + s)
        } else {
            (k(1.0) + s, k(0.2))
        };
        let zero = Boxed::zero();
        let at = |x, y| Point3::new(x, y, zero);
        let (centre, from) = (at(wall + r, k(1.0) + r), at(k(2.0), k(1.0)));
        let (joint, stop) = (at(wall + r, k(1.0)), at(wall, k(1.0) + r));
        let down = Vec3::new(zero, zero, k(-1.0));
        let seam = Vec3::new(zero, k(-1.0), zero);
        let angle = |p: Point3<Boxed>| {
            let d = p - centre;
            d.dot(down.cross(seam)).atan2(d.dot(seam))
        };
        let (start, end) = (angle(joint), angle(stop));
        let arc = Curve3::Circle(Circle::new(
            Frame::new(centre, down, seam),
            Size::fixture(r),
        ));
        let length = (joint - from).norm();
        let line = Curve3::line(from, geom_core::UnitVec3::along((joint - from) / length));
        let arc = Span::new(&arc, (end.min(start), end.max(start)))
            .joined(SpanEnd::Start, joint, band())
            .joined(SpanEnd::Stop, stop, band());
        let line = Span::new(&line, (zero, length))
            .joined(SpanEnd::Start, from, band())
            .joined(SpanEnd::Stop, joint, band());
        let plane = Some(Vec3::new(zero, zero, k(1.0)));
        let bracket = Bracket::open();
        let shown = [
            past_ends(&arc, &line, [true, false], plane, band()),
            past_ends(&line, &arc, [false, true], plane, band()),
        ];
        let log = bracket.finish();
        let of_the_walk = |p| {
            [BesideRead::Clear, BesideRead::Kept]
                .iter()
                .any(|q| q.erased() == p)
        };
        let asked = log.verdicts.iter().filter(|v| of_the_walk(v.predicate));
        let open = log
            .escalations
            .iter()
            .filter(|e| of_the_walk(e.predicate()));
        (shown, asked.count() + open.count())
    })
    .0
}

/// **The walk ends at its floor over any box**, by what it asks and not by
/// the clock: a walk that cuts its shares at the scalar
/// cuts one piece over and over here, to its budget of pieces. A walk with
/// its shares as numbers and no floor asks about twice what this one does.
#[test]
fn the_walk_past_a_shared_end_stops_at_its_floor_over_a_box() {
    for (span, radius_moves) in [
        ((-1.25e-4, -6.25e-5), false),
        ((-1e-3, 1e-3), true),
        ((-3e-4, 3e-4), true),
        ((-1e-3, 1e-3), false),
    ] {
        let (_, asked) = walked(span, radius_moves);
        assert!(asked < 3_000, "{span:?}, {radius_moves}: {asked} questions");
    }
}

/// **A pair is shown apart over a box that leaves it so**, both ways.
#[test]
fn the_walk_past_a_shared_end_shows_a_pair_apart_over_a_box() {
    for span in [(-1e-3, -5e-4), (-1e-4, 1e-4)] {
        let (shown, _) = walked(span, false);
        assert_eq!(shown, [true; 2], "{span:?}");
    }
}

/// **Two parts of one spline stand apart past the cut between them, known to a box of any
/// width**: a cut is one point of one curve ([`Span::ending_at_cut`]), so neither part
/// runs past the other there by the width of the box. `topo` reads an edge against itself
/// so.
///
/// Red where the cut is read from the numbers: from a hundred zeros up the box is then
/// wider than what a part runs on by within the escalation.
#[test]
fn two_parts_of_a_boxed_spline_stand_apart_past_their_cut() {
    let k = Interval::from_f64;
    let spans = 6;
    let knots: Vec<f64> = [0.0; 3]
        .into_iter()
        .chain((0..=spans).map(f64::from))
        .chain([f64::from(spans); 3])
        .collect();
    let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
    for wide in [0.0, 100.0 * band().zero(), 1e-5, 1e-3] {
        let boxed = |x: f64| Interval::from_bounds(x - wide, x + wide);
        // Three quarters of a turn, the radius in and out by a fiftieth.
        let net = (0..spans + 3)
            .map(|i| {
                let a = 4.5 * f64::from(i) / f64::from(spans + 2);
                let r = 1.0 + 0.02 * (5.0 * a).sin();
                Point3::new(boxed(r * a.cos()), boxed(r * a.sin()), k(0.0))
            })
            .collect();
        let knots = geom_core::spline::Knots::from(knots.clone()).fixture_at(k);
        let weights = vec![k(1.0); 9];
        let curve = geom::NurbsCurve3::new(knots, net, weights).unwrap();
        let curve = Curve3::Nurbs(std::sync::Arc::new(curve));
        let whole = Span::new(&curve, (k(0.0), k(f64::from(spans))));
        let parts = super::parts_that_run_on(&whole, band()).unwrap();
        assert!(parts.len() > 2, "premise: cut more than once, ±{wide:e}");
        for pair in parts.windows(2) {
            let before = Span::new(&curve, pair[0]).ending_at_cut(SpanEnd::Stop);
            let after = Span::new(&curve, pair[1]).ending_at_cut(SpanEnd::Start);
            let cut = [(SpanEnd::Stop, SpanEnd::Start)];
            let up = Some(Vec3::new(k(0.0), k(0.0), k(1.0)));
            assert!(
                super::apart_past_ends(&before, &after, &cut, up, band()),
                "±{wide:e}, at the cut {:?}",
                pair[0].1
            );
        }
    }
}

/// **Two lines are parted by their ends' sides only where both end at the vertex that
/// they share.** The second is stored 0.9 of a zero off it and turns back over the first,
/// so the two cross some nine million zeros down the first, and its far end is definitely
/// on one side all the same.
///
/// Red where a shared end is taken to be the carrier's own whatever is said of it.
#[test]
fn a_line_that_ends_off_its_vertex_is_not_parted_by_its_far_ends_side() {
    let zero = band().zero();
    let at = |x, y| Point3::new(x, y, 0.0);
    let line = |p: Point3<f64>, q: Point3<f64>| {
        let along = q - p;
        let dir = geom_core::UnitVec3::along(along / along.norm());
        (Curve3::line(p, dir), (0.0, along.norm()))
    };
    let (one, run) = line(at(-1.0, 0.0), at(0.0, 0.0));
    let shared = [(SpanEnd::Stop, SpanEnd::Start)];
    let parted = |a: Span<'_, f64>, b: Span<'_, f64>| {
        parted_by_sides([&a, &b], &shared, Vec3::unit_z(), band())
    };
    let vertex = at(0.0, 0.0);
    let (off, back) = line(at(0.0, 0.9 * zero), at(-1.0, -100.0 * zero));
    let first = Span::new(&one, run);
    let second = Span::new(&off, back);
    assert!(!parted(
        first.joined(SpanEnd::Stop, vertex, band()),
        second.joined(SpanEnd::Start, vertex, band()),
    ));
    // One that is stored from the vertex is.
    let (from, back) = line(vertex, at(-1.0, -100.0 * zero));
    assert!(parted(
        first.ending_at_cut(SpanEnd::Stop),
        Span::new(&from, back).ending_at_cut(SpanEnd::Start),
    ));
}
