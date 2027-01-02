//! The walk's reading of two splines, over a box too ([`super::walk`]):
//! two copies of one spline share a run, read on their nets with no
//! piece walked, and a boxed rail against the edge it ends on is read at
//! a cost its pieces set and not its foot searches.

#![allow(clippy::unwrap_used, clippy::panic)]

use crate::curve_pair::walk::PairWalkRead;
use std::sync::Arc;

use geom::curves::one_foot::{HeldEnd, Settled};
use geom::{Curve3, NurbsCurve3, StoresFoot};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::{ParamSymbol, SymCounts, with_session_retry};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Real, Sym, SymBudget, SymRetry, SymRules, Vec3};

use super::{
    Hit, MeetFault, MeetRefusal, Meeting, MeetingKind, Meetings, PartsUnread, Sense, Span, SpanEnd,
    meet,
};

type Boxed = Sym<Interval>;
type Met<T> = Result<Meetings<T>, MeetRefusal<T>>;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The clamped spline of degree `d` over uniform knots.
pub(super) fn spline<T: StoresFoot>(
    d: usize,
    control: Vec<Point3<T>>,
    weights: &[f64],
) -> Curve3<T> {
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
        met.points.iter().any(|m| m.inside_both()),
        "{label}: a witness lies inside both spans: {:?}",
        met.points
    );
}

/// **Two pieces of one straight row meet at their joint and nowhere else.**
/// The row is a hexagon's side as a ruled loft's wall holds it: a cubic whose
/// weights are uneven and whose control points lie on one line to a rounding.
/// Its curvature is that rounding, which stops the walk at the two pieces
/// whole, and they have one tangent, so no polish moves off their middles. Red
/// where such a stop is read as it stands: `Window`, a floor of none against a
/// gap of half a metre. So do two rows that go on in one line, each its own,
/// and set apart along that line they do not meet.
#[test]
fn two_pieces_of_a_straight_uneven_row_meet_at_their_joint() {
    let w = 0.910_683_602_522_959_2;
    let row = |points: [[f64; 2]; 4]| {
        let points = points.map(|[x, y]| at::<f64>([x, y, 1.0])).to_vec();
        spline(3, points, &[1.0, w, w, 1.0])
    };
    let first = row([
        [-0.258_819_045_102_521_24, 0.965_925_826_289_068_2],
        [-0.517_638_090_205_041_9, 0.5_f64.sqrt()],
        [-0.707_106_781_186_547_7, 0.517_638_090_205_040_8],
        [-0.965_925_826_289_068_5, 0.258_819_045_102_519_74],
    ]);
    let second = row([
        [0.917_629_534_974_614_9, -0.245_878_092_847_394_42],
        [0.827_631_906_758_399_4, 0.089_997_628_216_215_6],
        [0.761_749_070_343_435_3, 0.335_875_721_063_610_24],
        [0.671_751_442_127_219_8, 0.671_751_442_127_220_4],
    ]);
    let joined = |a: &Span<'_, f64>, b: &Span<'_, f64>, label: &str| {
        let met = meet(a, b, band()).unwrap_or_else(|e| panic!("{label}: {e:?}"));
        let [m] = met.points[..] else {
            panic!("{label}: one meeting, {met:?}")
        };
        assert_eq!(
            (m.on_a, m.on_b),
            (Hit::End(SpanEnd::Stop), Hit::End(SpanEnd::Start)),
            "{label}: at the joint"
        );
    };
    for (row, cuts) in [
        (&first, [0.137_910_056_963_940_5, 0.5, 0.8]),
        (
            &second,
            [0.073_070_954_055_888_62, 0.5, 0.926_929_045_944_111_4],
        ),
    ] {
        for cut in cuts {
            let pieces = (Span::new(row, (0.0, cut)), Span::new(row, (cut, 1.0)));
            joined(&pieces.0, &pieces.1, &format!("cut at {cut}"));
        }
        let ends = (Span::new(row, (0.0, 0.3)), Span::new(row, (0.4, 1.0)));
        let met = meet(&ends.0, &ends.1, band());
        assert!(
            met.as_ref().is_ok_and(|met| met.points.is_empty()),
            "apart along the line: {met:?}"
        );
    }
    let on = |from: f64| {
        let t = 3f64.sqrt() / 2.0;
        row([0.0, 0.4, 0.6, 1.0].map(|s| [t * (from + s), 0.5 * (from + s)]))
    };
    let (one, next) = (on(-0.7), on(0.3));
    joined(&whole(&one), &whole(&next), "two rows in one line");
}

/// **Two copies of one rail share a run**, at `f64` and with the rail's
/// foot boxed `± 0.01` m. The box decides it by the net's differences,
/// each identically zero in the parameter; no reading of the values
/// could, whose enclosures are `0.02` m wide. Red where the walk reads
/// no one-spline run (`one_spline_run` answering `None`): each spends its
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
    assert_eq!(diag.predicate, PairWalkRead::OneSpline.erased());
    let moved = against(&s_curve(0.5, 1.0)).unwrap();
    assert_eq!(moved.shared, None, "a moved net: no one curve");
    assert_eq!(moved.points.len(), 3, "a moved net: {:?}", moved.points);
    // The weights leave each end's tangent, so the walk settles or
    // escalates the parting there as the band has it; no run either way.
    let weighed = against(&s_curve(0.4, 2.0)).map_or_else(|r| r.shared, |met| met.shared);
    assert_eq!(weighed, None, "other weights: no one curve");
}

/// A cubic that crosses itself at `(0.5, 0.375)`, at the parameters
/// `½ ∓ √0.1875`, about `0.067` and `0.933`, lifted `dy` along `y`.
fn loop_of<T: StoresFoot>(dy: f64) -> Curve3<T> {
    let control = [[0.0, dy], [3.0, 2.0 + dy], [-2.0, 2.0 + dy], [1.0, dy]];
    let control = control.into_iter().map(|[x, y]| at([x, y, 0.0])).collect();
    spline(3, control, &[1.0; 4])
}

/// The one meeting of `points`, at the loop's crossing.
fn is_the_crossing(points: &[super::Meeting<f64>], label: &str) {
    let [m] = points else {
        panic!("{label}: one crossing: {points:?}")
    };
    let off = (m.point - Point3::new(0.5, 0.375, 0.0)).norm();
    assert!(off < 1e-8, "{label}: at the crossing: {m:?}");
}

/// **A crossing beside the run is read beside it.** Two spans of one
/// self-crossing cubic that share parameters share a run, and cross where
/// the cubic crosses itself: with both of the crossing's parameters outside
/// the run, and with one of them inside it. Either order. Red where the
/// run answers for the pair and the parts beside it go unread.
#[test]
fn a_crossing_beside_a_shared_run_is_read_beside_it() {
    let (c, copy) = (loop_of(0.0), loop_of(0.0));
    for (s, t) in [((0.0, 0.6), (0.4, 1.0)), ((0.0, 1.0), (0.5, 1.0))] {
        for (s, t) in [(s, t), (t, s)] {
            let label = format!("{s:?} against {t:?}");
            let met = meet(&Span::new(&c, s), &Span::new(&copy, t), band());
            is_a_run(&met, &label);
            is_the_crossing(&met.unwrap().beside, &label);
        }
    }
}

/// **At `Interval` a run's part is read as at `f64`.** A straight rail and
/// the self-crossing cubic, each against its copy, over `(0, 0.6)` and
/// `(0.4, 1)`, the cut at `0.4` exact and enclosed `10⁻¹⁶` and `10⁻¹⁰` to
/// each side. The rail's two share a run and nothing else. So do the cubic's,
/// and its crossing is beside it; at the widest cut the pair may refuse,
/// with nothing beside the run that is not that crossing. Red where two
/// pieces of a part are joined by comparing the parameter they share, which
/// an enclosure never decides equal: each piece beside the cut then reads as
/// a return to it.
#[test]
fn a_part_beside_a_run_is_read_over_an_enclosed_cut() {
    let f = Interval::from_f64;
    let both = |c: &Curve3<Interval>, d: &Curve3<Interval>, w: f64| {
        let cut = Interval::from_bounds(0.4 - w, 0.4 + w);
        let (a, b) = (Span::new(c, (f(0.0), f(0.6))), Span::new(d, (cut, f(1.0))));
        [meet(&a, &b, band()), meet(&b, &a, band())]
    };
    for w in [0.0, 1e-16, 1e-10] {
        for met in both(&rail(f(0.5)), &rail(f(0.5)), w) {
            is_a_run(&met, &format!("the rail, {w:e}"));
            let beside = met.unwrap().beside;
            assert!(beside.is_empty(), "the rail, {w:e}: {beside:?}");
        }
        for met in both(&loop_of(0.0), &loop_of(0.0), w) {
            let label = format!("the cubic, {w:e}");
            let (shared, beside, settled) = match met {
                Ok(met) => (met.shared, met.beside, true),
                Err(why) => (why.shared, why.beside, false),
            };
            assert_eq!(shared, Some(Sense::Same), "{label}: one curve");
            assert!(settled || w == 1e-10, "{label}: settles");
            assert!(!settled || beside.len() == 1, "{label}: {beside:?}");
            for m in &beside {
                let off = m.point - at([0.5, 0.375, 0.0]);
                assert!(off.norm().hi() < 1e-8, "{label}: the crossing: {m:?}");
            }
        }
    }
}

