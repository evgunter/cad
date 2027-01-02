// the fact through a later Boolean, a turned operand on each side
use rv11992lab::*; use topo::boolean;
#[cfg(not(feature = "head"))] fn main() {}
#[cfg(feature = "head")]
fn main() { let only = std::env::args().nth(1); let _ = big(move || for half in [1e-9, 1e-7] { over(half, |s| { let k = Boxed::from_f64; let o = Point3::new(k(0.0), k(0.0), k(0.0)); let band = Band::linear(tol()).unwrap();
  let sk = UnitVec3::new(Vec3::new(k(1.0), k(2.0), k(3.0)), topo::InjectiveRead::Corner, band).unwrap();
  let n = |h: &Vec<BTreeSet<EdgeKey>>| h.iter().map(BTreeSet::len).sum::<usize>();
  let sq = |c: f64, r: f64| [(c - r, -r), (c + r, -r), (c + r, r), (c - r, r)].iter().map(|&(x, y)| (Point2::new(k(x), k(y)), k(0.0))).collect::<Vec<_>>();
  let rod = finished("rod", round(Round::Rod, s), tol()); let side = finished("side", prism_at(sq(0.5, 0.125), k(0.3), k(0.25), tol()), tol()); let end = finished("end", prism_at(sq(0.1, 0.125), k(0.6), k(0.75), tol()), tol()); let cut = finished("cut", prism_at(sq(0.5, 0.25), k(0.6), k(0.75), tol()), tol());
  for (mn, iso) in [("still", None), ("quarter", Some(RigidMotion::turned(o, UnitVec3::exact_x(), Turns::quarters(1)))), ("1.1 skew", Some(RigidMotion::rotation_about_axis(o, sk, k(1.1)).unwrap())), ("box 0.7+s", Some(RigidMotion::rotation_about_axis(o, sk, k(0.7) + s).unwrap()))] { if only.as_deref().is_some_and(|m| m != mn) { continue; }
    let mv = |b: &AtRestBody<Boxed>| match &iso { Some(i) => b.moved_by(&Isometry::Proper(i.clone()), tol()).unwrap(), None => b.clone() };
    let r = mv(&rod); for (tn, t) in [("side", &side), ("end", &end), ("cut", &cut)] { let t = mv(t);
      for (on, res) in [("rod-tool", boolean::subtract(&r, &t, tol())), ("rod+tool", boolean::union(&r, &t, tol())), ("tool+rod", boolean::union(&t, &r, tol())), ("tool-rod", boolean::subtract(&t, &r, tol()))] {
        match res { Ok(x) => { let Some(x) = x.body() else { println!("±{half:e} {mn} {tn} {on}: empty"); continue }; let b: &AtRestBody<Boxed> = &x.body; let c = held(b, b.geometric().facts()); let f = topo::geometric(b, tol()).map(|g| held(b, g.facts())); let emb = say(&ask_geo(b, &b.geometric(), 400)); println!("±{half:e} {mn} {tn} {on}: kept {} fresh {:?} same {} | {}", n(&c), f.as_ref().map(|f| n(f)).map_err(|_| "ERR"), f.as_ref().is_ok_and(|f| *f == c), &emb); }
          Err(e) => println!("±{half:e} {mn} {tn} {on}: ERR {}", format!("{e:?}").chars().take(130).collect::<String>()) } } } } }) }); }
