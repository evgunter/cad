//! Scenes read from RV_SCENE: `box name x0 x1 y0 y1 z0 z1` | `bar name sx sy sz ex ey ez len u1 v1 u2 v2` | `poly name z0 z1 x y x y ..`; `fold a b c` unions in that order, `orders` every order; `|` parts scenes.
use super::*;
use geom_core::{Tol, Vec3, Point3};
use crate::test_support_fixtures as fx;
type At = crate::AtRestBody<f64>;
fn perms(n: usize) -> Vec<Vec<usize>> { if n == 0 { return vec![vec![]]; } let mut o = vec![]; for p in perms(n - 1) { for k in 0..n { let mut q = p.clone(); q.insert(k, n - 1); o.push(q); } } o }
#[test]
fn scene() {
    let Ok(text) = std::env::var("RV_SCENE") else { return };
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    for sc in text.split('|') {
        let mut names: Vec<String> = vec![]; let mut solids: Vec<At> = vec![];
        for line in sc.split(';').map(str::trim).filter(|l| !l.is_empty()) {
            let w: Vec<&str> = line.split_whitespace().collect();
            let f = |i: usize| -> f64 { let s = w[i]; if let Some((a, b)) = s.split_once('~') { a.parse::<f64>().unwrap() + b.parse::<f64>().unwrap() * z } else { s.parse().unwrap() } };
            let made = match w[0] {
                "title" => { println!("SCN {}", &line[6..]); None }
                "box" => Some(fx::brick::<f64>((f(2), f(3)), (f(4), f(5)), (f(6), f(7)), tol)),
                "poly" => Some(fx::prism_z::<f64>(&(4..w.len()).step_by(2).map(|i| (f(i), f(i + 1))).collect::<Vec<_>>(), f(2), f(3), tol).body),
                "bar" => {
                    let e = Vec3::new(f(5), f(6), f(7)).normalize(); let s = Vec3::new(f(2), f(3), f(4));
                    let level = Vec3::new(0.0, 0.0, 1.0).cross(e).normalize(); let up = e.cross(level);
                    let mut b = Body::<f64>::new();
                    fx::prism_ops(&mut b, &[(0.0, 0.0), (f(9), f(10)), (f(11), f(12))], (0.0, f(8)), |x, y, w| Point3::origin() + (s + level * x + up * y + e * w), fx::FaceGeometry::Certified, tol);
                    fx::describe_as_intersections(&mut b, tol); Some(b)
                }
                "fold" | "orders" => {
                    let ords: Vec<Vec<usize>> = if w[0] == "orders" { perms(names.len()) } else { vec![w[1..].iter().map(|n| names.iter().position(|m| m == n).unwrap()).collect()] };
                    for o in ords {
                        let mut acc = solids[o[0]].clone(); let mut said = String::new(); let mut recs = String::new();
                        for &k in &o[1..] {
                            match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::union(&acc, &solids[k], tol))) {
                                Ok(Ok(r)) => { let b = r.body().unwrap(); recs = format!("{:?}", b.contacts()); acc = b.body.clone(); }
                                Ok(Err(e)) => { said = format!("REFUSED at {}: {}", names[k], format!("{e:?}").chars().take(330).collect::<String>()); break; }
                                Err(_) => { said = format!("PANIC at {}", names[k]); break; }
                            }
                        }
                        if said.is_empty() { let v = crate::mass_properties(&acc, tol, crate::test_support::resolution(1e-6)).unwrap().met().unwrap().volume; said = format!("ok {v:.9}"); }
                        println!("SCN   {} {said} [{}]", o.iter().map(|&i| names[i].as_str()).collect::<Vec<_>>().join(","), recs.chars().take(700).collect::<String>());
                    }
                    None
                }
                "join" => {
                    let i = |n: &str| names.iter().position(|m| m == n).unwrap();
                    let (a, b) = (i(w[2]), i(w[3]));
                    let r = crate::union(&solids[a], &solids[b], tol).unwrap().body().unwrap().body.clone();
                    for n in [w[2], w[3]] { let k = names.iter().position(|m| m == n).unwrap(); names.remove(k); solids.remove(k); }
                    names.push(w[1].to_owned()); solids.push(r);
                    None
                }
                x => panic!("{x}"),
            };
            if let Some(b) = made { names.push(w[1].to_owned()); solids.push(crate::finish(crate::Built::of(b), tol).expect("finished")); }
        }
    }
}