/// **Where a part comes back to its cut is recorded once, and none of how**
/// ([`super::walk`]'s runs). The self-crossing cubic cut at its crossing's
/// first parameter comes back at the second: at `f64` and over a box of no
/// width the record says that the run returns, inside it. Red where the
/// foot's gap, its admission or the carrier's reading is on the record
/// beside it.
#[test]
fn a_parts_return_to_its_cut_is_recorded_once() {
    use geom_core::Sign;
    fn return_records<T: StoresFoot>(
        c: &Curve3<T>,
        cut: (T, T),
    ) -> Vec<(bool, Vec<(geom_core::Predicate, Sign)>)> {
        let read = super::walk::return_records(c, cut).into_iter();
        read.map(|(met, log)| (met.is_ok(), log)).collect()
    }
    let l = 0.5 + 0.1875_f64.sqrt();
    let want = [
        (PairWalkRead::Return.erased(), Sign::Zero),
        (PairWalkRead::ReturnEnd.erased(), Sign::Zero),
    ];
    let e = 1.0 - l;
    for (what, records) in [
        ("f64", return_records(&loop_of(0.0), (e, 0.99))),
        (
            "a box",
            return_records(
                &loop_of(0.0),
                (Interval::from_f64(e), Interval::from_f64(0.99)),
            ),
        ),
    ] {
        assert_eq!(records, vec![(true, want.to_vec())], "{what}");
    }
}

/// **Where a part comes back to a cut that is boxed holds where it comes back to
/// each member's**: the self-crossing cubic again, cut within `10⁻³ ε` of
/// its crossing's first parameter. The foot of the cut's point is one number over the
/// box. Red where its search's reach is dropped.
#[test]
fn a_parts_return_over_a_box_holds_each_members() {
    fn back<T: StoresFoot>(cut: T) -> T {
        let c = loop_of(0.0);
        let stop = T::from_f64(0.99);
        let [(Ok(m), _)] = &super::walk::return_records(&c, (cut, stop))[..] else {
            panic!("it comes back once")
        };
        super::every_members_place(&Span::new(&c, (cut, stop)), m.on_a)
    }
    let e = 0.5 - 0.1875_f64.sqrt();
    // Inside the band: past it the walk has no piece to clear, and spends its budget.
    let wide = 1e-3 * geom_core::Tol::witness().eps();
    let held = back(Interval::from_bounds(e - wide, e + wide));
    for by in [-1.0, -0.5, 0.5, 1.0] {
        let own = back(e + by * wide);
        assert!(
            held.lo() <= own && own <= held.hi(),
            "{by}: {own:e}, {held:?}"
        );
    }
}

/// **A crossing at the point the run ends at is read beside it.** The cubic
/// crosses itself at `e` and `l`. One span starts at `l` and the other at
/// `e`, so they share the curve from `l` on, and what is left of the second,
/// from `e` to `l`, is a loop that starts at the point it is cut at: the
/// crossing, `(e, l)`, is no meeting of the run. So where both spans stop
/// there. Either order, with the longer span ending at the curve's end and
/// short of it, where the other parameter of the point is nearer that end.
/// Red where a part whose kept end lies at the cut's point is taken for no
/// part, and where a meeting read at the cut's end is dropped with no other
/// parameter of the part asked for.
#[test]
fn a_crossing_where_the_run_ends_is_read_beside_it() {
    let (c, copy) = (loop_of(0.0), loop_of(0.0));
    let r = 0.1875_f64.sqrt();
    let (e, l) = (0.5 - r, 0.5 + r);
    for (s, t, end) in [
        ((e, 1.0), (l, 1.0), SpanEnd::Start),
        ((e, 0.955), (l, 1.0), SpanEnd::Start),
        ((0.0, l), (0.0, e), SpanEnd::Stop),
        ((0.045, l), (0.0, e), SpanEnd::Stop),
    ] {
        for (s, t) in [(s, t), (t, s)] {
            let label = format!("{s:?} against {t:?}");
            let met = meet(&Span::new(&c, s), &Span::new(&copy, t), band());
            is_a_run(&met, &label);
            let beside = met.unwrap().beside;
            is_the_crossing(&beside, &label);
            let m = beside[0];
            assert!(
                matches!((m.on_a, m.on_b), (Hit::End(x), Hit::End(y)) if (x, y) == (end, end)),
                "{label}: each span's own end: {m:?}"
            );
        }
    }
}

/// **A crossing inside a part, at the point it is cut at, is never dropped**:
/// the whole cubic against its span from `l`, and against its span to `e`,
/// each cut within `10⁻⁹` of the crossing. Cut at it, the answer carries the
/// crossing, a refusal's too; cut beside it, in the band's gap, the answer
/// carries it or refuses. Red where the walk's one meeting at the cut's point answers
/// for the part's other parameter there: cut `10⁻⁹` off, it settles with
/// nothing beside the run.
#[test]
fn a_crossing_inside_a_part_at_its_cuts_point_is_not_dropped() {
    let (c, copy) = (loop_of(0.0), loop_of(0.0));
    let r = 0.1875_f64.sqrt();
    for off in [0.0, 1e-9, -1e-9] {
        for t in [(0.5 + r + off, 1.0), (0.0, 0.5 - r + off)] {
            for flip in [false, true] {
                let (a, b) = (whole(&c), Span::new(&copy, t));
                let met = if flip {
                    meet(&b, &a, band())
                } else {
                    meet(&a, &b, band())
                };
                let label = format!("against {t:?}, flipped {flip}");
                match met {
                    Ok(met) => is_the_crossing(&met.beside, &label),
                    Err(r) => {
                        assert!(
                            r.shared.is_some() && matches!(r.fault, MeetFault::Escalated(_)),
                            "{label}: {r:?}"
                        );
                        if off == 0.0 {
                            is_the_crossing(&r.beside, &label);
                        }
                    }
                }
            }
        }
    }
}

/// **A boundary pass along an edge reads the crossing beside the run
/// too** ([`crate::curve_face::boundary`]): a span lying along a boundary
/// edge that is a copy of its carrier, which the edge also crosses, meets
/// the boundary at the crossing. Red where a shared run ends the edge's
/// reading, which answers `Along` and loses the crossing.
#[test]
fn a_boundary_pass_along_an_edge_reads_the_crossing_beside_it() {
    use crate::curve_face::{Boundary, boundary};
    let (c, copy) = (loop_of(0.0), loop_of(0.0));
    let (span, edge) = (Span::new(&c, (0.0, 0.6)), Span::new(&copy, (0.4, 1.0)));
    let met = boundary(&span, &[(copy.eval(0.4), edge)], &[], band());
    // The edge's first vertex lies on the span too, at `0.4`, and is
    // walked first; read past it, the crossing is the pass's.
    let reading = crate::curve_face::read(&span, &[(copy.eval(0.4), edge)], &[], band()).unwrap();
    assert!(matches!(met, Ok(Boundary::Meets { .. })), "{met:?}");
    assert!(
        reading
            .meetings
            .iter()
            .any(|m| (m.point - Point3::new(0.5, 0.375, 0.0)).norm() < 1e-8),
        "the crossing: {:?}",
        reading.meetings
    );
}

