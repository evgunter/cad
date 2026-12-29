//! A profile's corner whose leg passes its arc by about the zero.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::test_support::members::Draw;
use geom_core::{Decide, Interval, ParamSymbol, Point2, Sym, SymRetry, SymRules, Tol};
use profile::Profile;
use sweep::test_support as ts;

#[derive(Clone, Copy, Debug)]
struct Pose { r: f64, deep: f64, k: f64, at: f64, out: f64, second: Option<f64>, flip: bool, other_way: bool }

fn told<T: topo::AtRestPolicy + Decide>(p: T, pose: Pose) -> Result<(), String> {
    let tol = Tol::witness();
    let Pose { r, deep, k, at, out, second, flip, other_way } = pose;
    let f = T::from_f64;
    let s = if flip { -1.0 } else { 1.0 };
    let v = |x: f64, y: f64, b: f64, m: bool| (Point2::new(f(x * s), if m { f(y) + p * f(k) } else { f(y) }), f(b * s));
    // The corner is on the arc at `at` shares of the lens's half width from the extreme.
    let half = (2.0 * r * deep).sqrt();
    let a = (at * half / r).asin();
    let (x, y) = (r * a.sin(), r * a.cos());
    let sweep = core::f64::consts::FRAC_PI_2 + a;
    let bulge = -(sweep / 4.0).tan();
    let far = match second { None => 0.0, Some(b) => b };
    // The leg runs back over the arc's top, `deep` inside it, or on outside.
    let ex = if other_way { out * r } else { -out * r };
    let verts = if other_way {
        vec![v(-r, 0.0, bulge, false), v(x, y, far, false), v(ex, r - deep, 0.0, true), v(ex, -r, 0.0, false), v(-r, -r, 0.0, false)]
    } else {
        vec![v(-r, 0.0, bulge, false), v(x, y, far, false), v(ex, r - deep, 0.0, true), v(ex, 0.0, 0.0, false)]
    };
    Profile::new(ts::sketch_at(f(0.0)), vec![profile::test_support::bulge_loop(verts)]).validate_recording(tol).map(|_| ()).map_err(|e| format!("{e:?}").chars().take(160).collect())
}
fn run(f: impl FnOnce() -> Result<(), String>) -> (Result<(), String>, Recorded) { let b = Bracket::open(); let got = f(); (got, b.finish()) }
fn over(half: f64, pose: Pose) -> (Result<(), String>, Recorded) {
    let budget = geom_core::SymBudget { max_terms: 4096, max_degree: 128 };
    geom_core::sym::with_session_retry(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        let s = ParamSymbol::new(test_utils::symbol_id("by"));
        run(|| told(Sym::param_over(s, Interval::from_bounds(-half, half), -half, half), pose))
    }).0
}
fn main() {
    let eps = Tol::witness().eps();
    let n: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut draw = Draw(std::env::args().nth(2).unwrap().parse().unwrap());
    let (mut valid, mut certify, mut refused_members, mut both, mut shown) = (0, 0, 0, 0, 0);
    let mut why = std::collections::BTreeMap::new();
    for _ in 0..n {
        let pose = Pose {
            r: draw.pick(&[1.0, 0.03, 40.0, 1e3 * eps]),
            deep: eps * draw.pick(&[0.3, 0.5, 0.6, 0.7, 0.71, 0.9, 0.99, 1.0, 1.0, 1.0, 1.0, 1.01, 1.1]),
            k: draw.pick(&[1.0, -1.0]),
            at: draw.pick(&[-1.0, -0.7, -0.3, 0.0, 0.3, 0.7, 1.0, 1.3]),
            out: draw.pick(&[1.5, 3.0]),
            second: draw.pick(&[None, None, Some(0.1), Some(-0.1), Some(1e-3)]),
            flip: draw.pick(&[true, false]),
            other_way: draw.pick(&[true, false]),
        };
        let half = eps * draw.pick(&[1e-7, 1e-5, 1e-3, 0.02, 0.1]);
        let (got, log) = over(half, pose);
        let (mid, own) = run(|| told(0.0, pose));
        let turns = (-8..=8).map(|i| told(half * f64::from(i) / 8.0, pose).is_ok()).collect::<std::collections::BTreeSet<_>>();
        both += usize::from(turns.len() == 2);
        if let Err(e) = &got { *why.entry(e.chars().take(70).collect::<String>()).or_insert(0) += 1; continue }
        valid += 1;
        if log.left_open().any() || mid.is_err() || own.verdicts != log.verdicts { continue }
        certify += 1;
        if turns.contains(&false) { refused_members += 1; if shown < 5 { shown += 1; println!("{pose:?} ±{half:e}"); } }
    }
    println!("{n} boxes, {both} hold members valid and refused; {valid} valid, {certify} certify, {refused_members} of them with a member refused\n{why:#?}");
}
