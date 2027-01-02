use rv11992lab::*;
#[cfg(not(feature = "head"))] fn main() {}
#[cfg(feature = "head")]
fn main() {
  std::panic::set_hook(Box::new(|i| eprintln!("PANIC {i}")));
  for kind in ALL.into_iter().filter(|k| std::env::args().nth(1).is_none_or(|a| a == format!("{k:?}"))) { let _ = big(move || {
    for half in [1e-9, 1e-7] { over(half, |s| {
      let k = |x: f64| Boxed::from_f64(x);
      let body = finished("b", round(kind, s), tol());
      let kept = held(&body, body.geometric().facts());
      let n = |h: &Vec<BTreeSet<EdgeKey>>| h.iter().map(BTreeSet::len).sum::<usize>();
      println!("{kind:?} ±{half:e} kept {} {}", n(&kept), say(&ask_geo(&body, &body.geometric(), 200)));
      let ax = |x: f64, y: f64, z: f64| UnitVec3::new(Vec3::new(k(x), k(y), k(z)), topo::InjectiveRead::Corner, Band::linear(tol()).unwrap()).unwrap();
      let o = Point3::new(k(0.0), k(0.0), k(0.0)); let far = Point3::new(k(700.0), k(-300.0), k(11.0));
      let rot = |p, a, t| Isometry::Proper(RigidMotion::rotation_about_axis(p, a, t).unwrap());
      let moves: Vec<(&str, Isometry<Boxed>)> = vec![
        ("quarter x", rot(o, UnitVec3::exact_x(), k(core::f64::consts::FRAC_PI_2))),
        ("quarterT x", Isometry::Proper(RigidMotion::turned(o, UnitVec3::exact_x(), Turns::quarters(1)))),
        ("0.3 about y", rot(o, UnitVec3::exact_y(), k(0.3))),
        ("1.1 skew", rot(o, ax(1.0, 2.0, 3.0), k(1.1))),
        ("box angle", rot(o, UnitVec3::exact_x(), k(0.7) + s)),
        ("box angle skew", rot(o, ax(1.0, 2.0, 3.0), k(0.7) + s)),
        ("far", rot(far, ax(1.0, 2.0, 3.0), k(1.1))),
        ("far box", rot(far, ax(1.0, 2.0, 3.0), k(1.1) + s)),
      ];
      for (name, iso) in &moves {
        let m = match body.moved_by(iso, tol()) { Ok(m) => m, Err(e) => { println!("  {name}: move ERR {}", format!("{e:?}").chars().take(150).collect::<String>()); continue } };
        let c = held(&m, m.geometric().facts());
        let fresh = topo::geometric(&m, tol());
        match fresh { Ok(g) => { let f = held(&m, g.facts()); println!("  {name}: carried {} same-as-src {} fresh {} | carried {} | fresh {}", n(&c), c == kept, n(&f), say(&ask_geo(&m, &m.geometric(), 200)), say(&ask_geo(&m, &g, 200))); }
          Err(e) => println!("  {name}: carried {} same {} fresh REFUSED {} | carried {}", n(&c), c == kept, format!("{e:?}").chars().take(140).collect::<String>(), say(&ask_geo(&m, &m.geometric(), 200))) }
        if let Ok(t) = m.moved_by(iso, tol()) { let c2 = held(&t, t.geometric().facts()); let f = topo::geometric(&t, tol()).map(|g| n(&held(&t, g.facts()))); println!("    twice: carried {} fresh {:?} | {}", n(&c2), f.map_err(|e| format!("{e:?}").chars().take(60).collect::<String>()), say(&ask_geo(&t, &t.geometric(), 200))); }
      }
    }) }
  }); }
}
