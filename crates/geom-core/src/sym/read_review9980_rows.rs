//! REVIEW 9980 (reviewer one) probes of `Sym::door_ends`. Reports, not
//! gates: each prints what it measured; the asserts are the facts the
//! review cites.

use super::super::super::Sym;
use super::{S, bound, brackets, eval, members, program, session};
use crate::real::{Bounds as _, CertifiedEnclosure as _, Real};
use crate::spline::SpanLocate as _;
use crate::Interval;

fn lit(x: f64) -> S {
    S::from_f64(x)
}

/// G1: a root the door shows defined at every member (the real radicand
/// is 0) is NaN at f64 members whose rounded radicand is negative.
#[test]
fn g1_a_root_certified_by_the_door_is_nan_at_f64_members() {
    let (own_valid, ends, poison, lifted) = session(|| {
        let x = bound("g1", 0.0, 1.0);
        let r = ((x + lit(0.5)) - x - lit(0.5)).sqrt();
        (
            r.value().is_certified(),
            r.ends().map(crate::Ends::pair),
            r.is_poison(),
            r.bracket_read().is_certified(),
        )
    });
    let mut nan = 0;
    let mut first = None;
    for k in 0..=1000 {
        let x = f64::from(k) / 1000.0;
        let at = ((x + 0.5) - x - 0.5_f64).sqrt();
        if at.is_nan() {
            nan += 1;
            first.get_or_insert(x);
        }
    }
    println!("G1 own valid {own_valid}, ends {ends:?}, poison {poison}, lifted certified {lifted}; f64 members NaN {nan}/1001, first {first:?}");
    assert!(!own_valid && ends == Some((0.0, 0.0)) && !poison && lifted);
    assert!(nan > 0, "some f64 member is NaN under certified ends");
}

/// G1b: same with a tangency-shaped radicand, r^2 - d^2 with d computed
/// twice through the parameter.
#[test]
fn g1b_a_tangent_radicand() {
    let out = session(|| {
        let x = bound("g1b", 0.0, 1.0);
        let d = (x + lit(1.0)) - x;
        let r = (lit(1.0) - d * d).sqrt();
        (r.value().is_certified(), r.ends().map(crate::Ends::pair), r.is_poison())
    });
    let mut nan = 0;
    for k in 0..=100_000 {
        let x = f64::from(k) / 100_000.0;
        let d = (x + 1.0) - x;
        if (1.0 - d * d).sqrt().is_nan() {
            nan += 1;
        }
    }
    println!("G1b {out:?}; f64 members NaN {nan}/100001");
}