/// **Spans that share no parameters are the walk's, whatever their nets
/// say.** Two spans of the self-crossing cubic a loop apart meet at its
/// crossing alone, and two spans of a straight rail not at all; each reads
/// the same against a copy lifted into the band's gap, whose nets no
/// reading decides. Red where the net is asked of spans that share no
/// parameters: the lifted copies escalate, and the unlifted cubic loses
/// its crossing.
#[test]
fn spans_that_share_no_parameters_are_the_walks() {
    let rail = |dy: f64| spline::<f64>(1, vec![at([0.0, dy, 0.0]), at([1.0, dy, 1.0])], &[1.0; 2]);
    for dy in [0.0, 5e-9] {
        let read = |a: &Curve3<f64>, s, b: &Curve3<f64>, t| {
            let met = meet(&Span::new(a, s), &Span::new(b, t), band())
                .unwrap_or_else(|r| panic!("lifted {dy:e}, {s:?} against {t:?}: {r:?}"));
            assert_eq!(met.shared, None, "lifted {dy:e}: no run");
            met.points
        };
        let crossing = read(&loop_of(0.0), (0.0, 0.45), &loop_of(dy), (0.55, 1.0));
        is_the_crossing(&crossing, "a loop apart");
        let apart = read(&rail(0.0), (0.0, 0.3), &rail(dy), (0.7, 1.0));
        assert!(apart.is_empty(), "lifted {dy:e}: apart: {apart:?}");
    }
}

/// **The run is read on the control points that live over it.** Two
/// quadratics over four spans, one net but for its last control point: over
/// spans that end before that point's support begins they are one curve,
/// and over the whole they are not. Red where the whole net is read.
#[test]
fn a_run_reads_the_control_points_that_live_over_it() {
    let bent = |last: f64| {
        let xs = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];
        let ys = [0.0, 0.3, 0.1, 0.3, 0.1, last];
        let control = xs.iter().zip(ys).map(|(&x, y)| at([x, y, 0.0])).collect();
        spline::<f64>(2, control, &[1.0; 6])
    };
    let (a, b) = (bent(0.0), bent(0.5));
    let over = |s| meet(&Span::new(&a, s), &Span::new(&b, s), band());
    is_a_run(&over((0.0, 0.75)), "before the moved point's support");
    let whole = over((0.0, 1.0)).map_or_else(|r| r.shared, |met| met.shared);
    assert_eq!(whole, None, "over the moved point: no one curve");
}

/// **Two copies of one closed spline share the whole of it**, with their
/// start a vertex and with none: a closed clamped quadratic, whose span
/// without ends has no end to be cut at and nothing beside its run. Red
/// where a span with no ends is asked nothing, which spends the budget.
#[test]
fn two_copies_of_a_closed_spline_share_the_whole_of_it() {
    let ring = [[0.0, 0.0], [1.0, -0.5], [1.5, 1.0], [0.0, 1.5], [0.0, 0.0]];
    let ring = || {
        let control = ring.iter().map(|&[x, y]| at([x, y, 0.0])).collect();
        spline::<f64>(2, control, &[1.0; 5])
    };
    let (a, b) = (ring(), ring());
    is_a_run(&meet(&whole(&a), &whole(&b), band()), "with ends");
    let endless = meet(&whole(&a).endless(), &whole(&b).endless(), band());
    is_a_run(&endless, "with none");
}

/// **Two spans that abut on a slow stretch of a polyline meet at the
/// cut.** A polyline's one segment runs at `2.02` m per parameter and the
/// next at `0.47`; both spans lie on the slow one, end to end. Red where a
/// piece's reach is metered by the whole carrier's bound: on the slow
/// segment it is over four times too long, the pieces about the cut do not
/// clear, and the walk spends its budget.
#[test]
fn two_spans_abutting_on_a_slow_segment_meet_at_the_cut() {
    let corners = [
        [0.403_876_087_032_391_64, -0.865_929_799_838_865_1, 0.0],
        [0.909_265_705_745_048_7, 0.011_749_955_449_548_6, 0.0],
        [1.013_359_000_541_614_7, -0.197_676_267_777_11, 0.0],
    ];
    let bent = spline::<f64>(1, corners.map(at).to_vec(), &[1.0; 3]);
    let cut = 0.620_300_646_196_685_7;
    let (a, b) = (
        Span::new(&bent, (0.584_043_968_676_666_6, cut)),
        Span::new(&bent, (cut, 0.791_787_539_396_437_4)),
    );
    let met = meet(&a, &b, band()).unwrap_or_else(|r| panic!("the pair settles: {r:?}"));
    assert!(
        matches!(
            met.points.as_slice(),
            [m] if matches!((m.on_a, m.on_b), (Hit::End(SpanEnd::Stop), Hit::End(SpanEnd::Start)))
        ),
        "the cut alone: {:?}",
        met.points
    );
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
        matches!(settled, Ok(Settled::End(HeldEnd::Lo))),
        "the rail's start: {settled:?}"
    );
}

/// **A boxed rail against the edge it ends on**: the bottom edge from the
/// origin to `(p, 0, 0)` meets the rail at the end each names.
///
/// The cost is the session's decisions, each climbing the symbolic tier
/// and keeping what it builds: 1783, what the walk's pieces and the searches
/// the pair owes ask, held under 1900. A walk that reads a held end at its
/// place asks 2073, one that searches a witness's own span for it 2282, and
/// one that searches the rail for a point the edge's closed form puts off it
/// 2433, each search one more bracket widened to no proof over the box. Red
/// under each of the three.
///
/// The rail's far end has its foot on the edge past the edge's own end, and
/// halfway to it is the edge's point at `0.5`, the shared vertex at one
/// member and off the rail at the rest. Red too where a witness is taken
/// from that foot as it lies: the box refuses.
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
    let asked = counts.decisions();
    assert!(asked < 1900, "the pair asks {asked} decisions");
}

/// The cubic `(t² - r², t³ - r²t)` over `t` in `(-1, 1)`: it crosses itself
/// at the origin, at `t = -r` and `t = r`, and the loop between them is as
/// long as `r` makes it.
fn node_of<T: StoresFoot>(r: T) -> Curve3<T> {
    let f = T::from_f64;
    let third = f(1.0) / f(3.0);
    let row = |square: T, cube: f64, linear: T| {
        Point3::new(square - r * r, f(cube) - r * r * linear, T::zero())
    };
    let control = vec![
        row(f(1.0), -1.0, f(-1.0)),
        row(-third, 1.0, -third),
        row(-third, -1.0, third),
        row(f(1.0), 1.0, f(1.0)),
    ];
    spline(3, control, &[1.0; 4])
}

/// The node's cubic from its first parameter there, `-r`, and its copy from
/// the second, `r`: the first is the run and the loop before it. Either
/// order.
fn a_loop_before_a_run<T: StoresFoot>(r: T) -> [Met<T>; 2] {
    let (c, copy) = (node_of(r), node_of(r));
    let half = T::from_f64(0.5);
    let (a, b) = (
        Span::new(&c, (half - half * r, T::one())),
        Span::new(&copy, (half + half * r, T::one())),
    );
    [meet(&a, &b, band()), meet(&b, &a, band())]
}

/// [`a_loop_before_a_run`] with `r` boxed over `(lo, hi)`.
fn a_boxed_loop_before_a_run((lo, hi): (f64, f64)) -> [Met<Boxed>; 2] {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let boxed = || {
        let r = Interval::from_bounds(lo, hi);
        a_loop_before_a_run(Sym::param_over(ParamSymbol::new(1), r, lo, hi))
    };
    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), boxed).0
}

/// **A loop beside a run that a box grows from nothing refuses.** The part
/// before the run starts where it is cut at every member, and is a loop at
/// the far one, whose crossing `f64` reads, and all one point at the near
/// one. Over the two the part has no one answer, and the refusal names the
/// reading that is open and keeps the run. A box whose every member's loop
/// lies in the zero of the point reads the run alone. Red where a part whose
/// extent straddles the band is taken for no part, which answers the run
/// with nothing beside it.
#[test]
fn a_loop_beside_a_run_that_a_box_grows_from_nothing_refuses() {
    for met in a_loop_before_a_run(0.4) {
        is_a_run(&met, "the far member");
        let beside = met.unwrap().beside;
        let [m] = &*beside else {
            panic!("the far member: one crossing: {beside:?}")
        };
        assert!((m.point - at([0.0; 3])).norm() < 1e-9, "at the node: {m:?}");
    }
    for met in a_boxed_loop_before_a_run((1e-10, 0.4)) {
        let Err(MeetRefusal {
            fault: MeetFault::Escalated(diag),
            shared,
            beside,
            ..
        }) = met
        else {
            panic!("a loop at some members only refuses: {met:?}")
        };
        assert_eq!(diag.predicate, PairWalkRead::Part.erased());
        assert_eq!(shared, Some(Sense::Same), "the run is read");
        assert!(beside.is_empty(), "no member is answered for: {beside:?}");
    }
    let near = |met: Met<_>| is_alone(&met, "loops within the zero");
    a_loop_before_a_run(1e-10).into_iter().for_each(near);
    for met in a_boxed_loop_before_a_run((1e-10, 2e-10)) {
        is_alone(&met, "boxed loops within the zero");
    }
}

