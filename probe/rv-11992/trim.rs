use rv11992lab::*; use topo::FinishedBody; use topo::boolean;
fn go<T: Decide + AtRestPolicy + CertifiedBounds + topo::CertifiedPolicy>(l: &str, s: T, turn: bool, cap: usize) { let k = T::from_f64; let o = Point3::new(k(0.0), k(0.0), k(0.0));
  let sk = UnitVec3::new(Vec3::new(k(1.0), k(2.0), k(3.0)), topo::InjectiveRead::Corner, Band::linear(tol()).unwrap()).unwrap();
  let sq = [(-0.025, -0.125), (0.225, -0.125), (0.225, 0.125), (-0.025, 0.125)].iter().map(|&(x, y)| (Point2::new(k(x), k(y)), k(0.0))).collect::<Vec<_>>();
  let m = RigidMotion::rotation_about_axis(o, sk, k(1.1)).unwrap(); let mv = |b: T::Finished| if turn { b.moved_by(&Isometry::Proper(m.clone()), tol()).unwrap() } else { b };
  let r = finished("r", round(Round::Rod, s), tol()); let e = finished("e", prism_at(sq, k(0.6), k(0.75), tol()), tol());
  let b = match boolean::subtract(&mv(r), &mv(e), tol()) { Ok(x) => topo::FinishedBody::into_body(x.body().unwrap().body.clone()), Err(e) => { println!("{l}: ERR {}", format!("{e:?}").chars().take(150).collect::<String>()); return } };
  let t = std::time::Instant::now(); println!("{l} operands turned {turn}: {} {:.1}s", match asked(&b, cap) { Ok(r) => say(&r), Err(e) => e }, t.elapsed().as_secs_f64()); }
fn main() { let cap: usize = std::env::args().nth(1).unwrap().parse().unwrap(); let _ = big(move || { for turn in [true] { for m in [0.0] { go::<f64>("f64", m, turn, cap); } for h in [1e-9, 1e-7] { over(h, |s| go(&format!("box ±{h:e}"), s, turn, cap)); } } }); }
