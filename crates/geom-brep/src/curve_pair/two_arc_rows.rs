//! Two spans of one circle ([`meet`]), read over a symbolic box and against
//! the arcs' own overlap.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{Curve3, StoresFoot};
use geom_core::sym::{ParamSymbol, with_session_retry};
use geom_core::{Band, Interval, Point3, Sign, Size, Sym, SymBudget, SymRetry, SymRules, Vec3};
use test_utils::fuzz;

use super::either_way_rows::by_the_picks_way;
use super::{Meetings, PairWindowRead, Span, meet};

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

/// **Two lanes that part leave an escalation to refine on.** Two arcs of one
/// rim share a vertex, the rim's radius over `0.5 ± w` m. The vertex's own
/// reading is an identity and decides at every width, but the foot's chord to
/// the end is none: at `f64` it reads zero, and over the box its place is
/// undecided from about 7 µm. The box answers and logs as `f64` does, or
/// leaves an escalation, which bisects the leaf where a silent parting would
/// refuse it. Red where a foot's place is a step on the log with its
/// escalation superseded.
#[test]
fn a_foot_a_box_leaves_undecided_never_parts_the_lanes_in_silence() {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let mut silent = Vec::new();
    let (a, b) = ((-1.0, 1.0), (-2.0, -1.0));
    let point = read::<f64>(0.5, a, b);
    let (mut alike, mut left) = (0, 0);
    for i in 0..48 {
        let w = 1e-7 * 10f64.powf(0.1 * f64::from(i));
        let (lo, hi) = (0.5 - w, 0.5 + w);
        let over = || {
            let r = Interval::from_bounds(lo, hi);
            read::<Sym<Interval>>(Sym::param_over(ParamSymbol::new(1), r, lo, hi), a, b)
        };
        let over = with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), over).0;
        let same = (&over.0, &over.1) == (&point.0, &point.1);
        alike += usize::from(same && !over.2);
        left += usize::from(over.2);
        if !same && !over.2 {
            silent.push(format!("{w:e} m each way"));
        }
    }
    assert!(
        alike > 0 && left > 0,
        "{alike} alike, {left} left undecided"
    );
    assert!(silent.is_empty(), "parted in silence: {silent:#?}");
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
/// each other, or an overlap too short to be read inside, are left out. Red
/// where no witness is taken from a foot.
#[test]
fn two_arcs_of_one_circle_are_a_run_where_they_overlap() {
    let mut rng = fuzz::start("two_arcs_of_one_circle_are_a_run_where_they_overlap");
    let edge = 2.3 * band().escalate();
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