/// The run, and nothing beside it.
fn is_alone<T: StoresFoot>(met: &Met<T>, label: &str) {
    is_a_run(met, label);
    let Ok(met) = met else {
        unreachable!("a run is read")
    };
    assert!(met.beside.is_empty(), "{label}: {:?}", met.beside);
}

/// **A part that never leaves its cut is no part**, however long the span's
/// greatest speed would make it: two copies of a curve that starts slowly,
/// the second begun within the zero of the first's start. Red where that
/// part is measured at the greatest speed and walked, which reads its kept
/// end as a crossing beside the run.
#[test]
fn a_short_slow_part_beside_a_run_is_no_crossing() {
    for slow in [0.1, 0.03, 0.01] {
        let mk = || {
            let control = [
                [0.0; 3],
                [0.3 * slow, 0.2 * slow, 0.0],
                [0.7, -0.4, 0.3],
                [1.0, 0.0, 0.0],
            ];
            spline::<f64>(3, control.map(at).to_vec(), &[1.0; 4])
        };
        let (c, copy) = (mk(), mk());
        for off in [0.3e-9, 0.6e-9, 0.9e-9] {
            // The start's speed is three times its first control chord.
            let late = off / (3.0 * 0.13_f64.sqrt() * slow);
            let (a, b) = (whole(&c), Span::new(&copy, (late, 1.0)));
            for met in [meet(&a, &b, band()), meet(&b, &a, band())] {
                is_alone(&met, &format!("speed {slow}, {off:e} m late"));
            }
        }
    }
}

/// **A loop stays at its cut while all of it lies short of the band's far
/// edge**, leaves where some of it is decided past, and is refused between:
/// where its middle lies short of the edge and a piece of it may not, at
/// `f64` and over a box whose members lie on both sides. The node's loop,
/// `0.25` of the curve's scale from the node at its middle. Red where a
/// piece that may lie past the edge is read as one that does not.
#[test]
fn a_loop_near_the_bands_edge_is_no_part_a_part_or_refused() {
    fn scaled<T: StoresFoot>(far: T) -> Result<bool, MeetFault> {
        let to_scale = far * T::from_f64(4.0);
        let c = node_of(T::from_f64(0.5));
        let net = c.whole_net().unwrap();
        let control = net.control().iter();
        let control = control.map(|p| at([0.0; 3]) + (*p - at([0.0; 3])) * to_scale);
        let c = spline(3, control.collect(), &[1.0; 4]);
        let (e, l) = (T::from_f64(0.25), T::from_f64(0.75));
        super::walk::leaves(&Span::new(&c, (e, l)), l, band())
    }
    let refused = |read: Result<bool, MeetFault>, label: &str| match read {
        Err(MeetFault::Escalated(diag)) => {
            assert_eq!(diag.predicate, PairWalkRead::Part.erased(), "{label}");
        }
        other => panic!("{label}: refused on the part's reading: {other:?}"),
    };
    assert!(matches!(scaled(5e-9), Ok(false)), "short of the edge");
    assert!(matches!(scaled(2e-8), Ok(true)), "past the edge");
    refused(scaled(9.8e-9), "a piece may lie past the edge");
    refused(
        scaled(Interval::from_bounds(9.47e-9, 9.53e-9)),
        "a piece may, over a box",
    );
}

/// The polyline through `corners`, each in units of `10⁻⁹` m.
fn wire(corners: &[[f64; 2]]) -> Curve3<f64> {
    let control = corners.iter().map(|&[x, y]| at([x * 1e-9, y * 1e-9, 0.0]));
    spline(1, control.collect(), &vec![1.0; corners.len()])
}

/// **A loop short of the band's far edge is the run's end**: a triangle that
/// reaches five times the zero from the run's start reads as nothing beside
/// it, in either order, where a loop well past the edge at the run's stop
/// reads its crossing. No point of the triangle reads apart from the end that
/// it closes at, so it is that one meeting (C5). Red where every part is
/// walked, which reads the triangle's start as a crossing too.
#[test]
fn a_loop_short_of_the_bands_edge_is_the_runs_end() {
    let loops = [
        [0.0, 0.0],
        [-5.0, 2.0],
        [-5.0, -2.0],
        [0.0, 0.0],
        [100.0, 0.0],
        [140.0, 12.0],
        [140.0, -12.0],
        [100.0, 0.0],
    ];
    let (c, copy) = (wire(&loops), wire(&loops));
    let (a, b) = (whole(&c), Span::new(&copy, (3.0 / 7.0, 4.0 / 7.0)));
    for met in [meet(&a, &b, band()), meet(&b, &a, band())] {
        is_a_run(&met, "a triangle short of the edge");
        let beside = met.unwrap().beside;
        let [m] = &*beside else {
            panic!("the far loop's crossing alone: {beside:?}")
        };
        let off = (m.point - at([1e-7, 0.0, 0.0])).norm();
        assert!(off < 1e-9, "at the run's stop: {m:?}");
    }
}

/// **A part whose middle lies at its cut is a part where a piece of it is
/// clear.** A bow tie about the cut, its middle parameter at the cut's own
/// point, before a run: it crosses the run's end twice, at its middle and at
/// its start. Red where a near middle with a piece clear is taken for no
/// part, which answers the run with nothing beside it.
#[test]
fn a_part_whose_middle_lies_at_its_cut_is_a_part() {
    let bow = [
        [0.0, 0.0],
        [-40.0, 40.0],
        [40.0, -40.0],
        [0.0, 0.0],
        [200.0, 20.0],
    ];
    let (c, copy) = (wire(&bow), wire(&bow));
    let part = Span::new(&c, (0.0, 0.75));
    assert!(matches!(super::walk::leaves(&part, 0.75, band()), Ok(true)));
    let (a, b) = (whole(&c), Span::new(&copy, (0.75, 1.0)));
    for met in [meet(&a, &b, band()), meet(&b, &a, band())] {
        let beside = match met {
            Ok(met) => met.beside,
            Err(refusal) => refusal.beside,
        };
        assert!(!beside.is_empty(), "the bow tie's crossings go unsaid");
    }
}

/// A [`wire`] with a loop at either end of its middle leg: one reaching
/// the band's edge at the leg's start, one well past it at its stop.
const LOOPS_EITHER_SIDE: [[f64; 2]; 8] = [
    [0.0, 0.0],
    [-9.8, 2.94],
    [-9.8, -2.94],
    [0.0, 0.0],
    [100.0, 0.0],
    [140.0, 12.0],
    [140.0, -12.0],
    [100.0, 0.0],
];

/// **A part refused keeps the other part's crossing.** One loop reaches the
/// band's edge at the run's start, and one well past it closes at the run's
/// stop. Red where the first part's refusal ends the reading.
#[test]
fn a_refused_part_keeps_the_other_parts_crossing() {
    let (c, copy) = (wire(&LOOPS_EITHER_SIDE), wire(&LOOPS_EITHER_SIDE));
    let (a, b) = (whole(&c), Span::new(&copy, (3.0 / 7.0, 4.0 / 7.0)));
    for met in [meet(&a, &b, band()), meet(&b, &a, band())] {
        let Err(MeetRefusal {
            fault: MeetFault::Escalated(diag),
            shared,
            beside,
            ..
        }) = met
        else {
            panic!("a loop at the band's edge refuses: {met:?}")
        };
        assert_eq!(diag.predicate, PairWalkRead::Part.erased());
        assert_eq!(shared, Some(Sense::Same), "the run is read");
        assert_eq!(beside.len(), 1, "the far loop's crossing: {beside:?}");
    }
}

