//! The walk's reading of two splines, over a box too ([`super::walk`]):
//! two copies of one spline share a run, read on their nets with no
//! piece walked, and a boxed rail against the edge it ends on is read at
//! a cost its pieces set and not its foot searches.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::sync::Arc;

use geom::curves::one_foot::{HeldEnd, Settled};
use geom::{Curve3, NurbsCurve3, StoresFoot};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::{ParamSymbol, SymCounts, with_session_retry};
use geom_core::{Band, Interval, Point3, Real, Sym, SymBudget, SymRetry, SymRules};

use super::{Hit, MeetFault, MeetRefusal, Meetings, Sense, Span, SpanEnd, meet};

type Boxed = Sym<Interval>;
type Met<T> = Result<Meetings<T>, MeetRefusal<T>>;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The clamped spline of degree `d` over uniform knots.
fn spline<T: StoresFoot>(d: usize, control: Vec<Point3<T>>, weights: &[f64]) -> Curve3<T> {
    let inner = control.len() - d;
    let mut knots = vec![0.0; d + 1];
    #[allow(clippy::cast_precision_loss)]
    knots.extend((1..inner).map(|i| i as f64 / inner as f64));
    knots.extend(vec![1.0; d + 1]);
    let knots = Knots::from(KnotVector::clamped(knots, d).unwrap()).fixture_at(T::from_f64);
    let weights = weights.iter().map(|&w| T::from_f64(w)).collect();
    Curve3::Nurbs(Arc::new(NurbsCurve3::new(knots, control, weights).unwrap()))
}

fn at<T: StoresFoot>([x, y, z]: [f64; 3]) -> Point3<T> {
    Point3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z))
}

/// A loft's rail from `(p, 0, 0)` to `(1, 0, 1)`.
fn rail<T: StoresFoot>(p: T) -> Curve3<T> {
    let foot = Point3::new(p, T::zero(), T::zero());
    spline(1, vec![foot, at([1.0, 0.0, 1.0])], &[1.0; 2])
}

/// `f` at the parameter `p = 0.5 ± 0.01` m, in a session at the drive's
/// shipped dials (`editor_core::drive::SymbolicDials`), with its counts.
fn over_the_box<R>(f: impl FnOnce(Boxed) -> R) -> (R, SymCounts) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (0.49, 0.51);
    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        f(Sym::param_over(
            ParamSymbol::new(1),
            Interval::from_bounds(lo, hi),
            lo,
            hi,
        ))
    })
}

fn whole<T: StoresFoot>(c: &Curve3<T>) -> Span<'_, T> {
    Span::new(c, (T::zero(), T::one()))
}

/// The run two copies share: read as one curve, a witness inside both.
fn is_a_run<T: StoresFoot>(met: &Met<T>, label: &str) {
    let Ok(met) = met else {
        panic!("{label}: the copies' run is read: {met:?}")
    };
    assert_eq!(met.shared, Some(Sense::Same), "{label}: one curve");
    assert!(
        met.points
            .iter()
            .any(|m| matches!((m.on_a, m.on_b), (Hit::On { .. }, Hit::On { .. }))),
        "{label}: a witness lies inside both spans: {:?}",
        met.points
    );
}

/// **Two copies of one rail share a run**, at `f64` and with the rail's
/// foot boxed `± 0.01` m. The box decides it by the net's differences,
/// each identically zero in the parameter; no reading of the values
/// could, whose enclosures are `0.02` m wide. Red where the walk reads
/// no one-spline run (`one_spline` answering `false`): each spends its
/// piece budget and refuses.
#[test]
fn two_copies_of_one_rail_share_a_run_at_f64_and_over_a_box() {
    let (a, b) = (rail(0.5), rail(0.5));
    is_a_run(&meet(&whole(&a), &whole(&b), band()), "f64");
    let (met, _) = over_the_box(|p| {
        let (a, b) = (rail(p), rail(p));
        meet(&whole(&a), &whole(&b), band())
    });
    is_a_run(&met, "boxed");
}

