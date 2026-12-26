//! Claims 1, 2, 4: random forests of loops against my own tree and moments.
use review_probes::*; use sweep::*; use geom_core::*;
fn vol(b: &topo::AtRestBody<f64>) -> f64 { topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).unwrap().enclosure.volume }
fn main() {
    let n: usize = std::env::args().nth(1).map_or(200, |s| s.parse().unwrap()); let seed0: u64 = std::env::args().nth(2).map_or(1, |s| s.parse().unwrap());
    let eps = tol().get().eps; let (mut ok, mut refused, mut wrong, mut nl, mut nr, mut worst, mut swept) = (0, vec![], 0, 0, 0, 0f64, 0);
    let t0 = std::time::Instant::now(); let nest_only = std::env::args().nth(3).is_some();
    for s in 0..n {
        if t0.elapsed().as_secs() > 50 { println!("stopped at {s}"); break; }
        let mut rng = Rng(seed0 * 1_000_003 + s as u64); let gap = [100.0 * eps, 1e-3, 0.05][rng.n(3)].max(100.0 * eps);
        let mut d = vec![]; let k = 1 + rng.n(3); let deep = 1 + rng.n(4);
        for i in 0..k { forest(&mut rng, (2.0 + 2.2 * i as f64, 0.3), 1.0, &[], deep, gap, &mut d); }
        if d.len() > 60 { continue; }
        let ord = rng.shuffle(d.len()); let written: Vec<Lp> = ord.iter().map(|&i| d[i].l.clone()).collect();
        let p = profile::Profile::new(profile::SketchPlane::xy(), written.iter().map(lp).collect());
        let (vp, rec) = match p.validate_recording(tol()) { Ok(v) => v, Err(e) => { refused.push(format!("{s}: {e:?}").chars().take(220).collect::<String>()); continue } };
        ok += 1; nl += d.len(); nr += vp.regions().len();
        for (w, &i) in ord.iter().enumerate() { let mut got: Vec<usize> = rec.loops[w].inside.iter().map(|&j| ord[j]).collect(); got.sort(); let mut want = d[i].inside.clone(); want.sort(); if got != want { wrong += 1; println!("NEST WRONG seed {s} loop {i}: {got:?} want {want:?}"); } }
        // claim 9: any subset of a valid set passes; a refused set stays refused with a loop drawn round it all
        for _ in 0..3 { let sub: Vec<Lp> = written.iter().filter(|_| rng.u() < 0.6).cloned().collect(); if let Err(e) = valid(&sub) { println!("SUBSET WRONG {s} {e:?}"); } }
        { let mut bad = written.clone(); let (x, y, _) = d[0].l[0]; let t = eps; bad.push(rect(x + 40.0, y, 1.0, t)); let e1 = valid(&bad).is_err(); bad.push(rect(-60.0, -60.0, 160.0, 160.0)); let e2 = valid(&bad).is_err(); if !(e1 && e2) { println!("SLIVER WRONG {s} {e1} {e2}"); } }
        // regions and moments
        let regs = rec.regions().unwrap(); let (mut a, mut m) = (0.0, 0.0);
        for (i, x) in d.iter().enumerate() { let (aa, mm) = moments(&x.l); let sg = if x.inside.len() % 2 == 0 { 1.0 } else { -1.0 }; let _ = i; a += sg * aa.abs(); m += sg * mm.abs(); }
        if nest_only || d.len() > 25 { continue; } swept += 1;
        let chk = |w: &str, b: &topo::AtRestBody<f64>, want: f64, regs: usize| { let v = vol(b); let e = ((v - want) / want).abs(); if e > 1e-9 { println!("VOL WRONG {w} seed {s}: {v} want {want}"); }
            if let Err(e) = topo::validate_geometric(b, tol()) { println!("TIER3 {w} {s}: {e:?}") }
            if b.solids().count() != regs { println!("SOLIDS {w} {s}") } e };
        match extrude(&vp, Extrusion::Distance { depth: 1.5, side: ExtrudeSide::Along, slide: Vec2::new(0.0, 0.0) }, tol()) { Ok(x) => { worst = worst.max(chk("extrude", &x.body, 1.5 * a, regs.len())) } Err(e) => println!("EXTRUDE REFUSED {s}: {e}") }
        let ax = || RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
        for (w, r, th) in [("full", Revolution::Full, 6.283185307179586), ("half", Revolution::Partial(3.141592653589793), 3.141592653589793), ("neg", Revolution::Partial(-0.7), 0.7)] {
            match revolve(&vp, ax(), r, tol()) { Ok(x) => { worst = worst.max(chk(w, &x.body, th * m, regs.len())); } Err(e) => println!("REVOLVE {w} REFUSED {s}: {}", format!("{e}").chars().take(300).collect::<String>()) } }
    }
    println!("eps {eps:e}: validated {ok} loops {nl} regions {nr}; nest wrong {wrong}; swept {swept}; refused {}; worst rel vol {worst:e}; {:?}", refused.len(), t0.elapsed()); for r in refused.iter().take(6) { println!("  {r}"); }
}
