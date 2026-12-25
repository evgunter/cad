//! Two spans of one circle ([`meet`]), read over a symbolic box and against
//! the arcs' own overlap.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, StoresFoot};
use geom_core::sym::{ParamSymbol, with_session_retry};
use geom_core::{
    Band, Bounds as _, Interval, Margin, Point3, Real as _, Sign, Size, Sym, SymBudget, SymRetry,
    SymRules, Vec3,
};
use test_utils::fuzz;

use super::either_way_rows::by_the_picks_way;
use super::{
    EdgePairPose, Hit, MeetFault, MeetRead, MeetRefusal, Meetings, PairWindowRead, Span, SpanEnd,
    SpanRead, meet,
};

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// The circle of radius `r` about `(0, 0.25, 0)`, its zero turned by `x`,
/// about `+z` or `−z`.
fn rim<T: StoresFoot>(r: T, x: f64, down: bool) -> Curve3<T> {
    let k = T::from_f64;
    Curve3::circle(
        Point3::new(k(0.0), k(0.25), k(0.0)),
        Vec3::new(k(0.0), k(0.0), k(if down { -1.0 } else { 1.0 })),
        Size::fixture(r),
        Vec3::new(k(x.cos()), k(x.sin()), k(0.0)),
    )
}

/// What `meet` answers and logs of the arcs `a` and `b` of the rim of
/// radius `r`: its answer, its verdicts, and whether it left an escalation.
fn read<T: StoresFoot>(
    r: T,
    a: (f64, f64),
    b: (f64, f64),
) -> (Option<(bool, usize)>, Vec<String>, bool) {
    let c = rim(r, 0.0, false);
    let at = |(lo, hi): (f64, f64)| Span::new(&c, (T::from_f64(lo), T::from_f64(hi)));
    let bracket = geom_core::k_stats::Bracket::open();
    let met = meet(&at(a), &at(b), band());
    let rec = bracket.finish();
    let verdicts = rec.verdicts.iter();
    (
        met.ok().map(|m| (m.shares_a_run(), m.points.len())),
        verdicts
            .map(|v| format!("{}:{:?}", v.predicate, v.sign))
            .collect(),
        !rec.escalations.is_empty(),
    )
}

/// **A shared vertex reads alike in both lanes over the rim's radius.** Two
/// arcs of one rim share a vertex, the radius over `0.5 ± w` m. The vertex's
/// own reading is an identity, and so is what the arcs' widths leave of a
/// turn, so the box answers and logs as `f64` does at every width, with
/// nothing left open. Red where a run is looked for at a foot, whose chord to
/// the end is no identity.
#[test]
fn a_shared_vertex_reads_alike_over_a_box_on_the_radius() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (a, b) = ((-1.0, 1.0), (-2.0, -1.0));
    let point = read::<f64>(0.5, a, b);
    assert!(!point.2, "{point:?}");
    for i in 0..12 {
        let w = 1e-7 * 10f64.powf(0.4 * f64::from(i));
        let (lo, hi) = (0.5 - w, 0.5 + w);
        let over = || {
            let r = Interval::from_bounds(lo, hi);
            read::<Sym<Interval>>(Sym::param_over(ParamSymbol::new(1), r, lo, hi), a, b)
        };
        let over = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), over).0;
        assert_eq!(over, point, "{w:e} m each way");
    }
}

/// **The two halves of a circle are read over a box of its radius as at its
/// middle**: a radius of 0.25 m, and 0.25 ± 0.24 m, either way round, and the
/// second half drawn from the other side, which turns its axis over. They
/// run alike or opposite by their axes, and the radius is a length either
/// has. Red where the sense is read off the axis times the radius twice,
/// normalized: over the box the radius is then divided by itself, and the
/// cosine's low end is in the band.
#[test]
fn two_halves_of_a_circle_are_read_over_a_wide_box_of_its_radius() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    fn halves<T: StoresFoot>(r: T, down: bool) -> (Option<(bool, usize)>, bool) {
        let (c, d) = (rim(r, 0.0, false), rim(r, 0.0, down));
        let at = |(lo, hi): (f64, f64)| (T::from_f64(lo), T::from_f64(hi));
        let second = if down { (-TAU, -PI) } else { (PI, TAU) };
        let (a, b) = (Span::new(&c, at((0.0, PI))), Span::new(&d, at(second)));
        let bracket = geom_core::k_stats::Bracket::open();
        let met = [meet(&a, &b, band()), meet(&b, &a, band())];
        let open = !bracket.finish().escalations.is_empty();
        let [ab, ba] = met.map(|m| m.ok().map(|m| (m.shares_a_run(), m.points.len())));
        assert_eq!(ab, ba, "the two orders");
        (ab, open)
    }
    for down in [false, true] {
        let point = halves::<f64>(0.25, down);
        assert_eq!(point, (Some((false, 2)), false), "f64, turned over: {down}");
        let (lo, hi) = (0.01, 0.49);
        let over = || {
            let r = Interval::from_bounds(lo, hi);
            halves::<Sym<Interval>>(Sym::param_over(ParamSymbol::new(1), r, lo, hi), down)
        };
        let over = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), over).0;
        assert_eq!(over, point, "over the box, turned over: {down}");
    }
}