/// **The run is read on the net, by the band.** An S-curve, symmetric
/// about its middle, against its copy with its two bulges changed alike,
/// so the two agree at the middle whatever the change: where the witness
/// is read, only the net tells them apart. Changed within the zero it is
/// one curve; in the band's gap the reading escalates on its own row; past
/// the band the two cross at the middle and meet at their ends, the
/// walk's. The same net on other weights is another curve, and no run.
/// Red where an in-band difference is taken for a run, where a moved net
/// is claimed as one curve, and where the weights go unread.
#[test]
fn a_changed_net_is_a_run_an_escalation_or_the_walks() {
    let s_curve = |bulge: f64, w: f64| {
        spline::<f64>(
            3,
            vec![
                at([0.0; 3]),
                at([0.25, bulge, 0.0]),
                at([0.75, -bulge, 0.0]),
                at([1.0, 0.0, 0.0]),
            ],
            &[1.0, w, w, 1.0],
        )
    };
    let own = s_curve(0.4, 1.0);
    let against = |other: &Curve3<f64>| meet(&whole(&own), &whole(other), band());
    is_a_run(&against(&s_curve(0.4 + 5e-10, 1.0)), "within the zero");
    let Err(MeetRefusal {
        fault: MeetFault::Escalated(diag),
        ..
    }) = against(&s_curve(0.4 + 5e-9, 1.0))
    else {
        panic!("a difference in the band's gap escalates")
    };
    assert_eq!(diag.predicate, Some("curve_pair_walk_one_spline"));
    let moved = against(&s_curve(0.5, 1.0)).unwrap();
    assert_eq!(moved.shared, None, "a moved net: no one curve");
    assert_eq!(moved.points.len(), 3, "a moved net: {:?}", moved.points);
    // The weights leave each end's tangent, so the walk settles or
    // escalates the parting there as the band has it; no run either way.
    let weighed = against(&s_curve(0.4, 2.0)).map_or_else(|r| r.shared, |met| met.shared);
    assert_eq!(weighed, None, "other weights: no one curve");
}

/// **Two spans of one spline that share no run are the walk's**: a cubic
/// that crosses itself, read over a span each side of its loop's middle.
/// The spans meet at the crossing and nowhere else. Red where one net is
/// enough to answer with a run (`one_spline_run` without its witness
/// inside both spans), which loses the crossing.
#[test]
fn two_spans_of_a_self_crossing_spline_meet_at_the_crossing() {
    let c = spline::<f64>(
        3,
        vec![
            at([0.0, 0.0, 0.0]),
            at([3.0, 2.0, 0.0]),
            at([-2.0, 2.0, 0.0]),
            at([1.0, 0.0, 0.0]),
        ],
        &[1.0; 4],
    );
    let copy = c.clone();
    let (a, b) = (Span::new(&c, (0.0, 0.45)), Span::new(&copy, (0.55, 1.0)));
    let met = meet(&a, &b, band()).unwrap();
    assert_eq!(met.shared, None, "the spans share no run");
    let [m] = met.points.as_slice() else {
        panic!("one crossing: {:?}", met.points)
    };
    // The loop is symmetric about `x = ½`.
    assert!((m.point.x - 0.5).abs() < 1e-8, "at the crossing: {m:?}");
}

/// **A foot at a held end is that end over a box.** The boxed rail's own
/// foot `(p, 0, 0)`, settled over the rail from a seed beside the end: the
/// residual there is identically zero in `p`, read at the end the caller
/// holds. Red where the search reads it at the end's place
/// (`Reads::end` unset), an unknown of its own: no foot is proved.
#[test]
fn a_foot_at_a_boxed_rails_end_is_that_end() {
    let (settled, _) = over_the_box(|p| {
        let q = Point3::new(p, Boxed::from_f64(0.0), Boxed::from_f64(0.0));
        let hold = Some((Boxed::from_f64(0.0), Boxed::from_f64(1.0)));
        rail(p).settle_foot(
            q,
            Boxed::from_f64(4e-10),
            hold,
            band(),
            geom_core::tolerance::SESSION_BOX_EXTENT,
        )
    });
    assert!(
        matches!(settled, Settled::End(HeldEnd::Lo)),
        "the rail's start: {settled:?}"
    );
}

/// **A boxed rail against the edge it ends on**: the bottom edge from the
/// origin to `(p, 0, 0)` meets the rail at the end each names.
///
/// The cost is the session's decisions, each climbing the symbolic tier
/// and keeping what it builds. The walk takes 1783 (2026-12-22, a count no
/// row pins); one that reads a held end at its place takes 2073, one that
/// searches a witness's own span for it 2282, and one that searches the
/// rail for a point the edge's closed form puts off it 2433. Each of
/// those searches is one more bracket widened to no proof over the box.
/// Red past 1900: under each of the three.
#[test]
fn a_boxed_rail_meets_the_edge_it_ends_on_at_a_cost_its_pieces_set() {
    let coarse = Band::new(1e-6, 1e-5).unwrap();
    let (met, counts) = over_the_box(|p| {
        let edge = Curve3::line(Point3::origin(), geom_core::UnitVec3::exact_x());
        let rail = rail(p);
        meet(
            &whole(&rail),
            &Span::new(&edge, (Boxed::from_f64(0.0), p)),
            coarse,
        )
    });
    let met = met.unwrap_or_else(|r| panic!("the pair settles: {r:?}"));
    assert!(
        matches!(
            met.points.as_slice(),
            [m] if matches!((m.on_a, m.on_b), (Hit::End(SpanEnd::Start), Hit::End(SpanEnd::Stop)))
        ),
        "one meeting, at the shared vertex: {:?}",
        met.points
    );
    assert!(
        counts.decisions() < 1900,
        "the searches the pair owes: {} decisions",
        counts.decisions()
    );
}
