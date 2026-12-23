//! Review probes of `Sym::door_ends` (PR 9980 at ae2d3b0f4).
use super::*;
use crate::ParamSymbol;

type Expr = (&'static str, fn(S) -> S, fn(f64) -> f64, (f64, f64));

/// Domain edges: a certified read implies every sampled member is defined
/// and lies in the ends (to an ulp-scale slack for the f64 sample).
#[test]
fn p1_domain_edges() {
    let l = lit;
    let rows: Vec<Expr> = vec![
        ("sqrt(x-x^2) edge0", |x| (x - x.powi(2)).sqrt(), |x| (x - x * x).sqrt(), (0.0, 1.0)),
        ("sqrt((x-.5)^2) touch", |x| (x * x - x + lit(0.25)).sqrt(), |x| (x - 0.5).abs(), (0.4, 0.6)),
        ("1/(x-x+0)", |x| S::one() / (x - x), |_| f64::NAN, (0.0, 1.0)),
        ("1/x touching", |x| S::one() / x, |x| 1.0 / x, (0.0, 1.0)),
        ("x/x over zero", |x| x / x, |x| x / x, (-1.0, 1.0)),
        ("(1/x)*0", |x| S::one() / x * lit(0.0), |x| 1.0 / x * 0.0, (-1.0, 1.0)),
        ("1/x-1/x", |x| S::one() / x - S::one() / x, |x| 1.0 / x - 1.0 / x, (-1.0, 1.0)),
        ("asin(1+x-x)", |x| (S::one() + x - x).asin(), |_| 1.0f64.asin(), (0.0, 1.0)),
        ("asin(x) past", |x| x.asin(), f64::asin, (0.5, 1.5)),
        ("acos(x) at", |x| x.acos(), f64::acos, (0.5, 1.0)),
        ("tan pole", |x| x.tan(), f64::tan, (1.0, 2.0)),
        ("tan pole narrow", |x| (x + x - x).tan(), f64::tan, (1.5, 1.6)),
        ("atan2(0,x) cut", |x| (x - x).atan2(x), |x| 0f64.atan2(x), (-1.0, 1.0)),
        ("atan2 origin", |x| (x - x).atan2(x - x), |_| f64::NAN, (0.0, 1.0)),
        ("atan2(x,-1)", |x| x.atan2(-S::one()), |x| x.atan2(-1.0), (-1.0, 1.0)),
        ("sel nan arm", |x| (x - lit(0.5)).select_le_zero(x, S::from_f64(f64::NAN)),
            |x| if x <= 0.5 { x } else { f64::NAN }, (0.0, 1.0)),
        ("sel nan untaken", |x| (x - x * lit(0.5) - lit(0.6)).select_le_zero(x, S::from_f64(f64::NAN)),
            |x| x, (0.0, 1.0)),
        ("min(sqrt neg, 0)", |x| Real::min(x.sqrt(), lit(0.0)), |x| if x < 0.0 { f64::NAN } else { 0.0 }, (-1.0, 1.0)),
        ("max(sqrt neg, 9)", |x| Real::max(x.sqrt(), lit(9.0)), |x| if x < 0.0 { f64::NAN } else { 9.0 }, (-1.0, 1.0)),
        ("copysign(1,sqrt)", |x| S::one().copysign(x.sqrt()), |x| if x < 0.0 { f64::NAN } else { 1.0 }, (-1.0, 1.0)),
        ("powi(x,-1)", |x| x.powi(-1), |x| 1.0 / x, (-1.0, 1.0)),
        ("powi(1/x,0)", |x| (S::one() / x).powi(0), |x| if x == 0.0 { f64::NAN } else { 1.0 }, (-1.0, 1.0)),
        ("floor(1/x)", |x| (S::one() / x).floor(), |x| (1.0 / x).floor(), (-1.0, 1.0)),
        ("huge", |x| x * lit(1e308) * lit(10.0) / lit(1e308), |x| x * 10.0, (0.5, 1.0)),
        ("inf-inf", |x| x * lit(1e308) * lit(10.0) - x * lit(1e308) * lit(10.0), |_| 0.0, (0.5, 1.0)),
    ];
    let _ = l;
    let mut bad = Vec::new();
    for (what, f, g, (lo, hi)) in rows {
        let (own, ends, poison, bounded) = session(|| {
            let v = f(bound("p1", lo, hi));
            (v.value(), v.certified_bracket().map(crate::Ends::pair), v.is_poison(), v.is_bounded())
        });
        println!("{what:22} own={own:?} ends={ends:?} poison={poison} bounded={bounded}");
        if let Some((a, b)) = ends {
            assert!(!poison);
            for k in 0..=2000 {
                let x = lo + (hi - lo) * f64::from(k) / 2000.0;
                let y = g(x);
                let slack = 1e-12 * (1.0 + y.abs());
                if !(a - slack <= y && y <= b + slack) {
                    bad.push(format!("{what} at {x}: {y} not in [{a},{b}]"));
                    break;
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// How often the poison and boundedness arms differ from the number's own.
#[test]
fn p2_poison_arm_census() {
    let mut rng = super::super::Rng(77);
    let (mut poison, mut both, mut bounded, mut wrong) = (0u32, 0u32, 0u32, 0u32);
    for _ in 0..60_000 {
        let np = 1 + rng.below(4);
        let prog = program(&mut rng, np, true);
        let br = brackets(&mut rng, np);
        session(|| {
            let p: Vec<S> = br.iter().enumerate()
                .map(|(i, &(lo, hi))| bound(&format!("c{i}"), lo, hi)).collect();
            let v = eval(&prog, &p, &|a, b| a.hull(b));
            let own = v.value();
            poison += u32::from(own.is_poison());
            both += u32::from(own.is_poison() && v.ends().is_some());
            bounded += u32::from(!own.is_bounded() && v.is_bounded());
            wrong += u32::from(v.is_poison() && v.ends().is_some());
        });
    }
    println!("own poison {poison}, of them read {both}; bounded by door only {bounded}; {wrong}");
    // The one other road to a poisoned number under a defined node.
    session(|| {
        let x = bound("m", 0.0, 1.0);
        let bad = (x - lit(2.0)).sqrt() * lit(0.0);
        let met = S::meet_readings(x + S::one(), || bad);
        println!("meet with an undefined second: own {:?} ends {:?} poison {}", met.value(), met.ends(), met.is_poison());
    });
}

/// `same_number` says yes for two reals.
#[test]
fn p3_same_number_for_two_reals() {
    session(|| {
        let (s, t) = (bound("s", 0.0, 1.0), bound("t", 0.0, 1.0));
        for (what, a, b) in [
            ("s,t", s, t),
            ("s,1-s", s, S::one() - s),
            ("s,s^2", s, s.powi(2)),
        ] {
            println!("{what}: same_number={} ends equal={}", a.same_number(b),
                certified_reads(a) == certified_reads(b));
        }
        let nan = S::from_f64(f64::NAN);
        println!("nan self {}; -0/0 {}", nan.same_number(nan), lit(0.0).same_number(lit(-0.0)));
    });
}

/// Late, moved, bare and re-recorded brackets, and sessions in turn.
#[test]
fn p4_order_of_brackets() {
    let y = |x: S| x - x * lit(0.5);
    session(|| {
        let a = bound("a", 0.0, 1.0);
        let e0 = y(a).ends().map(crate::Ends::pair);
        let b = bound("b", 5.0, 6.0); // another parameter: no move
        assert_eq!(e0, y(a).ends().map(crate::Ends::pair));
        assert!((y(a) + y(b)).ends().is_some());
        let _again = bound("a", 0.0, 1.0); // the same bracket: no move
        assert_eq!(e0, y(a).ends().map(crate::Ends::pair));
    });
    // bare first, then recorded
    session(|| {
        let bare = Sym::param(ParamSymbol::new(test_utils::symbol_id("late")), Interval::from_bounds(3.0, 4.0));
        let v = y(bare);
        let _ = v.ends();
        let _ = bound("late", 0.0, 1.0);
        assert_eq!(v.ends().map(crate::Ends::pair), v.value().ends().map(crate::Ends::pair));
    });
    // recorded, then minted bare at another value, both reads
    session(|| {
        let _x = bound("twice", 0.0, 1.0);
        let other = Sym::param(ParamSymbol::new(test_utils::symbol_id("twice")), Interval::from_bounds(0.5, 3.0));
        println!("bound [0,1] then param at [.5,3]: ends {:?}", other.ends());
    });
    // a value carried into another session where its bracket is another
    let v = session(|| y(bound("c", 0.0, 1.0)));
    session(|| {
        let _ = bound("c", -4.0, -3.0);
        println!("carried, not re-made: {:?}", v.ends().map(crate::Ends::pair));
        assert_eq!(v.ends().map(crate::Ends::pair), v.value().ends().map(crate::Ends::pair));
    });
    let v = session(|| bound("c", 0.0, 1.0));
    session(|| {
        let w = bound("c", 0.75, 3.0);
        println!("carried leaf node, bracket [.75,3]: {:?} (made over [0,1]); w {:?}",
            v.ends().map(crate::Ends::pair), w.ends().map(crate::Ends::pair));
    });
}

/// Cost shapes: a deep shared expression; many brackets in turn, each
/// followed by a read; many axes.
#[test]
fn p5_cost() {
    let time = |what: &str, f: &dyn Fn()| {
        let t = std::time::Instant::now();
        f();
        println!("{what}: {:?}", t.elapsed());
    };
    for n in [2000usize, 4000, 8000] {
        time(&format!("deep chain {n}, ends of each"), &|| session(|| {
            let x = bound("d", 0.0, 1.0);
            let mut v = x;
            for _ in 0..n { v = v * lit(0.5) + x; let _ = v.ends(); }
        }));
        time(&format!("deep chain {n}, number only"), &|| session(|| {
            let x = bound("d", 0.0, 1.0);
            let mut v = x;
            for _ in 0..n { v = v * lit(0.5) + x; let _ = v.value().ends(); }
        }));
    }
    for n in [50usize, 100, 200, 400] {
        time(&format!("{n} brackets in turn, the running sum read after each"), &|| session(|| {
            let mut v = S::zero();
            for i in 0..n { v = v + bound(&format!("q{i}"), 0.0, 1.0) * lit(0.5); let _ = v.ends(); }
        }));
        time(&format!("{n} brackets first, then the sum read at each step"), &|| session(|| {
            let ps: Vec<S> = (0..n).map(|i| bound(&format!("q{i}"), 0.0, 1.0)).collect();
            let mut v = S::zero();
            for p in ps { v = v + p * lit(0.5); let _ = v.ends(); }
        }));
    }
}
