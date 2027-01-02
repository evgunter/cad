use rv11992lab::*; use topo::FinishedBody; use std::time::Instant; use std::hash::{Hash, Hasher};
use profile::test_support::bulge_loop; use sweep::test_support::{extruded, sketch_at, loft_prism_sections, stacked_at};
type Lp<T> = Vec<(Point2<T>, T)>;
fn sq<T: Decide>(h: f64) -> Lp<T> { [(-h, -h), (h, -h), (h, h), (-h, h)].iter().map(|&(x, y)| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero())).collect() }
fn hole<T: Decide>(x: f64, y: f64, r: f64) -> Lp<T> { vec![(Point2::new(T::from_f64(x - r), T::from_f64(y)), T::one()), (Point2::new(T::from_f64(x + r), T::from_f64(y)), T::one())] }
fn body<T: Decide + AtRestPolicy + CertifiedBounds + topo::CertifiedPolicy>(k: &str, m: T) -> Body<T> {
    let plate = |n: i32| { let mut v = vec![bulge_loop(sq::<T>(0.5))]; for i in 0..n { for j in 0..n { let p = |i: i32| -0.45 + 0.9 * (f64::from(i) + 0.5) / f64::from(n); v.push(bulge_loop(hole(p(i), p(j), 0.3 / f64::from(n)))); } } extruded(sketch_at(T::zero()), v, T::from_f64(0.1) + m, tol()) };
    match k { "box" => extruded(sketch_at(T::zero()), vec![bulge_loop(sq(0.5))], T::from_f64(0.5) + m, tol()), "plate1" => plate(1), "plate10" => plate(10), "plate5" => plate(5),
        "fillet" => { let b = extruded(sketch_at(T::zero()), vec![bulge_loop(sq(0.5))], T::from_f64(0.5) + m, tol()); let e: Vec<EdgeKey> = b.edges().map(|(e, _)| e).collect(); let b = finished("b", b, tol()); sweep::blend::fillet_edges(&b, &e, T::from_f64(0.05), tol()).map_err(|e| format!("{e:?}").chars().take(300).collect::<String>()).unwrap().body.into_body() }
        "rod" => round(Round::Rod, m), "torus" => round(Round::Torus, m), "dome" => round(Round::Dome, m), "pot" => round(Round::Pot, m), "frustum" => round(Round::Frustum, m), _ => panic!() }
}
fn h<T: std::fmt::Debug>(t: &T) -> (usize, u64) { let s = format!("{t:?}"); let mut d = std::collections::hash_map::DefaultHasher::new(); s.hash(&mut d); (s.len(), d.finish()) }
fn one<T: Decide + AtRestPolicy + CertifiedBounds + topo::CertifiedPolicy>(l: &str, b: &Body<T>, ask: bool) {
    let mut best = f64::MAX; for _ in 0..5 { let t = Instant::now(); let _ = topo::geometric(b, tol()).is_ok(); best = best.min(t.elapsed().as_secs_f64()); }
    let br = k_stats::Bracket::open(); let g = topo::geometric(b, tol()); let r = br.finish(); let (v, e, m) = (r.verdicts.len(), r.escalations.len(), r.marks.len());
    println!("  {l}: TIME {:.2}ms ok {} finish-record v{v} e{e} m{m} {:?}", best * 1e3, g.is_ok(), (h(&r.verdicts), h(&r.escalations), h(&r.marks)));
    if ask { if let Ok(g) = g { let br = k_stats::Bracket::open(); let a = ask_geo(b, &g, 3000); let r = br.finish(); println!("  {l}: embed {} receipt {:?} record v{} {:?}", say(&a), h(&a.receipt), r.verdicts.len(), (h(&r.verdicts), h(&r.escalations), h(&r.marks))); } }
}
fn sh<T: Decide + AtRestPolicy + CertifiedBounds + topo::CertifiedPolicy>(l: &str, k: &str, m: T) { let b = finished("b", body::<T>(k, m), tol()); let br = k_stats::Bracket::open(); let t = Instant::now(); let s = topo::shell(&b, T::from_f64(if k == "rod" { 0.05 } else { 0.25 / 64.0 }), tol(), WorkAllowance::ONE); let t = t.elapsed(); let r = br.finish(); println!("  {l}: shell ok {} TIME {:.0}ms {:?} body {:?}", s.is_ok(), t.as_secs_f64() * 1e3, (h(&r.verdicts), h(&r.escalations), h(&r.marks)), s.map(|s| h(&s.body.into_body())).map_err(|e| h(&e)).unwrap_or_else(|e| e)); }
fn main() { let a: Vec<String> = std::env::args().collect(); let md = a[1].clone(); let ks: Vec<String> = a[2..].to_vec(); let _ = big(move || { for k in ks { println!("{k}");
    if k == "loft" { let b = sweep::loft_body::<f64>(&loft_prism_sections(), &stacked_at(&[0.0, 0.5, 1.0]), &sweep::LoftMatch::InOrder, 2, tol()).unwrap().body.into_body(); one("f64", &b, false); continue; }
    if md.contains('f') { one("f64", &body::<f64>(&k, 0.0), !k.starts_with("plate")); one("ival", &body::<Interval>(&k, Interval::from_bounds(0.0, 0.0)), !k.starts_with("plate") && k != "fillet"); }
    if md.contains('s') { sh::<f64>("f64", &k, 0.0); sh::<Interval>("ival", &k, Interval::from_bounds(0.0, 0.0)); }
    if md.contains('b') { let (_, c) = over_c(1e-9, |m| body(&k, m)); let (_, c2) = over_c(1e-9, |m| one("box", &body(&k, m), false)); println!("  counts build {c:?}\n  counts build+6 finishes {c2:?}"); } } }); }
