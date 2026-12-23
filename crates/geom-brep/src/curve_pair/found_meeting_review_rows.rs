//! **The second review's rows on PR 9951** (never merged from here): what
//! the unit's own rows leave unpinned, and one that is red on the head.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{Circle, Curve3, Ellipse, Frame, StoresFoot};
use geom_core::k_stats::Bracket;
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Interval, ParamSymbol, Point3, Real, Sign, Size, Sym, SymBudget, SymRules, UnitVec3, Vec3,
};

use super::{Span, meet};

type Boxed = Sym<Interval>;

const Z: f64 = 1e-9;
const E: f64 = 1e-8;
const TAU: f64 = core::f64::consts::TAU;

fn band() -> Band {
    Band::new(Z, E).unwrap()
}

/// The ellipse about the origin in `z = 0`, `a` along `x`; a circle where
/// `a` is `b`.
fn conic<T: Real>(a: f64, b: f64) -> Curve3<T> {
    let (o, i) = (T::zero(), T::one());
    let at = Frame::new(Point3::new(o, o, o), Vec3::new(o, o, i), Vec3::new(i, o, o));
    let size = |x| Size::fixture(T::from_f64(x));
    if a.total_cmp(&b).is_eq() {
        Curve3::Circle(Circle::new(at, size(a)))
    } else {
        Curve3::Ellipse(Ellipse::new(at, size(a), size(b)))
    }
}

/// The line through `(at, 0)`, `turn` off the tangent there in the plane,
/// its direction's cosine with the plane's axis `nu`.
fn line<T: Real>(at: f64, turn: f64, nu: T) -> Curve3<T> {
    let k = T::from_f64;
    let flat = (k(1.0) - nu * nu).sqrt();
    let dir = Vec3::new(k(-turn.sin()) * flat, k(turn.cos()) * flat, nu);
    Curve3::line(Point3::new(k(at), k(0.0), k(0.0)), UnitVec3::squared(dir))
}

fn over_a_box<R>(lo: f64, hi: f64, f: impl FnOnce(Boxed) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), || {
        let p = Interval::from_bounds(lo, hi);
        f(Sym::param_over(ParamSymbol::new(1), p, lo, hi))
    })
    .0
}

type Read = (Option<usize>, Vec<(&'static str, Sign)>, usize);

/// The meetings read, the verdicts left and how many escalations.
fn read<T: StoresFoot>(c: &Curve3<T>, arc: (T, T), l: &Curve3<T>, run: (T, T)) -> Read {
    let bracket = Bracket::open();
    let met = meet(&Span::new(c, arc), &Span::new(l, run), band());
    let log = bracket.finish();
    (
        met.ok().map(|m| m.points.len()),
        log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        log.escalations.len(),
    )
}

fn holds(read: &Read, row: &str, sign: Sign) -> bool {
    read.1.iter().any(|&(p, s)| p == row && s == sign)
}

/// **RED on the head: the box's run and the `f64` run part at the
/// crossing's threshold.** The slope is boxed by a hundredth about a
/// slope the reading is just true at. The `f64` run answers by
/// `curve_pair_pose_found_one`; the box straddles it and polishes; both
/// find the one meeting with nothing left undecided, and their records
/// differ. With the first reading switched off the two records are equal.
#[test]
fn both_runs_leave_one_record_beside_the_crossings_threshold() {
    let nu = 1.005 * (4.0 * E / 0.5_f64).cbrt();
    let witness = read(
        &conic(0.5, 0.5),
        (0.0, 1.5),
        &line(0.5, 0.0, nu),
        (0.0, 0.5),
    );
    let boxed = over_a_box(0.99 * nu, 1.01 * nu, |nu| {
        let k = Boxed::from_f64;
        let arc = (k(0.0), k(1.5));
        read(&conic(0.5, 0.5), arc, &line(0.5, 0.0, nu), (k(0.0), k(0.5)))
    });
    assert_eq!((witness.0, witness.2), (Some(1), 0), "the witness answers");
    assert_eq!((boxed.0, boxed.2), (Some(1), 0), "and so does the box");
    assert_eq!(boxed.1, witness.1, "one record");
}

/// **The crossing's bound counts the first `e`**: a line square to the
/// plane of a circle a few escalations across, at either side of
/// `r/2 = 3e`. Red where the bound is `2e/|ν|` alone.
#[test]
fn a_crossing_counts_the_escalation_beside_its_run() {
    let one = |r: f64| {
        let got = read(&conic(r, r), (0.0, 1.5), &line(r, 0.0, 1.0), (0.0, 1.0));
        holds(&got, "curve_pair_pose_found_one", Sign::Positive)
    };
    assert!(one(7.0 * E), "wider");
    assert!(!one(5.0 * E), "tighter");
}

/// **The run is read by the greatest speed over the residual's swing**, not
/// by the slope alone: at a flat vertex of an ellipse the two are `20`
/// apart. On a circle they are equal, so no circle's row can tell.
#[test]
fn a_found_run_counts_an_ellipses_speed_over_its_swing() {
    let (near, far) = (0.1_f64, 2.0_f64);
    let zero = |run: f64| {
        // The angle turns `far/near` faster than the line does there.
        let turn = run * near / (core::f64::consts::PI * far * far);
        let l = line(near, turn, 0.0);
        let got = read(&conic(near, far), (0.0, 1.5), &l, (0.0, 1.0));
        holds(&got, "curve_pair_pose_found_run", Sign::Zero)
    };
    assert!(zero(0.7 * Z), "inside the zero");
    assert!(!zero(1.4 * Z), "past it");
}

/// **An end held undecided leaves the list short.** The unit's ellipse come
/// round to a boxed gap, run the other way, so the moving end is read
/// first, reads neither on nor off, and is held; no ring is open, and
/// `finish` would then let the found end's open ring hide it. Red where a
/// list is called whole with an end held.
#[test]
fn an_end_held_undecided_leaves_the_list_short() {
    let (a, b, nu) = (27.78576550413983, 0.2882194814065944, 0.0256_f64);
    let (lo, hi) = (0.9 * E / b, 3.0 * E / b);
    let at = |gap: f64| {
        let arc = (gap - TAU, 0.0);
        read(&conic(a, b), arc, &line(a, 0.0, nu), (-0.08, 0.08)).0
    };
    assert_eq!((at(lo), at(hi)), (Some(1), Some(2)), "the members part");
    let boxed = over_a_box(lo, hi, |gap| {
        let k = Boxed::from_f64;
        let arc = (gap - k(TAU), k(0.0));
        let l = line(a, 0.0, k(nu));
        read(&conic(a, b), arc, &l, (k(-0.08), k(0.08)))
    });
    assert_eq!(boxed.0, None, "refused over the box: {boxed:?}");
}