/// G2: over random programs, the values the door upgrades (number
/// invalid, ends certified): how many members are NaN at f64, and how
/// many do not certify at a point `Interval`.
#[test]
fn g2_upgraded_values_at_their_members() {
    let mut rng = super::Rng(0x9980_0001);
    let (mut upgraded, mut members_n, mut f64_nan, mut point_unc, mut outside) = (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut shown = 0;
    for it in 0..12_000u64 {
        let np = 1 + rng.below(4);
        let prog = program(&mut rng, np, false);
        let br = brackets(&mut rng, np);
        let ms = members(&mut rng, &br);
        let (own, ends) = session(|| {
            let p: Vec<S> = br.iter().enumerate().map(|(i, &(lo, hi))| bound(&format!("g2{i}"), lo, hi)).collect();
            let v = eval(&prog, &p, &|a, b| a.hull(b));
            (v.value(), v.ends().map(crate::Ends::pair))
        });
        let Some((lo, hi)) = ends else { continue };
        if own.is_certified() {
            continue;
        }
        upgraded += 1;
        for m in &ms {
            members_n += 1;
            let at: f64 = eval(&prog, m, &|a: f64, b: f64| a.min(b));
            let pt: Vec<Interval> = m.iter().map(|&x| Interval::from_f64(x)).collect();
            let p = eval(&prog, &pt, &|a, b| a.enclosure_hull(b));
            let bad_f = at.is_nan();
            let bad_p = !p.is_certified();
            f64_nan += u64::from(bad_f);
            point_unc += u64::from(bad_p);
            let out = !bad_f && (at < lo - 1e-9 * (1.0 + lo.abs()) || at > hi + 1e-9 * (1.0 + hi.abs()));
            outside += u64::from(out);
            if (bad_f || out) && shown < 6 {
                shown += 1;
                println!("G2 it {it}: {prog:?} over {br:?} at {m:?}: f64 {at:e}, point {p:?}, ends [{lo:e}, {hi:e}], own {own:?}");
            }
        }
    }
    println!("G2 upgraded {upgraded}, members {members_n}, f64 NaN {f64_nan}, point uncertified {point_unc}, f64 outside ends (1e-9 slack) {outside}");
}

/// G3: two parameters over one bracket are "the same number".
#[test]
fn g3_two_parameters_over_one_bracket_are_one_number() {
    let (same, same_structure, bits_equal) = session(|| {
        let x = bound("g3x", 1.0, 2.0);
        let y = bound("g3y", 1.0, 2.0);
        (
            x.same_number(y),
            x.same_structure(y),
            x.ends().map(crate::Ends::pair) == y.ends().map(crate::Ends::pair),
        )
    });
    println!("G3 same_number {same}, same_structure {same_structure}, equal ends {bits_equal}");
    assert!(same && bits_equal, "x and y, two reals, read as one number");
}

/// G5: a value made of a parameter minted before the session, read after
/// the session brackets that parameter narrower: the door meets the two
/// families (the in-session twin of this is guarded by `bare`).
#[test]
fn g5_a_parameter_minted_before_its_session() {
    let name = crate::ParamSymbol::new(test_utils::symbol_id("g5"));
    let x0: S = Sym::param(name, Interval::from_bounds(0.0, 1.0));
    let outside = session(|| {
        let _x = Sym::param_over(name, Interval::from_bounds(0.4, 0.6), 0.4, 0.6);
        (x0 - x0 * lit(0.5)).ends().map(crate::Ends::pair)
    });
    let inside = session(|| {
        let x0: S = Sym::param(name, Interval::from_bounds(0.0, 1.0));
        let _x = Sym::param_over(name, Interval::from_bounds(0.4, 0.6), 0.4, 0.6);
        (x0 - x0 * lit(0.5)).ends().map(crate::Ends::pair)
    });
    println!("G5 minted before the session {outside:?}; minted bare inside {inside:?}");
}

/// G6: cost. A chain of `n` nodes over `np` moving parameters; the ends
/// of every node, against the number's own ends (door shut by rule).
#[test]
fn g6_cost_of_ends_over_many_axes() {
    for &(n, np) in &[(20_000usize, 1usize), (20_000, 16), (20_000, 64), (20_000, 256)] {
        let run = |door: bool| {
            let mut rules = super::SymRules::shipped();
            rules.read_door = door;
            let budget = super::SymBudget { max_terms: 4096, max_degree: 128 };
            let t = std::time::Instant::now();
            let (acc, _) = super::with_session_rules(budget, rules, || {
                let p: Vec<S> = (0..np).map(|i| bound(&format!("g6_{i}"), 1.0, 2.0)).collect();
                let mut v = p[0];
                let mut acc = 0.0;
                let built = std::time::Instant::now();
                for k in 0..n {
                    v = v * lit(0.999) + p[k % np] * lit(0.001);
                    acc += v.ends().map_or(0.0, |e| e.hi());
                }
                let _ = built;
                acc
            });
            (t.elapsed(), acc)
        };
        let (off, _) = run(false);
        let (on, _) = run(true);
        println!("G6 n {n} np {np}: door shut {off:?}, door open {on:?}, ratio {:.1}", on.as_secs_f64() / off.as_secs_f64());
    }
    // Many brackets recorded in turn, each followed by one read of the tip.
    for &b in &[25usize, 50, 100] {
        let t = std::time::Instant::now();
        session(|| {
            let mut v = bound("g6b_seed", 1.0, 2.0);
            for k in 0..2000 {
                v = v * lit(0.999) + lit(0.001 * k as f64);
            }
            let mut acc = 0.0;
            for i in 0..b {
                let q = bound(&format!("g6b_{i}"), 1.0, 2.0);
                acc += (v + q).ends().map_or(0.0, |e| e.hi());
            }
            acc
        });
        println!("G6b chain 2000, {b} brackets in turn each followed by a read: {:?}", t.elapsed());
    }
}

/// G7: ops at the edge of their domains under a number that refuses.
#[test]
fn g7_domain_edges() {
    session(|| {
        let x = bound("g7", 0.0, 1.0);
        let half = (x + lit(0.5)) - x; // real 1/2, number [-1/2, 3/2]
        let one = half + half; // real 1, number [-1, 3]
        let zero = half - lit(0.5); // real 0, number [-1, 1]
        let show = |name: &str, v: S| {
            println!(
                "G7 {name}: own {:?} certified {}, ends {:?}, poison {}, bounded {}",
                v.value(),
                v.value().is_certified(),
                v.ends().map(crate::Ends::pair),
                v.is_poison(),
                v.is_bounded()
            );
        };
        show("asin(one)", one.asin());
        show("acos(one)", one.acos());
        show("asin(one+1e-17..)", (one * lit(1.0000000000000002)).asin());
        show("1/zero", S::one() / zero);
        show("1/half", S::one() / half);
        show("zero^-1", zero.powi(-1));
        show("atan2(zero, zero)", zero.atan2(zero));
        show("atan2(zero, -half)", zero.atan2(-half));
        show("atan2(zero, half)", zero.atan2(half));
        show("tan(pi*half)", (S::pi() * half).tan());
        show("sqrt(zero)", zero.sqrt());
        show("sqrt(-half)", (-half).sqrt());
        show("0*sqrt(-half)", lit(0.0) * (-half).sqrt());
        show("sqrt(-half)-sqrt(-half)", (-half).sqrt() - (-half).sqrt());
        show("min(sqrt(-half), half)", (-half).sqrt().min(half));
        show("select(-half, half, sqrt(-half))", (-half).select_le_zero(half, (-half).sqrt()));
        show("select(zero, half, sqrt(-half))", zero.select_le_zero(half, (-half).sqrt()));
        show("floor(half)", half.floor());
        show("floor(one)", one.floor());
        show("opaque+half", S::opaque(Interval::from_bounds(0.0, 1.0)) + half);
        show("sqrt(opaque*0+zero)", (S::opaque(Interval::from_bounds(0.0, 1.0)) * lit(0.0) + zero).sqrt());
    });
}

/// G8: at a discontinuity the argument sits on exactly in the reals (an
/// expression that cancels), the door's ends are the real's side and
/// f64 members land on the other: floor, atan2's cut, an exact selection.
#[test]
fn g8_a_step_at_a_cancelled_argument_leaves_f64_members_outside_the_ends() {
    let (floor, cut, sel, sel_value, positive) = session(|| {
        let x = bound("g8", 0.0, 1.0);
        let half = (x + lit(0.5)) - x;
        let one = half + half;
        let zero = half - lit(0.5);
        (
            one.floor().ends().map(crate::Ends::pair),
            zero.atan2(-half).ends().map(crate::Ends::pair),
            zero.select_le_zero(lit(10.0), lit(20.0)).ends().map(crate::Ends::pair),
            zero.select_le_zero(lit(10.0), lit(20.0)).value(),
            (lit(0.5) - half).structure_positive(),
        )
    });
    let (mut floor_out, mut cut_out, mut sel_out, mut pos_out, mut n) = (0, 0, 0, 0, 0);
    for k in 0..=1000 {
        let x = f64::from(k) / 1000.0;
        let half = (x + 0.5) - x;
        let (one, zero) = (half + half, half - 0.5);
        n += 1;
        floor_out += u32::from(floor.is_some_and(|(lo, hi)| one.floor() < lo || one.floor() > hi));
        cut_out += u32::from(cut.is_some_and(|(lo, hi)| zero.atan2(-half) < lo - 1.0 || zero.atan2(-half) > hi + 1.0));
        let arm = if zero <= 0.0 { 10.0 } else { 20.0 };
        sel_out += u32::from(sel.is_some_and(|(lo, hi)| arm < lo || arm > hi));
        pos_out += u32::from((0.5 - half > 0.0) != positive);
    }
    println!("G8 floor ends {floor:?}: {floor_out}/{n} f64 members outside; atan2 ends {cut:?}: {cut_out}/{n} outside by more than 1; select ends {sel:?} (number {sel_value:?}): {sel_out}/{n} take the other arm; structure_positive {positive}: {pos_out}/{n} members differ");
    assert!(floor_out > 0 && cut_out > 0 && sel_out > 0);
}