/// **Two arcs of one circle are a run where they overlap and none where they
/// do not**: half and whole turns, arcs past half a turn, two shared
/// stretches, an end opposite the other's middle, either sense and either
/// naming, by the arcs' own overlap. Poses with two ends in the band's gap of
/// each other, or an overlap in the band's gap, are left out. Red where the
/// second's middle is not named round the turn.
#[test]
fn two_arcs_of_one_circle_are_a_run_where_they_overlap() {
    let mut rng = fuzz::start("two_arcs_of_one_circle_are_a_run_where_they_overlap");
    let edge = 1.05 * band().escalate();
    let (mut runs, mut none) = (0, 0);
    for draw in 0..fuzz::scaled(140) {
        let r = rng.log_uniform(0.3, 10.0);
        let mut length = || match rng.below(5) {
            0 => TAU,
            1 => TAU - rng.log_uniform(1e-6, 1.0),
            2 => PI,
            3 => rng.range(3.2, 6.2),
            _ => rng.log_uniform(1e-6, 3.0),
        };
        let (la, lb) = (length(), length());
        let a0 = rng.range(-3.0, 3.0);
        let from = [0.0, la, -lb, 0.5 * la, 0.5 * la + PI, la - lb][rng.below(6)];
        let b0 = a0 + from + [0.0, rng.range(-1.0, 1.0)][rng.below(2)];
        let ends = [a0, a0 + la].map(|x| [b0, b0 + lb].map(|y| (x - y + PI).rem_euclid(TAU) - PI));
        let gap = |d: f64| (0.9 * band().zero()..edge).contains(&(d.abs() * r));
        if ends.into_iter().flatten().any(gap) || [TAU - la, TAU - lb].into_iter().any(gap) {
            continue;
        }
        let overlap = (-3..=3)
            .map(|k| f64::from(k) * TAU)
            .map(|s| (a0 + la).min(b0 + lb + s) - a0.max(b0 + s))
            .fold(f64::MIN, f64::max);
        if (band().zero()..edge).contains(&(overlap * r)) {
            continue;
        }
        let want = overlap * r > edge;
        let (turned, down) = (rng.range(-1.0, 1.0), rng.below(2) == 1);
        let (c, d) = (rim(r, 0.0, false), rim(r, turned, down));
        let over = if down {
            (turned - b0 - lb, turned - b0)
        } else {
            (b0 - turned, b0 + lb - turned)
        };
        let (a, b) = (Span::new(&c, (a0, a0 + la)), Span::new(&d, over));
        for (p, q) in [(&a, &b), (&b, &a)] {
            let met = meet(p, q, band());
            assert_eq!(
                met.as_ref().ok().map(Meetings::shares_a_run),
                Some(want),
                "draw {draw}: {a0} for {la}, {b0} for {lb}, radius {r}: {met:?}; {}",
                fuzz::replay()
            );
        }
        *(if want { &mut runs } else { &mut none }) += 1;
    }
    assert!(runs > 0 && none > 0, "{runs} runs and {none} without");
}

type Boxed = Sym<Interval>;

/// What `f` answers with its parameter over `at ± w`, with the forms kept.
fn over<A>(at: f64, w: f64, mut f: impl FnMut(Boxed) -> A) -> A {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (lo, hi) = (at - w, at + w);
    let run = || {
        let s = Interval::from_bounds(lo, hi);
        f(Sym::param_over(ParamSymbol::new(1), s, lo, hi))
    };
    with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), run).0
}

/// The verdicts of a reading in its order, and the questions it left open.
type Log = (
    Vec<(geom_core::Predicate, geom_core::Sign)>,
    Vec<Option<geom_core::Predicate>>,
);

/// What `meet` answers of one pair.
type Met<T> = Result<Meetings<T>, MeetRefusal<T>>;

/// `meet` of `a` and `b` in both orders, each with its log.
fn both_ways<T: StoresFoot>(a: &Span<'_, T>, b: &Span<'_, T>, band: Band) -> [(Met<T>, Log); 2] {
    read_both_ways(meet, a, b, band)
}

/// `read` of `a` and `b` in both orders, each with its log.
fn read_both_ways<T: StoresFoot>(
    read: impl Fn(&Span<'_, T>, &Span<'_, T>, Band) -> Met<T>,
    a: &Span<'_, T>,
    b: &Span<'_, T>,
    band: Band,
) -> [(Met<T>, Log); 2] {
    [(a, b), (b, a)].map(|(p, q)| {
        let bracket = geom_core::k_stats::Bracket::open();
        let met = read(p, q, band);
        let log = bracket.finish();
        let signs = log.verdicts.iter().map(|v| (v.predicate, v.sign));
        let open = log.escalations.iter().map(|e| e.source.predicate);
        (met, (signs.collect(), open.collect()))
    })
}

fn bands() -> [Band; 3] {
    [1e-6, 1e-9, 1.37e-12].map(|z| Band::new(z, 10.0 * z).unwrap())
}

/// Two arcs of one circle or one ellipse, the second slid by the parameter.
type Slid = ((f64, f64), (f64, f64));

/// The ellipse `1.5` by `r`, or the circle of radius `r`.
fn conic<T: StoresFoot>(r: f64, thin: bool) -> Curve3<T> {
    let k = T::from_f64;
    if thin {
        let (axis, u) = (
            Vec3::new(k(0.0), k(0.0), k(1.0)),
            Vec3::new(k(1.0), k(0.0), k(0.0)),
        );
        let frame = geom::Frame::new(Point3::new(k(0.0), k(0.25), k(0.0)), axis, u);
        let sizes = (Size::fixture(k(1.5)), Size::fixture(k(r)));
        Curve3::Ellipse(geom::Ellipse::new(frame, sizes.0, sizes.1))
    } else {
        rim(k(r), 0.0, false)
    }
}