/// **A small loop is no kernel fault under any admitted `K`**, the ratio of
/// the band's escalation to its zero ([`geom_core::tolerance::K_FLOOR`]).
/// Below three a piece's floor can lie in the zero while its ceiling lies past
/// the edge: a reading left open, and no contradiction. Red where the floor is
/// held to be in the gap.
#[test]
fn a_loop_near_a_narrow_bands_edge_is_no_contradiction() {
    let mut faults = Vec::new();
    for k in [2.1, 2.5, 3.0, 10.0] {
        let narrow = Band::new(1e-9, k * 1e-9).unwrap();
        for step in 1..=60 {
            let far = 1.3 * k * f64::from(step) / 60.0;
            let corners = [
                [0.0, 0.0],
                [-far, 0.4 * far],
                [-far, -0.4 * far],
                [0.0, 0.0],
                [40.0, 0.0],
            ];
            let (c, copy) = (wire(&corners), wire(&corners));
            let met = meet(&whole(&c), &Span::new(&copy, (0.75, 1.0)), narrow);
            if let Err(MeetRefusal {
                fault: MeetFault::Contradiction { .. },
                ..
            }) = met
            {
                faults.push((k, far));
            }
        }
    }
    let n = faults.len();
    assert!(faults.is_empty(), "{n} loops abort: {faults:?}");
}

/// A cubic of six control points on uneven knots, so that neither its net
/// nor its knots read alike from both ends.
fn uneven() -> Curve3<f64> {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.45, 1.0, 1.0, 1.0, 1.0];
    let control = [
        [0.0, 0.0, 0.0],
        [0.2, 0.5, 0.1],
        [0.6, 0.4, 0.0],
        [0.9, -0.3, 0.2],
        [1.4, 0.1, 0.3],
        [2.0, 0.0, 0.0],
    ];
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            Knots::from(KnotVector::clamped(knots, 3).unwrap()),
            control.into_iter().map(at).collect(),
            vec![1.0; 6],
        )
        .unwrap(),
    ))
}

/// Holds `got`, read against a copy run back, to `want`, read against the
/// copy: meeting for meeting, each parameter on the copy negated and each
/// end of it the other one. Answers how many ends and how many parameters
/// it compared.
fn is_the_copys_turned(
    got: &[super::Meeting<f64>],
    want: &[super::Meeting<f64>],
    label: &str,
) -> (usize, usize) {
    let turned = |hit: Hit<f64>| match hit {
        Hit::On { t, margin, members } => Hit::On {
            t: -t,
            margin,
            members,
        },
        Hit::End(SpanEnd::Start) => Hit::End(SpanEnd::Stop),
        Hit::End(SpanEnd::Stop) => Hit::End(SpanEnd::Start),
    };
    let (mut ends, mut places) = (0, 0);
    assert_eq!(got.len(), want.len(), "{label}: {got:?} for {want:?}");
    for (m, w) in got.iter().zip(want) {
        assert!(
            (m.point - w.point).norm() < 1e-9,
            "{label}: {m:?} for {w:?}"
        );
        for (hit, want) in [(m.on_a, w.on_a), (m.on_b, turned(w.on_b))] {
            match (hit, want) {
                (Hit::End(x), Hit::End(y)) => {
                    assert_eq!(x, y, "{label}: {m:?} for {w:?}");
                    ends += 1;
                }
                (Hit::On { t: x, .. }, Hit::On { t: y, .. }) => {
                    assert!((x - y).abs() < 1e-8, "{label}: {m:?} for {w:?}");
                    places += 1;
                }
                _ => panic!("{label}: {m:?} for {w:?}"),
            }
        }
    }
    (ends, places)
}

/// **A copy run back is read as the copy is, run the other way**: two
/// halves of a cut hold its edge on one net, each running its own way.
/// Whatever a spline and its copy read, the spline and that copy run back
/// read too, meeting for meeting: the run [`Sense::Opposite`], each
/// parameter on the copy negated, each end of it the other one. Over the
/// whole edge, over parts that overlap, and, on the cubic that crosses
/// itself, beside the run and at its ends. Either order.
#[test]
fn a_copy_run_back_reads_as_the_copy_does_the_other_way() {
    let cubic = loop_of(0.0);
    let r = 0.1875_f64.sqrt();
    let (e, l) = (0.5 - r, 0.5 + r);
    let (mut ends, mut places) = (0, 0);
    for (c, s, t) in [
        (&uneven(), (0.0, 1.0), (0.0, 1.0)),
        (&uneven(), (0.0, 0.7), (0.2, 1.0)),
        (&cubic, (0.0, 0.6), (0.4, 1.0)),
        (&cubic, (0.0, 1.0), (0.5, 1.0)),
        (&cubic, (e, 1.0), (l, 1.0)),
        (&cubic, (0.0, l), (0.0, e)),
    ] {
        for (s, t) in [(s, t), (t, s)] {
            let label = format!("{s:?} against {t:?}");
            let back = c.reversed();
            let a = Span::new(c, s);
            let copy = meet(&a, &Span::new(c, t), band()).unwrap();
            let met = meet(&a, &Span::new(&back, (-t.1, -t.0)), band())
                .unwrap_or_else(|r| panic!("{label}: read as the copy is: {r:?}"));
            assert_eq!(copy.shared, Some(Sense::Same), "{label}: the copy");
            assert_eq!(met.shared, Some(Sense::Opposite), "{label}: one curve");
            for (got, want) in [
                (&met.points[..], &copy.points[..]),
                (&met.beside[..], &copy.beside[..]),
            ] {
                let (n, m) = is_the_copys_turned(got, want, &label);
                (ends, places) = (ends + n, places + m);
            }
        }
    }
    assert!(
        ends > 0 && places > 0,
        "both kinds: {ends} ends, {places} places"
    );
}

/// **A copy run back that refuses keeps what the copy keeps, run the other
/// way**: the wire of [`a_refused_part_keeps_the_other_parts_crossing`],
/// one part of it refused at the band's edge. The run's witnesses and the
/// far loop's crossing are the copy's, meeting for meeting.
#[test]
fn a_refused_copy_run_back_keeps_its_meetings_the_other_way() {
    let c = wire(&LOOPS_EITHER_SIDE);
    let back = c.reversed();
    let (whole, part) = ((0.0, 1.0), (3.0 / 7.0, 4.0 / 7.0));
    for (s, t) in [(whole, part), (part, whole)] {
        let label = format!("{s:?} against {t:?}");
        let a = Span::new(&c, s);
        let Err(copy) = meet(&a, &Span::new(&c, t), band()) else {
            panic!("{label}: the copy refuses")
        };
        let Err(met) = meet(&a, &Span::new(&back, (-t.1, -t.0)), band()) else {
            panic!("{label}: the copy run back refuses")
        };
        let MeetFault::Escalated(diag) = &met.fault else {
            panic!("{label}: a loop at the band's edge escalates: {met:?}")
        };
        assert_eq!(diag.predicate, PairWalkRead::Part.erased(), "{label}");
        assert_eq!(copy.shared, Some(Sense::Same), "{label}: the copy");
        assert_eq!(met.shared, Some(Sense::Opposite), "{label}: one curve");
        assert!(
            !copy.found.is_empty() && !copy.beside.is_empty(),
            "{label}: both lists hold a meeting: {copy:?}"
        );
        is_the_copys_turned(&met.found, &copy.found, &label);
        is_the_copys_turned(&met.beside, &copy.beside, &label);
    }
}

/// **A copy run back with one control point moved off is no run**: past
/// the escalation it is read piece by piece, and in the band's gap the
/// pair escalates on the net's own reading.
#[test]
fn a_copy_run_back_on_another_net_is_no_run() {
    let forward = uneven();
    let moved = |by: f64| {
        let Curve3::Nurbs(net) = forward.reversed() else {
            unreachable!("a spline run back")
        };
        let mut control = net.control().to_vec();
        control[2].z += by;
        Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(net.knot_values().clone(), control, net.weights().to_vec()).unwrap(),
        ))
    };
    let read = |by: f64| {
        let back = moved(by);
        let met = meet(
            &Span::new(&forward, (0.0, 1.0)),
            &Span::new(&back, (-1.0, 0.0)),
            band(),
        );
        met.map(|m| m.shared).map_err(|r| r.fault)
    };
    assert_eq!(
        read(0.5e-9).unwrap(),
        Some(Sense::Opposite),
        "within the zero"
    );
    let Err(MeetFault::Escalated(diag)) = read(4e-9) else {
        panic!("in the gap: {:?}", read(4e-9))
    };
    assert_eq!(diag.predicate, PairWalkRead::OneSpline.erased());
    assert!(
        !matches!(read(0.3), Ok(Some(_))),
        "moved clear: {:?}",
        read(0.3)
    );
}

