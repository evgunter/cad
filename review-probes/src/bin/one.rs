use review_probes::*;
fn main() { let a: Vec<u64> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); let (s, i, j) = (a[0], a[1] as usize, a[2] as usize); let seed0 = 21u64; let eps = tol().get().eps;
    let mut rng = Rng(seed0 * 1_000_003 + s); let gap = [100.0 * eps, 1e-3, 0.05][rng.n(3)].max(100.0 * eps); let mut d = vec![]; let k = 1 + rng.n(3); let deep = 1 + rng.n(4);
    for i in 0..k { forest(&mut rng, (2.0 + 2.2 * i as f64, 0.3), 1.0, &[], deep, gap, &mut d); }
    println!("gap {gap:e} n {}", d.len()); for q in [i, j] { println!("loop {q} inside {:?}: {:?} area {}", d[q].inside, d[q].l, moments(&d[q].l).0); }
    for (w, ls) in [("ij", vec![d[i].l.clone(), d[j].l.clone()]), ("ji", vec![d[j].l.clone(), d[i].l.clone()]), ("i rev", vec![rev(&d[i].l), d[j].l.clone()])] { let p = profile::Profile::new(profile::SketchPlane::xy(), ls.iter().map(lp).collect()); match p.validate_recording(tol()) { Ok((v, r)) => { println!("{w}: {:?}", r.loops.iter().map(|x| x.inside.clone()).collect::<Vec<_>>()); println!("  extrude {:?}", sweep::extrude(&v, sweep::Extrusion::Distance { depth: 1.0, side: sweep::ExtrudeSide::Along, slide: geom_core::Vec2::new(0.0, 0.0) }, tol()).map(|x| topo::mass_properties(&x.body, tol(), topo::test_support::pinned_resolution(tol())).map(|m| m.enclosure.volume))); } Err(e) => println!("{w}: {e:?}") } }
}