/// **A run is read off no point that can fall on an end.** Two arcs of one
/// conic at their nominal places and slid over `± √ε / 30`: a half turn and a
/// half turn a quarter on, where each one's middle is the other's end; the
/// same a hair further; an arc that starts at the other's middle; one centred
/// in the other; and two that share both a run and a turn's other side. Each
/// is a run in both orders, with the decisions `f64` takes in its order. On a
/// circle nothing is left open, and on an ellipse an end's gap from it alone.
/// Red where a run is shown by a span's middle.
#[test]
fn two_arcs_in_a_symmetric_pose_leave_nothing_open_over_a_box() {
    let poses: [Slid; 5] = [
        ((0.0, PI), (0.5 * PI, 1.5 * PI)),
        ((0.0, PI), (0.5 * PI + 1e-4, 1.5 * PI + 1e-4)),
        ((0.0, 1.0), (0.5, 0.9)),
        ((0.0, 1.0), (0.25, 0.75)),
        ((0.0, 5.0), (3.0, 8.0)),
    ];
    fn read<T: StoresFoot>(
        slide: T,
        thin: bool,
        (a, b): Slid,
        band: Band,
    ) -> [(Option<bool>, Log); 2] {
        let c = conic::<T>(0.5, thin);
        let k = T::from_f64;
        let a = Span::new(&c, (k(a.0), k(a.1)));
        let b = Span::new(&c, (k(b.0) + slide, k(b.1) + slide));
        both_ways(&a, &b, band).map(|(met, log)| (met.ok().map(|m| m.shares_a_run()), log))
    }
    for band in bands() {
        for thin in [false, true] {
            // An ellipse's forms are long, so it is read once.
            let read_of = match (thin, band.zero() == 1e-9) {
                (false, _) => &poses[..],
                (true, true) => &poses[..1],
                (true, false) => &[],
            };
            for &pose in read_of {
                let at_f64 = read(0.0, thin, pose, band);
                let boxed = over(0.0, band.zero().sqrt() / 30.0, |s| {
                    read(s, thin, pose, band)
                });
                for (point, over) in at_f64.iter().zip(&boxed) {
                    assert_eq!(over.0, Some(true), "{pose:?}, thin {thin}: {over:?}");
                    let ends_gap = Some(SpanRead::On.erased());
                    let left = over.1.1.iter().all(|open| thin && *open == ends_gap);
                    assert!(left, "{pose:?}, thin {thin}: {over:?}");
                    if over.1.1.is_empty() {
                        assert_eq!(over, point, "{pose:?}, thin {thin}");
                    }
                }
            }
        }
    }
}

/// **Arcs that together pass a turn have two runs, and the point named is in
/// one of them at every member**: two arcs opposite each other, slid over a
/// box either side of it, where which end's run is the longer turns with the
/// member. The point the box names is inside both arcs at each. Red where it
/// is the hull of the two runs' middles.
#[test]
fn a_run_named_over_a_box_is_inside_both_arcs_at_every_member() {
    // An ellipse's forms are long, so it is read once.
    let poses = [
        (false, PI + 0.2, 1e-3),
        (false, PI + 0.2, 0.03),
        (false, 4.0, 1e-2),
        (true, PI + 0.2, 0.03),
    ];
    for (thin, wide, w) in poses {
        for way in 0..2 {
            let (from, to) = over(0.0, w, |s| {
                let c = conic::<Boxed>(0.5, thin);
                let k = Boxed::from_f64;
                let a = Span::new(&c, (k(0.0), k(wide)));
                let b = Span::new(&c, (s + k(PI), s + k(PI + wide)));
                let [(one, _), (two, _)] = both_ways(&a, &b, band());
                let met = [one, two][way].clone().unwrap();
                let inside = met.points.iter().find(|m| m.inside_both()).unwrap();
                let Hit::On { t, .. } = (if way == 0 { inside.on_a } else { inside.on_b }) else {
                    unreachable!("inside both")
                };
                let ends = t.ends().unwrap();
                (ends.lo(), ends.hi())
            });
            let within = |lo: f64, hi: f64| lo < from && to < hi;
            // The second arc less a turn, or as it stands, at its worst.
            let runs = [(0.0, PI + wide - TAU - w), (PI + w, wide)];
            assert!(
                runs.iter().any(|&(lo, hi)| within(lo, hi)),
                "{wide} ± {w}: {from}..{to} in none of {runs:?}"
            );
        }
    }
}

/// **A run that no one place is in at every member refuses, and is not passed
/// over**: two arcs opposite each other whose ends overlap by `0.01` at the
/// nominal, slid by more than that, so each of the two runs is gone at some
/// member while the other is there. The refusal is the length's, and the pair's
/// question is open on the log, so that a drive splits the box there: each quarter of it, narrower than the overlap,
/// answers. Red where the length is read at the nearer copy alone.
#[test]
fn a_run_in_no_one_place_refuses_by_its_length() {
    let quarter = |at: f64| (at, 0.0045, true);
    for (at, w, run) in [
        (0.0, 0.018, false),
        quarter(-0.0135),
        quarter(-0.0045),
        quarter(0.0045),
        quarter(0.0135),
    ] {
        over(at, w, |s| {
            let c = conic::<Boxed>(0.5, false);
            let k = Boxed::from_f64;
            let a = Span::new(&c, (k(0.0), k(PI + 0.01)));
            let b = Span::new(&c, (s + k(PI), s + k(TAU + 0.01)));
            for (met, log) in both_ways(&a, &b, band()) {
                match met {
                    Ok(met) => assert!(run && met.shares_a_run(), "± {w}: {met:?}"),
                    Err(refusal) => {
                        let MeetFault::Escalated(open) = refusal.fault else {
                            panic!("± {w}: {refusal:?}")
                        };
                        let own = EdgePairPose::Overlap.erased();
                        assert!(!run && open.predicate == Some(own), "± {w}: {open:?}");
                        assert!(refusal.shared.is_some(), "one curve all the same");
                        assert!(log.1.contains(&Some(MeetRead::Meets.erased())), "{log:?}");
                    }
                }
            }
        });
    }
}