/// The hyperbola `(b·cosh t, b·sinh t, lift)` over `e^t ∈ [2⁻ⁿ, 2ⁿ]`: one
/// quadratic on simple knots at the powers of four, whose speed ranges
/// over `4ⁿ` between its ends.
fn hyperbola(b: f64, n: i32, lift: f64) -> Curve3<f64> {
    let breaks: Vec<f64> = (0..=n).map(|i| 2.0_f64.powi(2 * i - n)).collect();
    let (first, last) = (breaks[0], breaks[breaks.len() - 1]);
    let flat: Vec<f64> = ([first; 2].into_iter())
        .chain(breaks)
        .chain([last; 2])
        .collect();
    let (control, weights) = (flat[1..flat.len() - 1].windows(2))
        .map(|w| {
            let (pq, sum) = (w[0] * w[1], w[0] + w[1]);
            let on = |x: f64| b * x / sum;
            (Point3::new(on(pq + 1.0), on(pq - 1.0), lift), sum / 2.0)
        })
        .unzip();
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(
            Knots::from(KnotVector::clamped(flat, 2).unwrap()),
            control,
            weights,
        )
        .unwrap(),
    ))
}

/// **Two spans that run slowly at one end and fast at the other are read
/// at each piece's own speed and bend**: a hyperbola 1 cm wide and over a
/// metre long beside its copy a millimetre off, and beside the line of its
/// far limb a millimetre off, clear of each other and in either order. Red
/// where a piece reads the whole carrier's `|C″|`, or the two pieces are
/// halved in turn: the walk then spends its budget.
#[test]
fn spans_of_uneven_speed_beside_each_other_read_clear() {
    let curve = hyperbola(1e-2, 8, 0.0);
    let copy = hyperbola(1e-2, 8, 1e-3);
    // The limb from the vertex to the fast end, and its own chord lifted.
    let stop = 2.0_f64.powi(8);
    let (p, q) = (curve.eval(16.0), curve.eval(stop));
    let line = Curve3::line(p + Vec3::unit_z() * 1e-3, geom_core::UnitVec3::along(q - p));
    let limb = Span::new(&line, (0.0, (q - p).norm()));
    let over = |c| Span::new(c, (1.0 / stop, stop));
    for (label, a, b) in [
        ("its copy", over(&curve), over(&copy)),
        ("its chord", over(&curve), limb),
    ] {
        for (label, met) in [(label, meet(&a, &b, band())), (label, meet(&b, &a, band()))] {
            let met = met.unwrap_or_else(|e| panic!("{label}: {e:?}"));
            assert!(met.points.is_empty(), "{label}: {:?}", met.points);
        }
    }
}

/// A clamped spline in the plane `z = 0` on the breakpoints `breaks`, each
/// simple, from its points and weights.
fn flat_on(d: usize, breaks: &[f64], points: &[[f64; 2]], weights: &[f64]) -> Curve3<f64> {
    let (first, last) = (breaks[0], breaks[breaks.len() - 1]);
    let knots = std::iter::repeat_n(first, d)
        .chain(breaks.iter().copied())
        .chain(std::iter::repeat_n(last, d));
    let knots = KnotVector::clamped(knots.collect(), d).unwrap();
    let points = points.iter().map(|&[x, y]| Point3::new(x, y, 0.0));
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(Knots::from(knots), points.collect(), weights.to_vec()).unwrap(),
    ))
}

/// The meetings of the whole of `a` with the whole of `b`, which reads the
/// same count in either order.
fn whole_pair(a: &Curve3<f64>, b: &Curve3<f64>, label: &str) -> Vec<Meeting<f64>> {
    fn over(c: &Curve3<f64>) -> Span<'_, f64> {
        match c {
            Curve3::Nurbs(n) => Span::new(c, n.domain()),
            _ => unreachable!("the rows' curves are splines"),
        }
    }
    let (a, b) = (over(a), over(b));
    let read = |x, y| meet(x, y, band()).unwrap_or_else(|e| panic!("{label}: {e:?}"));
    let (there, back) = (read(&a, &b), read(&b, &a));
    assert_eq!(there.points.len(), back.points.len(), "{label}");
    there.points
}

/// **A size to stop at that lies in the band's gap stops a piece**: three
/// pairs of splines of uneven speed that cross once, square enough to tell
/// (sines 0.97, 0.68 and 0.19), whose bounds on their bend put the tangency
/// floor at 6.7, 4.2 and 7.1 nanometres at a band of 1 and 10. Red where a
/// piece stops under the floor alone; the last is red where it stops only
/// once its reach is in the band's zero. No bound clears the pieces within
/// 10 nanometres of the meeting, and the walk spends its budget on them.
#[test]
fn a_floor_in_the_bands_gap_stops_the_walk() {
    let first = flat_on(
        3,
        &[
            0.0,
            5.992601397532415,
            6.5450795978586145,
            7.591431629523677,
            16.1287851545031,
        ],
        &[
            [-0.6704099369936535, -0.26902223053157925],
            [-0.6183682946962911, -0.2794583761227727],
            [-0.5914660578626328, -0.298198178404512],
            [-0.45433922558088724, -0.41132577959872096],
            [-0.45385034974024013, -0.41130205349621896],
            [-0.42606911672808423, -0.4777500080032562],
            [-0.4244860619261629, -0.47731180928127104],
        ],
        &[
            0.3013526684432622,
            0.4175504172387863,
            0.07384595805438104,
            8.583384470329918,
            0.1624553894844565,
            0.3732622040918216,
            1.6001609932134142,
        ],
    );
    let second = flat_on(
        2,
        &[0.0, 0.44989678213089324],
        &[
            [-0.46521934531434345, -0.4823890380657615],
            [-0.43915006509323146, -0.4755436383055265],
            [-0.4227651965714398, -0.47332268066480854],
        ],
        &[16.202105330563132, 0.09310252408189441, 18.94139126168088],
    );
    let third = flat_on(
        4,
        &[0.0, 0.017501518945515496],
        &[
            [-0.6631694269427053, 0.3409535836570535],
            [-0.6625950626684288, 0.34011619676470106],
            [-0.6620706753728309, 0.3404290167857545],
            [-0.6607246185689386, 0.34040245289555376],
            [-0.6605180296046814, 0.3400816162386655],
        ],
        &[
            8.649955909273732,
            0.5290357109968339,
            2.669770551625797,
            0.799406159138208,
            0.060972048662901124,
        ],
    );
    let fourth = flat_on(
        3,
        &[0.0, 2.5123805644877506],
        &[
            [-0.7416817336031261, 0.3035223961922191],
            [-0.5224482867725276, 0.4059358650278448],
            [-0.3201422637898619, 0.49683817495403404],
            [-0.31990224184256644, 0.49724198877183967],
        ],
        &[
            2.599356304753195,
            5.141129038637987,
            0.6766029859688869,
            0.7873964190562863,
        ],
    );
    let fifth = flat_on(
        3,
        &[0.0, 0.059840900366840324],
        &[
            [-0.0731578352299368, -0.10492653807927665],
            [-0.07190815862865005, -0.10436968248343156],
            [-0.016680044488414203, -0.11868030989778008],
            [-0.012436888068601527, -0.11434477886295732],
        ],
        &[
            0.14305892890939217,
            9.348473363979924,
            0.08585594212701235,
            0.47542922889675554,
        ],
    );
    let sixth = flat_on(
        2,
        &[0.0, 3.435344331415571, 3.4476078403594093],
        &[
            [-0.1412767440318306, -0.10981447284786539],
            [-0.02425351493100175, -0.10617547694226076],
            [-0.01121948635240938, -0.10664312587495406],
            [-0.010216649480978446, -0.10663349854814907],
        ],
        &[
            0.6135335528851734,
            0.32320442313099174,
            0.25007208784376816,
            1.7104294378459537,
        ],
    );
    for (label, a, b, at) in [
        (
            "7.1 nm",
            &fifth,
            &sixth,
            [-0.05501708441409522, -0.1073555415523164],
        ),
        (
            "6.7 nm",
            &first,
            &second,
            [-0.4261926780765223, -0.4740509694349463],
        ),
        (
            "4.2 nm",
            &third,
            &fourth,
            [-0.6623351303107333, 0.3405725898443027],
        ),
    ] {
        let found = whole_pair(a, b, label);
        let [one] = found[..] else {
            panic!("{label}: they cross once: {found:?}")
        };
        assert!(
            matches!(one.kind, MeetingKind::Crossing),
            "{label}: {one:?}"
        );
        let off = one.point - Point3::new(at[0], at[1], 0.0);
        assert!(off.norm() < 1e-9, "{label}: {one:?}");
    }
}

