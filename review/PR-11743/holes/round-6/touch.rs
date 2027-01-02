//! An end face moved so that its new section of a spline wall crosses the roof at the corner and touches it farther along.
use geom_core::{Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{finished, loft_body_construction, prism_at};
use topo::{AtRestBody, FaceKey};
fn prism(ps: [(f64, f64); 4], z0: f64, h: f64, tol: Tol) -> AtRestBody<f64> {
    finished("prism", prism_at(ps.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(), z0, h, tol), tol)
}
fn main() {
    let tol = Tol::witness();
    let eps = tol.eps();
    // the wall y = w(z): up through 1.1 at the corner, down, and a second, lower hump
    let st = [(-1.0, 0.8), (-0.7, 1.15), (-0.4, 1.3), (0.0, 1.0), (0.4, 1.1), (0.7, 1.0), (1.0, 0.8)];
    let loops: Vec<_> = st.iter().map(|&(_, w)| vec![ProfileLoop::polygon([(-1.0, -1.0), (1.0, -1.0), (1.0, w), (-1.0, w)].map(|(x, y)| Point2::new(x, y)))]).collect();
    let places: Vec<_> = st.iter().map(|&(z, _)| SketchPlane::xy_at(Point3::new(0.0, 0.0, z))).collect();
    let whole = finished("loft", loft_body_construction::<f64>(&loops, &places, &sweep::LoftMatch::InOrder, 3, tol).unwrap().body, tol);
    // the second hump's height, off the wall itself
    let mut top = 0.0f64;
    for (f, _) in whole.faces() {
        if let Ok(geom::Surface::Nurbs(s)) = whole.face_surface(f) {
            let ((u0, u1), (v0, v1)) = (s.knot_values_u().domain(), s.knot_values_v().domain());
            let at = |a: f64, b: f64| s.eval(u0 + a * (u1 - u0), v0 + b * (v1 - v0));
            for swap in [false, true] {
                let y = |t: f64| { let p = if swap { at(0.5, t) } else { at(t, 0.5) }; if p.z > 0.15 && p.z < 0.65 && p.y > 0.9 { p.y } else { -9.0 } };
                let k = (0..4001).map(|i| f64::from(i) / 4000.0).max_by(|a, b| y(*a).total_cmp(&y(*b))).unwrap();
                let (mut a, mut b) = (k - 3e-4, k + 3e-4);
                for _ in 0..90 { let (m, n) = (a + (b - a) / 3.0, b - (b - a) / 3.0); if y(m) < y(n) { a = m } else { b = n } }
                top = top.max(y(0.5 * (a + b)));
            }
        }
    }
    println!("the hump's top {top}");
    // the roof y = top + 0.15 (x - 0.3): an end at x = 0.3 touches the hump, an end at 0.4 clears it
    for (zlo, zhi, name) in [(-0.9, 0.9, "the whole wall"), (-0.95, -0.2, "the first hump"), (-0.1, 0.25, "before the second")] {
      for c in [0.4, 0.2] {
        let body_at = |c: f64| {
            let roof = |x: f64| top + 0.15 * (x - 0.3);
            let keep = prism([(-0.9, -0.5), (c, -0.5), (c, roof(c)), (-0.9, roof(-0.9))], zlo, zhi - zlo, tol);
            topo::intersect(&whole, &keep, tol).map_err(|e| format!("{e:?}").chars().take(160).collect::<String>()).map(|r| finished("body", (*r.body().unwrap().body).clone(), tol))
        };
        let body = match body_at(c) { Ok(b) => b, Err(e) => { println!("{name} from {c}: no body {e}"); continue } };
        let face: FaceKey = body.faces().map(|(f, _)| f).find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if (frame.origin().x - c).abs() < 1e-9 && frame.axis().x.abs() > 0.99)).unwrap();
        let roof = body.faces().map(|(f, _)| f).find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().x.abs() > 0.05 && frame.axis().y.abs() > 0.9)).unwrap();
        for (what, moves) in [("end", vec![(face, 0.3 - c)]), ("end and roof", vec![(face, 0.3 - c - 0.01), (roof, 0.0015 / (1.0f64 + 0.15 * 0.15).sqrt())])] {
            { let on = if std::env::var("RVBEYOND").is_ok_and(|v| v == "0") { "off" } else { "on" };
                let mut b = (*body).clone();
                let got = if moves.len() == 1 {
                    topo::replace_face_offset(&mut b, face, moves[0].1, tol, geom_core::WorkAllowance::ONE).map(|_| ()).map_err(|e| format!("{e:?}"))
                } else {
                    let charts: Vec<_> = body.faces().map(|(f, _)| topo::ChartMove { faces: vec![f], distance: moves.iter().find(|m| m.0 == f).map_or(0.0, |m| m.1) }).collect();
                    topo::offset_surfaces_together(&mut b, &charts, geom_core::Band::linear(tol).unwrap(), tol, geom_core::WorkAllowance::ONE).map(|_| ()).map_err(|e| format!("{e:?}"))
                };
                match got {
                    Err(e) => println!("{name} from {c}, {what}, new rule {on}: refused {}", e.chars().take(260).collect::<String>()),
                    Ok(()) => {
                        let mut ps: Vec<_> = b.vertices().map(|(_, v)| *b.get_point(v.point).unwrap()).filter(|p| (p.x - c).abs() > 1e-6 && p.x > 0.0).collect();
                        ps.sort_by(|a, b| a.z.total_cmp(&b.z));
                        println!("{name} from {c}, {what}, new rule {on}: {:?}", ps.iter().map(|p| (p.x, p.y, p.z)).collect::<Vec<_>>());
                        if moves.len() == 1 && on == "on" { if let Ok(d) = body_at(0.3) {
                            let off = d.vertices().map(|(_, v)| *d.get_point(v.point).unwrap()).map(|q| ps.iter().map(|p| p.distance(q)).fold(f64::MAX, f64::min)).filter(|o| *o < 1e-3).fold(0.0, f64::max);
                            println!("   the cut's corners there within {:.1} eps", off / eps);
                        } else { println!("   no direct cut") } }
                    }
                }
            }
        }
      }
    }
}