/// **Arcs that meet at a joint share no run, at any width of the box**: two
/// quarters end to end, two halves that close the turn, and an arc whose
/// other end stops short of closing it, the circle turned over `± w` and the
/// joints one vertex of both. The length is decided at each, whatever the
/// ends' own readings leave. Red where the length at a joint is read by an
/// angle, whose remainder over the box is second order.
#[test]
fn arcs_that_meet_at_a_joint_share_no_run_at_any_width() {
    let poses: [(Slid, usize); 3] = [
        (((0.0, 0.5 * PI), (0.5 * PI, PI)), 1),
        (((0.0, PI), (PI, TAU)), 2),
        (((0.0, 2.0), (2.0, 6.0)), 1),
    ];
    let mut answered = 0;
    for ((a, b), points) in poses {
        for w in [1e-6, 1e-4, 1e-2] {
            over(0.3, w, |turned| {
                let k = Boxed::from_f64;
                let (sin, cos) = turned.sin_cos();
                let c = Curve3::circle(
                    Point3::new(k(0.0), k(0.25), k(0.0)),
                    Vec3::new(k(0.0), k(0.0), k(1.0)),
                    Size::fixture(k(0.5)),
                    Vec3::new(cos, sin, k(0.0)),
                );
                let at = |(lo, hi): (f64, f64)| Span::new(&c, (k(lo), k(hi)));
                let (first, mut second) = (at(a), at(b));
                second = second.joined(SpanEnd::Start, c.eval(k(a.1)), band());
                if points == 2 {
                    second = second.joined(SpanEnd::Stop, c.eval(k(a.0)), band());
                }
                for (met, log) in both_ways(&first, &second, band()) {
                    let own = [EdgePairPose::RunsAlong, EdgePairPose::Overlap]
                        .map(|open| Some(open.erased()));
                    let open = log.1.iter().any(|open| own.contains(open));
                    assert!(!open, "{a:?}, {b:?} ± {w}: {log:?}");
                    if log.1.is_empty() {
                        let met = met.unwrap_or_else(|r| panic!("{a:?}, {b:?} ± {w}: {r:?}"));
                        assert!(!met.shares_a_run(), "{a:?}, {b:?} ± {w}");
                        assert_eq!(met.points.len(), points, "{a:?}, {b:?} ± {w}");
                        answered += 1;
                    }
                }
            });
        }
    }
    assert!(answered > 0, "none answered");
}

/// **What an overlap's length answers**: a second arc whose end stands `off`
/// bands from the first's, at one end or at both. Overlapping by no more than
/// the zero, or apart, it is no run; past the escalation it is one; in the
/// gap it refuses. On a circle and on an ellipse, run either way, in both
/// orders. Red where a length in the gap is read as none.
#[test]
fn an_overlap_is_a_run_past_the_escalation_and_none_within_the_zero() {
    for band in bands() {
        let z = band.zero();
        for thin in [false, true] {
            let c = conic::<f64>(0.5, thin);
            // The speed at the end that both poses move.
            let speed = c.ders1(2.0).1.norm();
            for (off, want) in [
                (-30.0, Some(false)),
                (-3.0, None),
                (-0.5, Some(false)),
                (0.0, Some(false)),
                (0.5, Some(false)),
                (3.0, None),
                (30.0, Some(true)),
            ] {
                let far = [5.0, TAU];
                for stop in far {
                    let (a, b) = ((0.0, 2.0), (2.0 - off * z / speed, stop));
                    let (a, b) = (Span::new(&c, a), Span::new(&c, b));
                    for (met, _) in both_ways(&a, &b, band) {
                        assert_eq!(
                            met.as_ref().ok().map(Meetings::shares_a_run),
                            want,
                            "{off} of {z:e}, to {stop}, thin {thin}: {met:?}"
                        );
                    }
                }
            }
        }
    }
}

/// **An arc no longer than the escalation is one meeting on another's
/// inside, in either order**, and a longer one is a run: on a circle of
/// radius `5.28` whose arc stops `6 ε` short of closing, a short arc that
/// starts `13.9 ε` before the stop. Red where a point halfway to a foot is
/// read past the short arc, which refused one of the two orders, and where a
/// length in the gap refuses.
#[test]
fn a_short_arc_inside_another_is_one_meeting_in_either_order() {
    let (z, r) = (band().zero(), 5.28);
    let c = rim(r, 0.0, false);
    let stop = TAU - 6.0 * z / r;
    let a = Span::new(&c, (0.0, stop));
    for (long, run) in [(0.4, false), (3.0, false), (6.8, false), (12.5, true)] {
        let from = stop - (13.9 + long) * z / r;
        let b = Span::new(&c, (from, from + long * z / r));
        for (met, _) in both_ways(&a, &b, band()) {
            let met = met.unwrap_or_else(|r| panic!("{long}: {r:?}"));
            assert_eq!(met.shares_a_run(), run, "{long}: {met:?}");
            assert!(run || met.points.len() == 1, "{long}: {met:?}");
        }
    }
}

/// **A length on an ellipse is metered where it lies**: on the ellipse `1.5`
/// by `0.5` a short arc inside a long one, about the slow vertex and about the
/// fast one, is one meeting short of the escalation and a run past it. Red
/// where either length is metered at the whole curve's least or greatest
/// speed.
#[test]
fn a_short_arc_on_an_ellipse_is_metered_where_it_lies() {
    let c = conic::<f64>(0.5, true);
    let z = band().zero();
    for (at, speed) in [(0.0, 0.5), (0.5 * PI, 1.5)] {
        let long = Span::new(&c, (at - 1.0, at + 1.0));
        for (length, run) in [(6.0, false), (9.0, false), (11.0, true), (20.0, true)] {
            let h = 0.5 * length * z / speed;
            let short = Span::new(&c, (at - h, at + h));
            for (met, _) in both_ways(&long, &short, band()) {
                let met = met.unwrap_or_else(|r| panic!("{length} at {at}: {r:?}"));
                assert_eq!(met.shares_a_run(), run, "{length} at {at}: {met:?}");
            }
        }
    }
}

/// **No run is claimed off one copy alone**: two arcs that stop `0.005` short
/// of a turn between them, one slid so that it stands opposite the other at
/// some members and up to `0.013` past at the rest, where the next copy of it
/// overlaps. The refusal is the length's. Red where the length from above is
/// the named copy's.
#[test]
fn a_run_on_the_next_copy_is_not_read_as_none() {
    over(0.0055, 0.01, |s| {
        let c = conic::<Boxed>(0.5, false);
        let k = Boxed::from_f64;
        let a = Span::new(&c, (k(0.0), k(PI - 0.005)));
        let b = Span::new(&c, (s + k(PI), s + k(TAU)));
        for (met, _) in both_ways(&a, &b, band()) {
            let Err(MeetRefusal {
                fault: MeetFault::Escalated(open),
                ..
            }) = met
            else {
                panic!("{met:?}")
            };
            assert_eq!(open.predicate, Some(EdgePairPose::Overlap.erased()));
        }
    });
}