/// **A touch on a flat stretch is cut to the flat stretch's size**, however
/// sharply the curve turns elsewhere: a line touched by a parabola of 10 m
/// radius that runs on into a turn of a tenth of a millimetre. Red where
/// the size to stop at is read off the whole carrier's bend: the walk then
/// cuts the touch's arc three hundred times finer and spends its budget.
#[test]
fn a_touch_on_a_flat_stretch_is_not_cut_for_a_turn_elsewhere() {
    // `y = x²/20` over `x ∈ [−1, 1]`, then a hook whose first leg carries
    // the tangent on.
    let curve = flat_on(
        2,
        &[0.0, 1.0, 1.1],
        &[[-1.0, 0.05], [0.0, -0.05], [1.0, 0.05], [1.0, 0.0501]],
        &[1.0; 4],
    );
    let line = flat_on(1, &[0.0, 1.0], &[[-1.3, 0.0], [1.7, 0.0]], &[1.0; 2]);
    let _ = whole_pair(&curve, &line, "a flat touch");
}

/// **A pair that runs together on two nets is one run**: a straight spline on
/// a line, on one longer than it, and on itself at another degree. One that
/// runs unevenly along the line is refused before the bisection, naming no
/// more than its ends and points between.
/// Red where [`super::walk`]'s run readings are dropped (the walk
/// ends at its budget, with a meeting for each piece about the run).
#[test]
fn a_run_on_two_nets_is_read_or_refused_before_the_bisection() {
    let line = Curve3::line(
        at([0.0; 3]),
        geom_core::UnitVec3::along(at([1.0, 0.0, 0.0]) - at([0.0; 3])),
    );
    let straight = spline::<f64>(1, vec![at([0.0; 3]), at([1.0, 0.0, 0.0])], &[1.0; 2]);
    let poles = [0.0, 0.5, 1.0].map(|x| at([x, 0.0, 0.0]));
    let raised = spline::<f64>(2, poles.to_vec(), &[1.0; 3]);
    let uneven = [0.0, 0.3, 1.0].map(|x| at([x, 0.0, 0.0]));
    let uneven = spline::<f64>(2, uneven.to_vec(), &[1.0; 3]);
    let spans = [whole(&uneven), Span::new(&line, (0.0, 1.0))];
    for (x, y) in [(0, 1), (1, 0)] {
        let refused = meet(&spans[x], &spans[y], band()).unwrap_err();
        let exhausted = MeetFault::Unsettled(crate::roots::Unsettled::Exhausted);
        assert_eq!(refused.fault, exhausted, "unevenly along a line");
        assert!(refused.found.len() < 12, "{:?}", refused.found);
    }
    for (label, a, (b, stop)) in [
        ("on a line", straight.clone(), (line.clone(), 1.0)),
        ("on a longer line", straight.clone(), (line.clone(), 3.0)),
        ("on a net of another degree", straight, (raised, 1.0)),
    ] {
        let spans = [whole(&a), Span::new(&b, (0.0, stop))];
        for (x, y) in [(0, 1), (1, 0)] {
            let met = meet(&spans[x], &spans[y], band());
            let met = met.unwrap_or_else(|e| panic!("{label}: {:?}", e.fault));
            assert!(met.shared.is_some() && met.shares_a_run(), "{label}");
        }
    }
}

/// **A pair near all along is read by the walk** where a point of it stands
/// off the zero band: a wave through a line, whether it leaves the band by
/// far or by ten thousand escalations; two straight spans end to end, one's
/// carrier running on along the other's; and a crossing of two spans a few
/// bands long. Each reads its meetings, near everywhere else as it may be.
/// Red where [`super::walk`]'s run reading reads the points about a run and
/// not all of it, or a foot off its span.
#[test]
fn a_pair_near_all_along_is_read_by_the_walk() {
    let straight = |from: [f64; 2], to: [f64; 2]| {
        let ends = [from, to].map(|[x, y]| at([x, y, 0.0]));
        spline::<f64>(1, ends.to_vec(), &[1.0; 2])
    };
    let line = straight([0.0, 0.0], [1.0, 0.0]);
    let count = |a: &Curve3<f64>, b: &Curve3<f64>| {
        meet(&whole(a), &whole(b), band()).map_or_else(|r| Err(r.fault), |met| Ok(met.points.len()))
    };
    for height in [0.05, 2e-4] {
        let poles = (0..=16_u32)
            .map(|k| {
                let y = match k {
                    0 | 16 => 0.0,
                    _ if k % 2 == 1 => height,
                    _ => -height,
                };
                at([f64::from(k) / 16.0, y, 0.0])
            })
            .collect();
        let wave = spline::<f64>(2, poles, &[1.0; 17]);
        assert_eq!(count(&wave, &line), Ok(16), "a wave {height} high");
    }
    let on = straight([1.0, 0.0], [2.0, 0.0]);
    assert_eq!(count(&line, &on), Ok(1), "end to end");
    let short = straight([-3e-8, -3e-8], [3e-8, 3e-8]);
    let over = straight([-3e-8, 3e-8], [3e-8, -3e-8]);
    assert_eq!(count(&short, &over), Ok(1), "a few bands long");
}

/// **A spline is cut into parts that each run on**: an arch is one, a
/// spline that loops over itself several, end to end over its whole span,
/// and one with a crease is cut there. A cusp is in no part, nor is a turn
/// within the band, and the cutting says which. Red where the parts skip a
/// stretch, or the parts beside a tight turn are not asked how long they
/// are. That no part closes on itself is `apart_rows`' fuzz.
#[test]
fn a_spline_is_cut_into_parts_that_run_on() {
    let parts = |c: &Curve3<f64>| super::parts_that_run_on(&whole(c), band());
    let drawn = |poles: [[f64; 2]; 4]| {
        let poles = poles.map(|[x, y]| at([x, y, 0.0]));
        spline::<f64>(3, poles.to_vec(), &[1.0; 4])
    };
    let arch = drawn([[0.0, 0.0], [1.0, 0.5], [3.0, 0.5], [4.0, 0.0]]);
    assert_eq!(parts(&arch), Ok(vec![(0.0, 1.0)]));
    let looped = drawn([[0.0, 0.0], [6.0, -3.0], [-2.0, -3.0], [4.0, 0.0]]);
    let cut = parts(&looped).unwrap();
    assert!(cut.len() > 2, "{cut:?}");
    assert_eq!((cut[0].0, cut[cut.len() - 1].1), (0.0, 1.0));
    assert!(cut.windows(2).all(|w| w[0].1 == w[1].0), "{cut:?}");
    let corners = [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]].map(at);
    let creased = spline::<f64>(1, corners.to_vec(), &[1.0; 3]);
    assert_eq!(parts(&creased), Ok(vec![(0.0, 0.5), (0.5, 1.0)]));
    // `C′ = 0` at the middle.
    let cusped = drawn([[0.0, 0.0], [4.0, -2.0], [0.0, -2.0], [4.0, 0.0]]);
    assert_eq!(parts(&cusped), Err(PartsUnread::TurnsBack));
    // Short of the cusp by less than the band reads, and past it: a turn
    // back in a tip, or a loop, too small to read.
    for past in [-1e-9, 1e-9] {
        let near = drawn([[0.0, 0.0], [4.0 + past, -2.0], [-past, -2.0], [4.0, 0.0]]);
        assert!(parts(&near).is_err(), "{past}");
    }
    // A straight way in, a half turn `r` across, and the way back.
    let hairpin = |r: f64| {
        let poles = [
            [0.0, 0.0],
            [1.0, 0.0],
            [1.0 + r, 0.0],
            [1.0 + r, r],
            [1.0, r],
            [0.0, r],
        ];
        let poles = poles.map(|[x, y]| at([x, y, 0.0]));
        parts(&spline::<f64>(2, poles.to_vec(), &[1.0; 6]))
    };
    let zero = band().zero();
    assert!(hairpin(1e3 * zero).is_ok());
    assert_eq!(hairpin(3.0 * zero), Err(PartsUnread::ShortPart));
    assert_eq!(hairpin(0.01 * zero), Err(PartsUnread::TurnsBack));
}

