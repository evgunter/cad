//! Claim 10: cost against the number of loops. `plate`: one region, n holes (main can too). `word`: n regions with a hole each.
use review_probes::*; use sweep::*; use geom_core::*; use std::time::Instant;
fn main() {
    let max: usize = std::env::args().nth(1).map_or(1000, |s| s.parse().unwrap()); let cap: f64 = 12.0;
    for kind in ["plate", "word"] { let mut off = std::collections::BTreeSet::new(); for n in [50, 100, 200, 500, 1000] { if n > max { continue }
        let w = 32; let mut ls = vec![]; if kind == "plate" { ls.push(rect(0.5, -0.5, 65.0, 80.0)); }
        for i in 0..n { let (x, y) = (1.0 + 2.0 * (i % w) as f64, 2.0 * (i / w) as f64); ls.push(rect(x, y, 1.5, 1.5)); if kind == "word" { ls.push(rect(x + 0.5, y + 0.5, 0.5, 0.5)); } }
        if kind == "plate" { for i in 0..n { let (x, y) = (1.0 + 2.0 * (i % w) as f64, 2.0 * (i / w) as f64); ls.push(rect(x + 1.6, y + 0.5, 0.3, 0.5)); } }
        let mut run = |k: &'static str, f: &mut dyn FnMut() -> String| { if off.contains(k) { return; } let t = Instant::now(); let r = f(); let s = t.elapsed().as_secs_f64(); println!("{kind} n={n} loops={} {k}: {s:.3}s {r}", 0); if s * 4.0 > cap { off.insert(k); } };
        let mut vp = None; run("validate", &mut || { vp = Some(valid(&ls)); String::new() }); let Some(Ok(vp)) = vp else { println!("{kind} {n}: no profile"); continue };
        run("extrude", &mut || extrude(&vp, Extrusion::Distance { depth: 1.0, side: ExtrudeSide::Along, slide: Vec2::new(0.0, 0.0) }, tol()).map(|x| format!("faces {}", x.body.faces().count())).unwrap_or_else(|e| format!("{e}")));
        for (k, r) in [("full revolve", Revolution::Full), ("half revolve", Revolution::Partial(3.0))] { run(k, &mut || revolve(&vp, RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, r, tol()).map(|x| format!("solids {}", x.body.solids().count())).unwrap_or_else(|e| format!("{e}"))); }
    } }
}