/// **The one meeting of a short overlap holds all of it**: an arc `6.8 ε`
/// long, near either end of a longer one and in its middle, in both orders.
/// The meeting is one, and every point the two share is short of the band's
/// escalation from it, at `f64` and at every member of a box on the short
/// arc's place. Red where the meeting stands at a point outside the overlap.
#[test]
fn the_one_meeting_of_a_short_overlap_reaches_all_of_it() {
    fn check<T: StoresFoot>(slide: T, from: f64, stop: f64) {
        let (z, r) = (band().zero(), 5.28);
        let long = 6.8 * z / r;
        let k = T::from_f64;
        let c = rim(k(r), 0.0, false);
        let a = Span::new(&c, (k(0.0), k(stop)));
        let b = Span::new(&c, (slide + k(from), slide + k(from + long)));
        for (met, _) in both_ways(&a, &b, band()) {
            let met = met.unwrap_or_else(|r| panic!("from {from}: {r:?}"));
            assert!(!met.shares_a_run(), "from {from}: {met:?}");
            let [one] = met.points[..] else {
                panic!("from {from}: {met:?}")
            };
            for i in 0..=8 {
                let q = c.eval(slide + k(from + long * f64::from(i) / 8.0));
                let room = k(band().escalate()) - (one.point - q).norm();
                let held = geom_core::k_stats::prove(EdgePairPose::Overlap, Margin::of(room));
                assert_eq!(held, Ok(Sign::Positive), "from {from}, {i} of 8");
            }
        }
    }
    let (z, r) = (band().zero(), 5.28);
    let stop = TAU - 6.0 * z / r;
    let off = 13.9 * z / r;
    // How far the arc may slide: near an end, a hundredth of the zero.
    for (from, w) in [
        (off, 0.01 * z),
        (2.0, 1e-7),
        (stop - off - 6.8 * z / r, 0.01 * z),
    ] {
        check::<f64>(0.0, from, stop);
        over(0.0, w, |s| check(s, from, stop));
    }
}

/// **The speeds that meter a length hold all along it**, on a band wide
/// enough that they change along the run: a short arc across the ellipse's
/// flat side, fastest in its middle, is past the escalation and is not read as
/// no run; one across its tip, slowest in its middle, is short of it and is
/// not read as a run. Each length is measured beside, by its chords. Red where
/// the speeds are read at the run's ends.
#[test]
fn a_length_on_an_ellipse_is_bounded_all_along_it() {
    let band = Band::new(0.1, 1.0).unwrap();
    let c = conic::<f64>(0.5, true);
    for (at, h, past) in [(0.5 * PI, 0.3425, true), (0.0, 0.6, false)] {
        let point = |i: u32| c.eval(at - h + 2.0 * h * f64::from(i) / 1000.0);
        let length: f64 = (0..1000).map(|i| (point(i + 1) - point(i)).norm()).sum();
        let ends = 2.0 * h * c.ders1(at + h).1.norm();
        assert_eq!(
            (length > 1.0, ends > 1.0),
            (past, !past),
            "{length}, {ends}"
        );
        let long = Span::new(&c, (at - 1.5, at + 1.5));
        let short = Span::new(&c, (at - h, at + h));
        for (met, log) in both_ways(&long, &short, band) {
            let run = met.as_ref().ok().map(Meetings::shares_a_run);
            assert_ne!(run, Some(!past), "{length} long at {at}: {met:?}");
            // The length itself says nothing false either: a pair that it
            // reads as no run can still be refused on its ends.
            let false_of_it = if past { Sign::Zero } else { Sign::Positive };
            let said = (EdgePairPose::RunsAlong.erased(), false_of_it);
            assert!(!log.0.contains(&said), "{length} long at {at}: {log:?}");
        }
    }
}

/// **Arcs whose length lies in the band from below and past it from above
/// refuse, and not finally**
/// (`geom_core::Indeterminate::terminal_sliver`): the pose above over
/// intervals, each a point. Red where the refusal is the lower bound's own.
#[test]
fn arcs_whose_length_straddles_the_escalation_are_not_refused_finally() {
    let band = Band::new(0.1, 1.0).unwrap();
    let c = conic::<Interval>(0.5, true);
    let k = |x: f64| Interval::from_bounds(x, x);
    let (at, h) = (0.5 * PI, 0.3425);
    let long = Span::new(&c, (k(at - 1.5), k(at + 1.5)));
    let short = Span::new(&c, (k(at - h), k(at + h)));
    for (p, q) in [(&long, &short), (&short, &long)] {
        let bracket = geom_core::k_stats::Bracket::open();
        let fault = meet(p, q, band).unwrap_err().fault;
        let log = bracket.finish().escalations;
        let logged = log.last().expect("a refusal is on the log");
        assert!(!logged.source.terminal_sliver, "{logged:?}");
        let MeetFault::Escalated(open) = fault else {
            panic!("{fault:?}")
        };
        assert_eq!(open.predicate, Some(EdgePairPose::Overlap.erased()));
        assert!(!open.terminal_sliver, "{open:?}");
    }
}