/// **A straight run is one part however slowly it goes**: a cubic along a
/// line whose speed falls to `creep` at its middle parameter, where `C″`
/// is as large as at its ends over the whole. Where the speed falls below
/// zero it turns back on itself, and is not read.
///
/// Red against: a part asked to run farther than the band.
#[test]
fn a_slow_straight_run_is_one_part() {
    // `s³ + creep·s` over `(-1, 1)`.
    let parts = |creep: f64| {
        let inner = (1.0 - creep / 3.0) / (1.0 + creep);
        let poles = [-1.0, inner, -inner, 1.0].map(|x| at([x, 0.0, 0.0]));
        super::parts_that_run_on(&whole(&spline::<f64>(3, poles.to_vec(), &[1.0; 4])), band())
    };
    for creep in [1.0, 1e-3, 1e-8, 0.0] {
        assert_eq!(parts(creep).unwrap(), [(0.0, 1.0)], "{creep}");
    }
    assert!(parts(-0.1).is_err());
}

/// **A pair the walk names beside a touch is carried to where the two run
/// level**: `y = x²` against the line `y = h`, named where they cross. The
/// gap there is `h`, so the answer turns on `h` alone: inside the zero band
/// the level pair, between it and the escalation undecided, past it a
/// crossing at an angle. Two lines at an angle are level nowhere. Red where
/// the gap at the level pair is not asked.
#[test]
fn a_pair_beside_a_touch_is_carried_to_the_level_pair() {
    let poles = [[-1.0, 1.0, 0.0], [0.0, -1.0, 0.0], [1.0, 1.0, 0.0]];
    let bowl = spline::<f64>(2, poles.map(at).to_vec(), &[1.0; 3]);
    let straight = |h0: f64, h1: f64| {
        spline::<f64>(1, vec![at([-1.0, h0, 0.0]), at([1.0, h1, 0.0])], &[1.0; 2])
    };
    // Both run `x = 2t − 1`.
    let level = |a: &Curve3<f64>, b: &Curve3<f64>, x: f64| {
        let t = 0.5 * (x + 1.0);
        super::beside_a_touch((&whole(a), &whole(b)), (t, t), Vec3::unit_z(), band())
    };
    let under = |h: f64| level(&bowl, &straight(h, h), h.sqrt());
    for h in [0.0, 5e-10] {
        let (s, t) = under(h).unwrap().unwrap();
        assert!(
            (s - 0.5).abs() < 1e-12 && (t - 0.5).abs() < 1e-12,
            "{h}: {s} {t}"
        );
    }
    assert!(under(5e-9).is_err());
    assert_eq!(under(5e-8).unwrap(), None);
    assert_eq!(under(0.01).unwrap(), None);
    let steep = level(&straight(-1.0, 1.0), &straight(1.0, -1.0), 0.0);
    assert_eq!(steep.unwrap(), None);
    // `x·(x + 8/15)·(x − 4/5)²` over `(-1, 1)` crosses the line at an angle
    // at 0, from where the first step lands on the touch at 4/5.
    let (p, q) = (8.0 / 15.0, 0.8);
    let (b, c, d) = (p - 2.0 * q, q * q - 2.0 * p * q, p * q * q);
    // The heights at which its blossom reads each pole.
    let pole = |k: i32| {
        let ones: Vec<f64> = (0..4).map(|i| if i < k { 1.0 } else { -1.0 }).collect();
        let of = |n: usize| -> f64 {
            let (mut sum, mut count) = (0.0, 0.0);
            for set in 0..16_u32 {
                if set.count_ones() as usize == n {
                    count += 1.0;
                    sum += (0..4)
                        .filter(|i| set >> i & 1 == 1)
                        .map(|i| ones[i])
                        .product::<f64>();
                }
            }
            sum / count
        };
        at([
            -1.0 + 0.5 * f64::from(k),
            of(4) + b * of(3) + c * of(2) + d * of(1),
            0.0,
        ])
    };
    let twice = spline::<f64>(4, (0..=4).map(pole).collect(), &[1.0; 5]);
    let zeros = [0.0, 0.8].map(|x: f64| twice.eval(0.5 * (x + 1.0)).y.abs());
    assert!(zeros.iter().all(|&y| y < 1e-14), "{zeros:?}");
    assert_eq!(level(&twice, &straight(0.0, 0.0), 0.0).unwrap(), None);
}

/// **Two sides of one corner stand apart past it where a line through it
/// parts them**: two splines that leave the origin at an angle or in line
/// with each other. Two that leave it along one ray and part, and two that
/// meet again, are left to the walk past the corner, which shows the first
/// apart and never the second.
#[test]
fn two_sides_of_a_corner_stand_apart_past_it() {
    let from_origin = |poles: [[f64; 2]; 2]| {
        let [p, q] = poles.map(|[x, y]| at([x, y, 0.0]));
        spline::<f64>(2, vec![at([0.0; 3]), p, q], &[1.0; 3])
    };
    let apart = |a: &Curve3<f64>, b: &Curve3<f64>| {
        let ends = [(SpanEnd::Start, SpanEnd::Start)];
        let [a, b] = [a, b].map(|c| whole(c).joined_where_drawn(SpanEnd::Start));
        super::apart_past_ends(&a, &b, &ends, Some(Vec3::unit_z()), band())
    };
    let along = from_origin([[1.0, 0.0], [2.0, 0.5]]);
    for (label, poles, want) in [
        ("at an angle", [[0.0, 1.0], [-0.5, 2.0]], true),
        ("run on through", [[-1.0, 0.0], [-2.0, 0.5]], true),
        ("along one ray", [[1.0, 0.0], [2.0, -0.5]], true),
        ("meeting again", [[0.0, 1.0], [2.0, -0.2]], false),
        ("at its far end", [[0.0, 1.0], [2.0, 0.5]], false),
    ] {
        assert_eq!(apart(&along, &from_origin(poles)), want, "{label}");
    }
}

/// **What crosses beside a corner that a line parts is not shown apart**:
/// one side comes back over the other's near half, from past its own; and
/// two sides that share both ends, one's second half over the other's
/// first. Each stands apart where it stays on its own side, whichever side
/// is named first.
///
/// Red against: the far half of the second side not asked of the near half
/// of the first, or the two halves at opposite ends not asked of each
/// other.
#[test]
fn a_side_that_comes_back_over_a_corners_other_side_is_not_apart() {
    let drawn = |d: usize, poles: &[[f64; 2]]| {
        let net = poles.iter().map(|&[x, y]| at([x, y, 0.0])).collect();
        spline::<f64>(d, net, &vec![1.0; poles.len()])
    };
    let floor = drawn(1, &[[0.0, 0.0], [8.0, 0.0]]);
    let (one, both) = (
        [(SpanEnd::Start, SpanEnd::Start)],
        [
            (SpanEnd::Start, SpanEnd::Start),
            (SpanEnd::Stop, SpanEnd::Stop),
        ],
    );
    let apart = |poles: &[[f64; 2]], d: usize, ends: &[(SpanEnd, SpanEnd)]| {
        let side = drawn(d, poles);
        let named =
            |c| (ends.iter()).fold(whole(c), |span, &(end, _)| span.joined_where_drawn(end));
        let (a, b) = (named(&floor), named(&side));
        [(&a, &b), (&b, &a)]
            .map(|(a, b)| super::apart_past_ends(a, b, ends, Some(Vec3::unit_z()), band()))
    };
    let back = |y: f64| [[0.0, 0.0], [0.0, 1.0], [0.6, 1.0], [0.5, y]];
    assert_eq!(apart(&back(0.5), 3, &one), [true; 2]);
    assert_eq!(apart(&back(-1.0), 3, &one), [false; 2]);
    let over = |s: f64| {
        let way = [[0.0, 0.0], [0.0, 2.0], [0.0, 4.0], [1.0, 4.0], [2.0, 2.0]];
        let rest = [[2.0, 2.0 * s], [5.0, 3.0 * s], [8.0, 3.0 * s], [8.0, 0.0]];
        [way.to_vec(), rest.to_vec()].concat()
    };
    assert_eq!(apart(&over(1.0), 2, &both), [true; 2]);
    assert_eq!(apart(&over(-1.0), 2, &both), [false; 2]);
}
