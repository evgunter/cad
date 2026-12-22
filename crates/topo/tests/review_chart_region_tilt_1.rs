//! Review probe (PR 9751, reviewer 1): two copies of a full-period
//! cylinder wall, declared one carrier. At a zero-width box every datum
//! is the f64's, so a replay there records what the f64 build records
//! (ERROR-DESIGN E6). Red where it does not.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use geom_core::k_stats::Bracket;
use geom_core::{Band, Interval, Sym, Tol};
use topo::test_support::{CylFrame, cyl_wall_sheet};
use topo::{Body, CarrierPremise, glued_pair_overlap};

type Read = (String, Vec<String>, Vec<String>);

macro_rules! read {
    ($t:ty, $label:expr, $u:expr) => {{
        let make = || {
            let mut b = Body::<$t>::new();
            let f = cyl_wall_sheet(&mut b, CylFrame::canonical(1.0), $u, (0.0, 1.0), Tol::witness());
            (b, f)
        };
        let ((a, fa), (b, fb)) = (make(), make());
        let bracket = Bracket::open();
        let got = glued_pair_overlap(&a, fa, &b, fb, CarrierPremise::Decided, Band::linear(Tol::witness()).unwrap());
        let log = bracket.finish();
        let v: Vec<String> = log.verdicts.iter().map(|v| format!("{}:{:?}", v.predicate, v.sign)).collect();
        let e: Vec<String> = log.escalations.iter().map(|e| format!("{:?}", e.source.predicate)).collect();
        println!("PROBE {}: {got:?}\n   verdicts={v:?}\n   escalations={e:?}", $label);
        let r: Read = (format!("{got:?}"), v, e);
        r
    }};
}

#[test]
fn a_full_wall_pair_logs_alike_at_a_zero_width_box() {
    let mut parted = Vec::new();
    for (what, u) in [("arc", (0.2, 1.2)), ("full", (0.0, core::f64::consts::TAU))] {
        let f = read!(f64, format!("f64 {what}"), u);
        let i = read!(Interval, format!("Interval {what}"), u);
        let budget = geom_core::sym::SymBudget { max_terms: 256, max_degree: 16 };
        let (s, _) = geom_core::sym::with_session(budget, || read!(Sym<Interval>, format!("Sym {what}"), u));
        if i != f { parted.push(format!("Interval {what}")); }
        if s != f { parted.push(format!("Sym {what}")); }
    }
    assert!(parted.is_empty(), "{parted:?}");
}

/// Two flush tops, B longer than A by `g`: the walk meets a shared
/// boundary and the interior witness answers.
macro_rules! flush {
    ($t:ty, $label:expr, $len:expr) => {{
        use geom_core::{Point3, Real};
        let make = |l: $t| {
            let mut b = Body::<$t>::new();
            let at = |x: f64, y: f64, z: f64| {
                let p = Point3::new(x, y, z).map(<$t>::from_f64);
                Point3::new(if x == 0.0 { p.x } else { l }, p.y, p.z)
            };
            let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let ops = topo::test_support::prism_ops(&mut b, &square, (0.0, 1.0), at, topo::test_support::FaceGeometry::Certified, Tol::witness());
            (b, ops.seed.face)
        };
        let ((a, fa), (b, fb)) = (make(<$t>::from_f64(1.0)), make($len));
        let bracket = Bracket::open();
        let got = glued_pair_overlap(&a, fa, &b, fb, CarrierPremise::Decided, Band::linear(Tol::witness()).unwrap());
        let log = bracket.finish();
        let v: Vec<String> = log.verdicts.iter().map(|v| format!("{}:{:?}", v.predicate, v.sign)).collect();
        let e: Vec<String> = log.escalations.iter().map(|e| format!("{:?}", e.source.predicate)).collect();
        println!("PROBE {}: {got:?} n={} escalations={e:?}", $label, v.len());
        let r: Read = (format!("{got:?}"), v, e);
        r
    }};
}

