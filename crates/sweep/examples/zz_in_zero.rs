//! Two solids, and a profile, touching about the zero.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Decide, Interval, ParamSymbol, Point2, Sym, SymRetry, SymRules, Tol};
use profile::Profile;
use sweep::test_support as ts;
use topo::{AtRestPolicy, Body, BooleanResult};

#[derive(Clone, Copy, Debug)]
enum What { Block, Drum(f64), Bore(f64), Leg(f64) }
#[derive(Clone, Copy, Debug)]
struct Pose { what: What, r: f64, deep: f64, k: f64, at: [f64; 2], lift: f64, cut: bool }

fn counts<T: AtRestPolicy>(b: &Body<T>) -> String {
    format!("{}s {}h {}f {}e {}v", b.solids().count(), b.shells().count(), b.faces().count(), b.edges().count(), b.vertices().count())
}

fn told<T: AtRestPolicy + Decide + geom_brep::ScalarLanes + geom_core::Bounds>(p: T, pose: Pose) -> Option<String> {
    let tol = Tol::witness();
    let Pose { what, r, deep, k, at, lift, cut } = pose;
    let f = T::from_f64;
    let move_y = p * f(k);
    let v = |x: f64, y: f64, b: f64, m: bool| (Point2::new(f(x), if m { f(y) + move_y } else { f(y) }), f(b));
    // Half chord of the lens over the first's radius.
    let root = |other: Option<f64>| {
        let bend = 1.0 / r + other.map_or(0.0, |o| 1.0 / o);
        (2.0 * deep / bend.abs()).sqrt()
    };
    let disc = |r: f64, cy: f64, seam: f64, m: bool| {
        // Two half turns, a seam at `seam` and the other across.
        let (x, y) = (r * seam.cos(), r * seam.sin());
        vec![v(x, cy + y, 1.0, m), v(-x, cy - y, 1.0, m)]
    };
    let quarter = core::f64::consts::FRAC_PI_2;
    if let What::Leg(out) = what {
        // A leg folded back along the chord of its arc.
        let half = root(None);
        let a = (at[0] * half / r).asin();
        let (x, y) = (r * a.sin(), r * a.cos());
        let sweep = quarter + a;
        let bulge = -(sweep / 4.0).tan();
        let verts = vec![v(-r, 0.0, bulge, false), v(x, y, 0.0, false), v(-out * r, r - deep, 0.0, true), v(-out * r, 0.0, 0.0, false)];
        let (profile, _) = Profile::new(ts::sketch_at(f(0.0)), vec![profile::test_support::bulge_loop(verts)]).validate_recording(tol).ok()?;
        let made = sweep::extrude(&profile, sweep::Extrusion::straight(f(1.0), sweep::ExtrudeSide::Along), tol).ok()?;
        return Some(counts(&made.body));
    }
    let half = root(match what { What::Drum(o) => Some(o), What::Bore(o) => Some(-o), _ => None });
    let h = if lift == 0.0 { 1.0 } else { 1.0 };
    let a = ts::prism_at(disc(r, 0.0, quarter + at[0] * half / r, false), f(0.0), f(h), tol);
    let b = match what {
        What::Block => {
            let (x, y) = (at[1] * half, r - deep);
            ts::prism_at(vec![v(x, y, 0.0, true), v(3.0 * r, y, 0.0, true), v(3.0 * r, 3.0 * r, 0.0, false), v(x, 3.0 * r, 0.0, false)], f(lift), f(h), tol)
        }
        What::Drum(o) => ts::prism_at(disc(o, r + o - deep, -quarter + at[1] * half / o, true), f(lift), f(h), tol),
        What::Bore(o) => ts::prism_at(disc(o, r - o - deep, quarter + at[1] * half / o, true), f(lift), f(h), tol),
        What::Leg(_) => unreachable!(),
    };
    let (a, b) = (ts::at_rest(&a, tol), ts::at_rest(&b, tol));
    let made = if cut { topo::subtract(&a, &b, tol) } else { topo::union(&a, &b, tol) };
    match made {
        Ok(BooleanResult::Body(u)) => Some(counts::<T>(&u.body)),
        Ok(BooleanResult::Empty) => Some("empty".to_owned()),
        Err(_) => None,
    }
}

fn run(f: impl FnOnce() -> Option<String>) -> (Option<String>, Recorded) {
    let b = Bracket::open();
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or(Some("panics".to_owned()));
    (got, b.finish())
}

fn over(half: f64, pose: Pose) -> (Option<String>, Recorded) {
    let budget = geom_core::SymBudget { max_terms: 4096, max_degree: 128 };
    geom_core::sym::with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        let s = ParamSymbol::new(test_utils::symbol_id("by"));
        run(|| told(Sym::param_over(s, Interval::from_bounds(-half, half), -half, half), pose))
    }).0
}

fn main() {
    let eps = Tol::witness().eps();
    let begun = std::time::Instant::now();
    let which: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let whats: Vec<What> = match which { 0 => vec![What::Block], 1 => vec![What::Drum(0.4)], 2 => vec![What::Bore(0.4)], _ => vec![What::Leg(1.5), What::Leg(3.0)] };
    std::panic::set_hook(Box::new(|_| {}));
    for what in whats {
        let leg = matches!(what, What::Leg(_));
        for cut in [std::env::args().nth(2).unwrap() == "cut"] {
            if leg && cut { continue }
            let (mut n, mut answer, mut open, mut certify, mut otherwise, mut refuses, mut touch) = (0, 0, 0, 0, 0, 0, 0);
            let mut said = std::collections::BTreeMap::new();
            let mut why = std::collections::BTreeMap::new();
            for r in [1.0] { for deep in [0.6, 0.98, 1.02] { for k in [1.0, -1.0] { for at in [[-1.0, 3.0], [3.0, -1.0], [-1.0, -1.0], [0.5, 1.0], [1.0, 0.3]] { for lift in [0.0, 0.5] { for half in [0.05] {
                if leg && lift != 0.0 { continue }
                if begun.elapsed().as_secs() > 1500 { continue }
                let pose = Pose { what: match what { What::Drum(o) => What::Drum(o * r), What::Bore(o) => What::Bore(o * r), w => w }, r, deep: deep * eps, k, at, lift, cut };
                let half = half * eps;
                n += 1;
                let (got, log) = over(half, pose);
                let is_open = log.left_open().any();
                touch += usize::from(log.verdicts.iter().any(|v| format!("{v:?}").contains("TouchZero")));
                for e in &log.escalations { *why.entry(format!("{:?}", e.predicate())).or_insert(0) += 1; }
                *said.entry((got.clone(), is_open)).or_insert(0) += 1;
                if got.is_none() { continue }
                answer += 1;
                if is_open { open += 1; continue }
                let (mid, own) = run(|| told(0.0, pose));
                if mid != got || own.verdicts != log.verdicts { continue }
                certify += 1;
                let others: Vec<_> = (-6..=6).map(|i| (i, run(|| told(half * f64::from(i) / 6.0, pose)).0)).filter(|(_, one)| *one != got).collect();
                otherwise += usize::from(others.iter().any(|o| o.1.is_some()));
                refuses += usize::from(others.iter().any(|o| o.1.is_none()));
                if let Some(o) = others.first() { println!("   {pose:?} ±{half:e} {got:?} at {o:?}"); }
            }}}}}}
            println!("{what:?} cut {cut}: {n} boxes, {touch} with TouchZero read, {answer} answer, {open} of them open, {certify} as their middle; a member otherwise {otherwise}, refuses {refuses}\n  {said:?}\n  {why:?}");
        }
    }
}
