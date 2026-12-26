//! Claim 8: a digest of every one-region sweep, to compare with the base.
use review_probes::*; use sweep::*; use geom_core::*; use std::hash::{Hash, Hasher};
fn h(s: &str) -> u64 { let mut x = std::collections::hash_map::DefaultHasher::new(); s.hash(&mut x); x.finish() }
fn step(b: &topo::AtRestBody<f64>) -> String { step_export::step_string(b, &step_export::StepOptions::default(), tol()).unwrap_or_else(|e| format!("{e} {:?} {:?}", b.vertex_points().collect::<Vec<_>>(), b.faces().map(|f| f.0).collect::<Vec<_>>())) }
fn main() {
    let t0 = std::time::Instant::now(); let mut all = std::collections::hash_map::DefaultHasher::new(); let (mut n, mut lines) = (0, 0);
    for s in 0..100_000u64 { if s == 150 { break; } let _ = t0;
        let mut rng = Rng(9_000_017 + s); let mut d = vec![]; forest(&mut rng, (2.0, 0.3), 1.0, &[], 1, 0.01, &mut d);
        // one outer and its children only
        let keep: Vec<Lp> = d.iter().enumerate().filter(|(i, x)| *i == 0 || x.inside == vec![0]).map(|(_, x)| x.l.clone()).collect();
        let shift = if s % 3 == 0 { -1.0 + keep[0].iter().map(|p| 0.0 * p.0).sum::<f64>() } else { 0.0 }; let _ = shift;
        let o = rng.shuffle(keep.len()); let w: Vec<Lp> = o.iter().map(|&i| keep[i].clone()).collect();
        let Ok(vp) = valid(&w) else { println!("{s} invalid"); lines += 1; continue }; n += 1;
        let mut say = |k: &str, b: Result<topo::AtRestBody<f64>, String>| { let x = match b { Ok(b) => { let sh: Vec<_> = b.shells().map(|(k, v)| format!("{k:?}{v:?}")).collect(); format!("{} {}", step(&b), sh.join(",")) } Err(e) => e }; println!("{s} {k} {:016x}", h(&x)); x.hash(&mut all); lines += 1; };
        say("ex", extrude(&vp, Extrusion::Distance { depth: 1.5, side: ExtrudeSide::Along, slide: Vec2::new(0.1, 0.0) }, tol()).map(|x| x.body).map_err(|e| format!("{e}")));
        for r in [Revolution::Full, Revolution::Partial(2.0), Revolution::Partial(-0.7)] { say("rv", revolve(&vp, RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, r, tol()).map(|x| x.body).map_err(|e| format!("{e}"))); }
    }
    // outlines on the axis, one run and three, with a hole
    for (i, ls) in [vec![rect(0.0, 0.0, 1.0, 2.0)], vec![rect(0.0, 0.0, 1.0, 2.0), rect(0.25, 0.5, 0.5, 0.5)], vec![rect(0.25, 0.5, 0.5, 0.5), poly(&[(0.0, 0.0), (2.0, 0.0), (2.0, 5.0), (0.0, 5.0), (0.0, 4.0), (1.0, 4.0), (1.0, 3.0), (0.0, 3.0), (0.0, 2.0), (1.0, 2.0), (1.0, 1.75), (0.0, 1.75)])], vec![vec![(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)]]].into_iter().enumerate() { let vp = match valid(&ls) { Ok(v) => v, Err(e) => { println!("axis {i} {e:?}"); continue } };
        for r in [Revolution::Full, Revolution::Partial(2.0), Revolution::Partial(-0.7)] { let x = revolve(&vp, RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, r, tol()).map(|x| step(&x.body)).unwrap_or_else(|e| format!("{e}")); println!("axis {i} {:016x} {}", h(&x), if x.len() < 400 { &x } else { "" }); x.hash(&mut all); } }
    println!("profiles {n} bodies {lines} digest {:016x}", all.finish());
}