#[test]
fn a_flush_pair_the_witness_answers_certifies_over_a_box() {
    let nominal = flush!(f64, "f64 g=1e-3", 1.0 + 1e-3);
    let mut bad = Vec::new();
    for (lo, hi) in [(5e-4, 1.5e-3), (0.0, 2e-3), (5e-9, 2e-3)] {
        let budget = geom_core::sym::SymBudget { max_terms: 256, max_degree: 16 };
        let (s, _) = geom_core::sym::with_session(budget, || {
            let l = Sym::param_over(
                geom_core::sym::ParamSymbol::new(test_utils::symbol_id("review_9751_len")),
                Interval::from_bounds(1.0 + lo, 1.0 + hi), 1.0 + lo, 1.0 + hi);
            flush!(Sym<Interval>, format!("Sym g in [{lo:e},{hi:e}]"), l)
        });
        if s != nominal { bad.push(format!("[{lo:e},{hi:e}] {} n={} vs {} esc={:?}", s.0, s.1.len(), nominal.1.len(), s.2)); }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

macro_rules! rects {
    ($t:ty, $label:expr, $premise:expr, $a:expr, $b:expr) => {{
        use geom_core::{Point3, Real};
        // a rectangle [x0,x1] x [y0,y1]
        let make = |(x0, x1, y0, y1): ($t, $t, $t, $t)| {
            let mut b = Body::<$t>::new();
            let at = |x: f64, y: f64, z: f64| {
                Point3::new(if x == 0.0 { x0 } else { x1 }, if y == 0.0 { y0 } else { y1 }, <$t>::from_f64(z))
            };
            let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
            let ops = topo::test_support::prism_ops(&mut b, &square, (0.0, 1.0), at, topo::test_support::FaceGeometry::Certified, Tol::witness());
            (b, ops.seed.face)
        };
        let ((a, fa), (b, fb)) = (make($a), make($b));
        let bracket = Bracket::open();
        let got = glued_pair_overlap(&a, fa, &b, fb, $premise, Band::linear(Tol::witness()).unwrap());
        let log = bracket.finish();
        let v: Vec<String> = log.verdicts.iter().map(|v| format!("{}:{:?}", v.predicate, v.sign)).collect();
        let e: Vec<String> = log.escalations.iter().map(|e| format!("{:?}", e.source.predicate)).collect();
        println!("PROBE {}: {got:?} last={:?} n={} escalations={e:?}", $label, v.last(), v.len());
        let r: Read = (format!("{got:?}"), v, e);
        r
    }};
}

/// The implementer's near-flush row, restated here so the mutant (the
/// witness read outside the door) can be run off the lib alone.
#[test]
fn delta_near_flush_witness() {
    let z = Band::linear(Tol::witness()).unwrap().zero();
    let r = rects!(f64, "near-flush f64", CarrierPremise::Decided, (0.0, 1.0, 0.0, 1.0), (0.2, 0.8, 3.0 * z, 0.5));
    assert_eq!(r.0, "Ok(PositiveArea)");
    assert!(r.2.is_empty(), "{:?}", r.2);
}

/// Carriers in band (no witness is read): an undecided match distance
/// against members that match. Prints; red where the box refuses with
/// nothing recorded though a member is answered.
#[test]
fn delta_an_undecided_match_with_no_witness_leaves_a_record() {
    let z = Band::linear(Tol::witness()).unwrap().zero();
    let p = CarrierPremise::InBand;
    let unit = (0.0, 1.0, 0.0, 1.0);
    let at0 = rects!(f64, "InBand f64 g=0", p, unit, (0.0, 1.0, 0.0, 1.0));
    rects!(f64, "InBand f64 g=1ulp", p, unit, (0.0, 1.0 + f64::EPSILON, 0.0, 1.0));
    rects!(f64, "InBand f64 g=3z", p, unit, (0.0, 1.0 + 3.0 * z, 0.0, 1.0));
    let budget = geom_core::sym::SymBudget { max_terms: 256, max_degree: 16 };
    let (s, _) = geom_core::sym::with_session(budget, || {
        use geom_core::Real;
        let k = |x: f64| <Sym<Interval>>::from_f64(x);
        let l = Sym::param_over(geom_core::sym::ParamSymbol::new(test_utils::symbol_id("review_9751_d")),
            Interval::from_bounds(1.0, 1.0 + 2e-3), 1.0, 1.0 + 2e-3);
        rects!(Sym<Interval>, "InBand Sym g in [0,2e-3]", p, (k(0.0), k(1.0), k(0.0), k(1.0)), (k(0.0), l, k(0.0), k(1.0)))
    });
    assert_eq!(at0.0, "Ok(PositiveArea)");
    assert!(s.0 == at0.0 || !s.2.is_empty(), "refused {} with nothing recorded", s.0);
}

/// Whole-turn walls in other frames, in three lanes.
#[test]
fn delta_a_whole_turn_in_other_frames_logs_alike() {
    let mut bad = Vec::new();
    for (what, frame) in [("opposed", CylFrame::opposed(0.7)), ("tilt .3", CylFrame::tilted(1.0, 0.3)), ("tilt 1.1", CylFrame::tilted(1.0, 1.1))] {
        for u in [(0.0, core::f64::consts::TAU), (0.3, 0.3 + core::f64::consts::TAU), (0.2, 1.2)] {
            macro_rules! lane { ($t:ty) => {{
                let make = || { let mut b = Body::<$t>::new();
                    let f = cyl_wall_sheet(&mut b, frame, u, (0.0, 1.0), Tol::witness()); (b, f) };
                let ((a, fa), (b, fb)) = (make(), make());
                let bracket = Bracket::open();
                let got = glued_pair_overlap(&a, fa, &b, fb, CarrierPremise::Decided, Band::linear(Tol::witness()).unwrap());
                let log = bracket.finish();
                (format!("{got:?}").chars().take(60).collect::<String>(), log.verdicts.iter().map(|v| format!("{}:{:?}", v.predicate, v.sign)).collect::<Vec<_>>())
            }}; }
            let f = std::panic::catch_unwind(|| lane!(f64));
            let i = std::panic::catch_unwind(|| lane!(Interval));
            println!("PROBE {what} {u:?}: f64={:?} | Interval={:?}", f.as_ref().map(|r| (&r.0, r.1.len(), r.1.last())).ok(), i.as_ref().map(|r| (&r.0, r.1.len(), r.1.last())).ok());
            if f.as_ref().ok() != i.as_ref().ok() { bad.push(format!("{what} {u:?}")); }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