/// **Two arcs that cross each other's plane leave nothing open.** Half a
/// meridian of a unit ball runs into the ball's rim at its end. Each circle
/// reaches a metre to either side of the other's plane, two decided ends, so
/// "is it all on one side" is answered, and with no. Red where the two ends
/// are recorded as a straddle of the band. Over an enclosure, red too where
/// the window about the crossing keeps the readings that a halved piece
/// settled, or says that it does not hold. It is one way's own record that
/// is read, since the pair's says only where they meet.
#[test]
fn arcs_across_each_others_plane_leave_nothing_open() {
    fn hold<T: StoresFoot>(lane: &str) {
        let k = T::from_f64;
        let v = |x: f64, y: f64, z: f64| Vec3::new(k(x), k(y), k(z));
        let unit = || Size::fixture(k(1.0));
        let at = Point3::new(k(0.0), k(0.0), k(0.0));
        let rim = Curve3::circle(at, v(0.0, 0.0, 1.0), unit(), v(1.0, 0.0, 0.0));
        let meridian = Curve3::circle(at, v(0.0, -1.0, 0.0), unit(), v(1.0, 0.0, 0.0));
        let whole = Span::new(&rim, (k(0.0), k(TAU)));
        let quarter = Span::new(&meridian, (k(0.0), k(PI / 2.0)));
        for (what, a, b) in [
            ("rim first", &whole, &quarter),
            ("rim last", &quarter, &whole),
        ] {
            let bracket = geom_core::k_stats::Bracket::open();
            let met =
                by_the_picks_way(a, b, band()).unwrap_or_else(|e| panic!("{what}, {lane}: {e:?}"));
            let record = bracket.finish();
            let open = record.escalations;
            let held: Vec<_> = (record.verdicts.iter())
                .filter(|v| v.predicate == PairWindowRead::HoldsOnly.erased())
                .map(|v| v.sign)
                .collect();
            assert!(!held.is_empty(), "{what}, {lane}: the window is asked");
            assert!(
                held.iter().all(|&sign| sign == Sign::Positive),
                "{what}, {lane}: it holds nothing but the found end: {held:?}"
            );
            assert!(met.shared.is_none(), "{what}, {lane}: no run");
            assert!(!met.points.is_empty(), "{what}, {lane}: they meet");
            assert!(open.is_empty(), "{what}, {lane}: {open:?}");
        }
    }
    hold::<f64>("f64");
    hold::<Interval>("Interval");
}

