#![allow(warnings, clippy::all)]
//! A block with a round pocket along its height, and a quarter revolve, shelled at `Sym<Interval>` by a boxed thickness.
use geom_core::*;
use topo::{AtRestBody, Body}; use geom_core::WorkAllowance as W;
type S = Sym<Interval>;
fn f(x: f64) -> S { S::from_f64(x) }
fn at(x: f64, w: f64, k: u64) -> S {
    let (lo, hi) = (x - w, x + w);
    if w == 0.0 { return f(x); }
    S::param_over(ParamSymbol::new(k), Interval::from_bounds(lo, hi), lo, hi)
}
fn verts(list: &[(f64, f64, f64)]) -> Vec<(Point2<S>, S)> { list.iter().map(|&(x, y, b)| (Point2::new(f(x), f(y)), f(b))).collect() }

fn grooved(tol: Tol) -> topo::AtRestBody<S> {
    let fin = |b| topo::finish(topo::Built::of(b), tol).unwrap();
    let block = fin(sweep::test_support::prism_at(verts(&[(-0.5, -0.5, 0.0), (0.0, -0.5, 0.0), (0.0, 0.0, 0.0), (-0.5, 0.0, 0.0)]), f(-0.5), f(1.0), tol));
    let rod = sweep::test_support::prism_at(verts(&[(-0.3, 0.0, 1.0), (0.3, 0.0, 1.0)]), f(-3.0), f(6.0), tol);
    let (c, s, o, z) = (f(4.0) / f(5.0), f(3.0) / f(5.0), f(1.0), f(0.0));
    let lean = Affine3::from_parts(Mat3::from_cols(Vec3::new(c, z, -s), Vec3::new(z, o, z), Vec3::new(s, z, c)), Vec3::new(z, f(0.2), z));
    let rod = fin(topo::transform_rigid(&rod, &geom_core::test_support::rigid(&lean, tol)).unwrap());
    match topo::subtract(&block, &rod, tol) { Ok(topo::BooleanResult::Body(c)) => c.body, o => panic!("{}", format!("{o:?}").chars().take(500).collect::<String>()) }
}
fn moved(body: &topo::AtRestBody<S>, by: S, tol: Tol) -> Result<(), String> {
    let mut charts: Vec<(_, topo::ChartMove<S>)> = Vec::new();
    for (key, face) in body.faces() {
        if let Some((_, c)) = charts.iter_mut().find(|(s, _)| *s == face.surface) { c.faces.push(key); continue; }
        charts.push((face.surface, topo::ChartMove { faces: vec![key], distance: face.sense.signed(by) }));
    }
    let moves: Vec<_> = charts.into_iter().map(|c| c.1).collect();
    let mut out: Body<S> = (**body).clone();
    topo::offset_surfaces_together(&mut out, &moves, Band::linear(tol).unwrap(), tol, W::ONE).map(|_| ()).map_err(|e| format!("{e:?}").chars().take(600).collect())
}
fn main() {
    std::panic::set_hook(Box::new(|p| eprintln!("PANIC {}", p.to_string().chars().take(600).collect::<String>())));
    let tol = Tol::witness();
    let budget = SymBudget { max_terms: 4096, max_degree: 128 };
    for which in ["pocket", "shallow", "aslant", "ring", "conering", "bulge", "groove"] {
        for w in [0.0, 1e-9, 1e-6, 1e-3] {
            println!("== {which} ±{w:e}"); eprintln!("== {which} ±{w:e}");
            let run = || std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                let notch = |b: f64| verts(&[(-0.5, 0.0, 0.0), (0.5, 0.0, 0.0), (0.5, 0.5, 0.0), (0.2, 0.5, b), (-0.2, 0.5, 0.0), (-0.5, 0.5, 0.0)]);
                let turn = |v: &[(f64, f64, f64)]| sweep::test_support::revolved_about_y_at(verts(v), sweep::Revolution::Partial(f(1.5)), tol);
                let prism = |v| sweep::test_support::prism_at(v, f(0.0), f(0.7), tol);
                let body = if which == "groove" { grooved(tol) } else {
                    let b = match which {
                        "pocket" => prism(notch(-0.5)),
                        "shallow" => prism(notch(-0.02)),
                        "aslant" => prism(verts(&[(-0.5, 0.0, 0.0), (0.5, 0.0, 0.0), (0.5, 0.3, 0.0), (0.2, 0.5, -0.3), (-0.2, 0.45, 0.0), (-0.5, 0.5, 0.0)])),
                        "ring" => turn(&[(0.4, 0.0, 0.0), (0.9, 0.0, 0.0), (0.9, 0.6, 0.0), (0.4, 0.6, 0.0)]),
                        "conering" => turn(&[(0.4, 0.0, 0.0), (0.9, 0.0, 0.0), (0.7, 0.6, 0.0), (0.4, 0.6, 0.0)]),
                        _ => turn(&[(0.4, 0.0, 0.0), (0.9, 0.0, 0.2), (0.9, 0.6, 0.0), (0.4, 0.6, 0.0)]),
                    };
                    match topo::finish(topo::Built::of(b), tol) { Ok(b) => b, Err(e) => return format!("unfinished {}", format!("{e:?}").chars().take(300).collect::<String>()) }
                };
                eprintln!("  body made");
                let bracket = geom_core::k_stats::Bracket::open();
                let got = moved(&body, at(-0.03, w, 7), tol);
                let log = bracket.finish().escalations;
                let mut names: Vec<String> = log.iter().map(|e| format!("{:?}", e.predicate())).collect(); names.sort(); names.dedup();
                format!("{got:?} | open {} {names:?}", log.len())
            })).unwrap_or("panicked".into());
            let (out, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), run);
            println!("{out}");
        }
    }
}