/// **A length is read where it is, on two carriers that are one only within
/// the band.** The second arc's centre stands `δ` along the first ellipse's
/// minor axis, and the two arcs come to one place, the fast vertex or an
/// oblique one, where they stop `apart` bands from each other. The run is
/// there past the escalation, and not where the ends stand apart, in both
/// orders. Red where the length is read off the second's middle, whose angle
/// `δ` moves by `δ/b` at the slow vertex and by the metre of the fast one, and
/// where an end's place is its azimuth, which at an oblique place is off by
/// several `δ`.
#[test]
fn a_length_is_read_where_it_is_on_carriers_apart_within_the_band() {
    for band in bands() {
        let z = band.zero();
        for (long, short) in [(1.0, 1.0), (15.0, 0.5)] {
            for (at, off) in [0.5 * PI, 2.0]
                .into_iter()
                .flat_map(|at| [-0.9, 0.0, 0.9].map(|off| (at, off)))
            {
                let on = |y: f64| ellipse_at(y, (long, short));
                let (one, other) = (on(0.0), on(off * z));
                let speed = one.ders1(at).1.norm();
                for (apart, want) in [(15.0, false), (40.0, false), (-25.0, true), (-40.0, true)] {
                    let gap = apart * z / speed;
                    for stop in [at + PI - gap, at + 1.0] {
                        let a = Span::new(&one, (at - 2.5, at));
                        let b = Span::new(&other, (at + gap, stop));
                        for (met, _) in both_ways(&a, &b, band) {
                            assert_eq!(
                                met.as_ref().ok().map(Meetings::shares_a_run),
                                Some(want),
                                "{long} by {short} at {at}, {off} off, {apart} of {z:e} \
                                 apart, to {stop}: {met:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// **An arc on the whole of another's curve is metered on its own carrier**:
/// the second names the ellipse by its minor axis first, so its slow vertex is
/// a quarter turn along. An arc there is a run past the escalation and none
/// short of it. The length is one way's own reading, and is on its record.
/// Red where its parameters are metered on the first's carrier,
/// thirty times as fast there.
#[test]
fn an_arc_on_a_whole_ellipse_is_metered_on_its_own_carrier() {
    let (up, along) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 0.0));
    let frame = geom::Frame::new(Point3::new(0.0, 0.0, 0.0), up, along);
    let sizes = [0.5, 15.0].map(Size::fixture);
    let named_across = Curve3::Ellipse(geom::Ellipse::new(frame, sizes[0], sizes[1]));
    let whole = ellipse_at(0.0, (15.0, 0.5));
    for band in bands() {
        let whole = Span::new(&whole, (0.0, TAU)).endless();
        for (length, run) in [(3.0, false), (12.5, true)] {
            let half = length * band.zero();
            let arc = Span::new(&named_across, (0.5 * PI - half, 0.5 * PI + half));
            for (met, log) in read_both_ways(by_the_picks_way, &whole, &arc, band) {
                let sign = if run { Sign::Positive } else { Sign::Zero };
                let own = (EdgePairPose::RunsAlong.erased(), sign);
                assert!(log.0.contains(&own), "{length}: {met:?}, {log:?}");
            }
        }
    }
}

/// The ellipse `long` by `short`, or the circle, its centre at `y`: slow at 0
/// and fast at a quarter turn.
fn ellipse_at(y: f64, (long, short): (f64, f64)) -> Curve3<f64> {
    let (up, along) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    let (at, sizes) = (Point3::new(0.0, y, 0.0), [long, short].map(Size::fixture));
    if long > short {
        let frame = geom::Frame::new(at, up, along);
        Curve3::Ellipse(geom::Ellipse::new(frame, sizes[0], sizes[1]))
    } else {
        Curve3::circle(at, up, sizes[0], along)
    }
}

/// Whether the quarter from the slow vertex to the fast one and the rest of
/// the ellipse share a run, the two overlapping by `slow` bands at the one and
/// by `fast` at the other, in both orders.
fn overlapping_twice(
    (long, short): (f64, f64),
    (slow, fast): (f64, f64),
    band: Band,
) -> [Option<bool>; 2] {
    let (c, z) = (ellipse_at(0.0, (long, short)), band.zero());
    let a = Span::new(&c, (0.0, 0.5 * PI));
    let b = Span::new(&c, (0.5 * PI - fast * z / long, TAU + slow * z / short));
    both_ways(&a, &b, band).map(|(met, _)| met.ok().map(|met| met.shares_a_run()))
}

/// **Each of two overlaps is metered where it lies, and one past the
/// escalation is a run whatever the other is**: the overlap at the slow vertex
/// is the longer of the two by its parameter, and the one at the fast vertex
/// by its length. Red where the run is asked of the longer by parameter alone.
#[test]
fn each_of_two_overlaps_is_metered_where_it_lies() {
    for band in bands() {
        for (sizes, at) in [
            ((1.5, 0.5), (9.0, 25.0)),
            ((15.0, 0.5), (0.9, 25.0)),
            ((10.0, 1.0), (9.0, 80.0)),
            ((1.5, 0.5), (25.0, 9.0)),
        ] {
            let met = overlapping_twice(sizes, at, band);
            assert_eq!(met, [Some(true); 2], "{sizes:?}, {at:?}, {band:?}");
        }
    }
}

/// **A short arc beside the gap of one that nearly closes, at an ellipse's
/// slow vertex, is metered there on whichever copy it lies**: `3 ε` is one
/// meeting, and `12.5 ε` a run, on either side of the gap. Red where a copy is
/// metered at the curve's greatest speed, which is thirty times the one there.
#[test]
fn a_short_arc_beside_a_gap_is_metered_where_it_lies() {
    for band in bands() {
        let (c, z) = (ellipse_at(0.0, (15.0, 0.5)), 2.0 * band.zero());
        let long = Span::new(&c, (0.0, TAU - 6.0 * z));
        for (length, run) in [(3.0, false), (6.8, false), (12.5, true)] {
            for from in [TAU - (19.9 + length) * z, 13.9 * z] {
                let short = Span::new(&c, (from, from + length * z));
                for (met, _) in both_ways(&long, &short, band) {
                    let met = met.unwrap_or_else(|r| panic!("{length} at {from}: {r:?}"));
                    assert_eq!(met.shares_a_run(), run, "{length} at {from}: {met:?}");
                }
            }
        }
    }
}

/// **A joint's own gap is no part of the overlap across the turn from it**:
/// the ends stand `0.9` bands apart at the slow vertex, which is one meeting,
/// and overlap past the escalation at the fast one. Red where that length is
/// what the two widths make past a turn, which takes the gap off at the fast
/// vertex's speed.
#[test]
fn a_joints_gap_is_not_taken_off_the_overlap_across_from_it() {
    for band in bands() {
        for (sizes, fast) in [
            ((15.0, 0.5), 25.0),
            ((15.0, 0.5), 36.0),
            ((10.0, 1.0), 12.0),
        ] {
            let met = overlapping_twice(sizes, (-0.9, fast), band);
            assert_eq!(met, [Some(true); 2], "{sizes:?}, {fast}, {band:?}");
        }
    }
}

/// A pair on two circles of radius `0.5`, one `0.6 ε` off the other's centre:
/// the two arcs by the first's angles, and what the parameter `s` moves, the
/// second along the first or the whole pair about its axis.
#[derive(Clone, Copy, Debug)]
struct Moved {
    a: (f64, f64),
    b: (f64, f64),
    turned: bool,
    down: bool,
}

impl Moved {
    fn meet<T: StoresFoot>(&self, s: T, band: Band) -> [Met<T>; 2] {
        let (k, zero) = (T::from_f64, T::zero());
        let (turn, slide) = if self.turned { (s, zero) } else { (zero, s) };
        let (sin, cos) = turn.sin_cos();
        let circle = |y: f64, down: bool| {
            Curve3::circle(
                Point3::new(zero, k(y), zero),
                Vec3::new(zero, zero, k(if down { -1.0 } else { 1.0 })),
                Size::fixture(k(0.5)),
                Vec3::new(cos, sin, zero),
            )
        };
        let (c, d) = (circle(0.0, false), circle(0.6 * band.zero(), self.down));
        let (from, to) = (k(self.b.0) + slide, k(self.b.1) + slide);
        let own = if self.down {
            (zero - to, zero - from)
        } else {
            (from, to)
        };
        let (a, b) = (
            Span::new(&c, (k(self.a.0), k(self.a.1))),
            Span::new(&d, own),
        );
        both_ways(&a, &b, band).map(|(met, _)| met)
    }

    /// The middle of each stretch the arcs share at `s`, on each one's own
    /// parameter.
    fn middles(&self, s: f64) -> Vec<(f64, f64)> {
        let slide = if self.turned { 0.0 } else { s };
        [-TAU, 0.0, TAU]
            .into_iter()
            .filter_map(|turn| {
                let lo = self.a.0.max(self.b.0 + slide + turn);
                let hi = self.a.1.min(self.b.1 + slide + turn);
                let (at, sign) = (0.5 * (lo + hi), if self.down { -1.0 } else { 1.0 });
                (hi > lo).then_some((at, sign * (at - turn)))
            })
            .collect()
    }
}

/// What a box says of a pair.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Said {
    Refuses,
    NoRun,
    /// A run, and its point's parameter on the pair's first and second arc,
    /// each from below and above.
    Run([(f64, f64); 2]),
}

impl Said {
    fn of<T: StoresFoot>(met: &Met<T>, ends: impl Fn(T) -> (f64, f64)) -> Self {
        let Ok(met) = met else { return Self::Refuses };
        let inside = met.points.iter().find_map(|m| match (m.on_a, m.on_b) {
            (Hit::On { t: one, .. }, Hit::On { t: two, .. }) => Some([ends(one), ends(two)]),
            _ => None,
        });
        assert_eq!(inside.is_some(), met.shares_a_run(), "a run has its point");
        inside.map_or(Self::NoRun, Self::Run)
    }

    /// What [`both_ways`] says, each on the first order's arcs.
    fn both<T: StoresFoot>([ab, ba]: [Met<T>; 2], ends: impl Fn(T) -> (f64, f64)) -> [Self; 2] {
        let turned = match Self::of(&ba, &ends) {
            Self::Run([one, two]) => Self::Run([two, one]),
            said => said,
        };
        [Self::of(&ab, &ends), turned]
    }

    fn is_run(self) -> bool {
        matches!(self, Self::Run(_))
    }
}

/// What `pose` answers over `at ± w`, over `Sym` or `Interval`.
fn boxed(pose: &Moved, (at, w): (f64, f64), sym: bool) -> [Said; 2] {
    use geom_core::test_support::RawEnds as _;
    if sym {
        over(at, w, |s| {
            Said::both(pose.meet(s, band()), |t| {
                let t = t.ends().unwrap();
                (t.lo(), t.hi())
            })
        })
    } else {
        let s = Interval::from_bounds(at - w, at + w);
        Said::both(pose.meet(s, band()), |t| (t.lo(), t.hi()))
    }
}

/// **A wide box names no run that no member has.** Two arcs that stand apart
/// at both ends, the pair turned by `± 0.3`: the second's far end is then read
/// round the whole turn, and which copy a member has is not one for the box.
/// The whole box refuses, no half of it says a run, and at `± 0.1` the forms
/// answer none. The second pose meets end to end, slid by `± 0.5`. Red where
/// an end is named by [`geom_core::period::Period::near`].
#[test]
fn a_wide_box_names_no_run_that_no_member_has() {
    let apart = Moved {
        a: (-0.5, 1.0),
        b: (1.5, 5.7),
        turned: true,
        down: false,
    };
    let joined = Moved {
        a: (-0.5, 3.8639),
        b: (3.8639, 5.7852),
        turned: false,
        ..apart
    };
    for down in [false, true] {
        let apart = Moved { down, ..apart };
        for s in [-0.3, -0.1, 0.0, 0.2, 0.3] {
            let member = apart.meet(s, band()).map(|m| m.unwrap().shares_a_run());
            assert_eq!(member, [false; 2], "{s}");
        }
        for sym in [false, true] {
            let whole = boxed(&apart, (0.0, 0.3), sym);
            assert_eq!(whole, [Said::Refuses; 2], "sym {sym}");
            for half in [-0.15, 0.15] {
                let said = boxed(&apart, (half, 0.15), sym);
                assert!(
                    !said.iter().any(|s| s.is_run()),
                    "{half}, sym {sym}: {said:?}"
                );
            }
            let joined = Moved { down, ..joined };
            let whole = boxed(&joined, (0.0, 0.5), sym);
            assert_eq!(whole, [Said::Refuses; 2], "sym {sym}");
        }
        assert_eq!(boxed(&apart, (0.0, 0.1), true), [Said::NoRun; 2]);
    }
}

/// **Two arcs whose middles stand exactly half a turn apart are read alike at
/// a point and over a box**: over a half circle, one that stands apart at both
/// its ends is none, one that overlaps at both a run. The second's middle has
/// two copies equally near the first's there, and either serves. Red where it
/// is named about the first's middle on one turn, which over the box is half a
/// turn to either side.
#[test]
fn arcs_with_opposite_middles_are_read_alike_over_a_box() {
    for (by, run) in [(0.1, false), (-0.1, true)] {
        for down in [false, true] {
            for from in [0.0, 1.0] {
                let pose = Moved {
                    a: (from, from + PI),
                    b: (from + PI + by, from + TAU - by),
                    turned: false,
                    down,
                };
                for band in bands() {
                    for s in [-1e-3, 0.0, 1e-3] {
                        let met = pose.meet(s, band).map(|m| m.unwrap().shares_a_run());
                        assert_eq!(met, [run; 2], "{pose:?} at {s}");
                    }
                }
                for sym in [false, true] {
                    let said = boxed(&pose, (0.0, 1e-3), sym);
                    let right = |s: Said| s != Said::Refuses && s.is_run() == run;
                    assert!(said.into_iter().all(right), "{pose:?}, sym {sym}: {said:?}");
                }
            }
        }
    }
}

/// **What a wide box says of two arcs is every member's answer, and the run
/// it names is at every member's own place on both**: arcs drawn round the
/// circle, the second slid or the pair turned by `± 0.1` to `± 0.7`, or by a
/// hundredth of that, over intervals and over forms. Red where an end's copy
/// is `near`'s, and where the place on the other arc is a chosen one or is
/// named twice.
///
/// That a box answers at all is no claim of this search:
/// [`arcs_with_opposite_middles_are_read_alike_over_a_box`] holds a run and
/// none over each scalar.
#[test]
fn what_a_wide_box_says_is_every_members_answer() {
    let mut rng = fuzz::start("what_a_wide_box_says_is_every_members_answer");
    for draw in 0..fuzz::scaled(600) {
        let sym = draw % 6 == 0;
        let a0 = [0.0, -0.5, 0.3, 0.5 * PI][rng.below(4)];
        let a1 = a0 + rng.range(0.3, 6.1);
        let gap = [1e-3, 0.05, 0.3, -0.05, -0.4, 1.0];
        let (g, h) = (gap[rng.below(6)], gap[rng.below(6)]);
        let b = (a1 + g, a0 + TAU - h);
        if b.1 - b.0 < 0.1 || b.1 - b.0 > 6.2 {
            continue;
        }
        let pose = Moved {
            a: (a0, a1),
            b,
            turned: rng.below(2) == 0,
            down: rng.below(2) == 0,
        };
        let w = rng.range(0.1, 0.7) * if rng.below(2) == 0 { 1.0 } else { 0.01 };
        for said in boxed(&pose, (0.0, w), sym) {
            if said == Said::Refuses {
                continue;
            }
            for i in -4..=4 {
                let s = w * f64::from(i) / 4.0;
                let why = || {
                    format!(
                        "{pose:?} ± {w}, sym {sym}, at {s}: {said:?}; {}",
                        fuzz::replay()
                    )
                };
                for member in pose.meet(s, band()) {
                    let member = member.unwrap_or_else(|r| panic!("{}: {r:?}", why()));
                    assert_eq!(member.shares_a_run(), said.is_run(), "{}", why());
                }
                let Said::Run([on_a, on_b]) = said else {
                    continue;
                };
                let holds = |(lo, hi): (f64, f64), t: f64| lo - 1e-8 < t && t < hi + 1e-8;
                let middles = pose.middles(s);
                let held = middles
                    .iter()
                    .any(|&(ta, tb)| holds(on_a, ta) && holds(on_b, tb));
                assert!(held, "{}: none of {middles:?}", why());
            }
        }
    }
}
