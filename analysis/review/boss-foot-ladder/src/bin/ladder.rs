//! Every drawn outline's whole top rim (and mouth, floor and foot) at a ladder of sizes: built or refused.
#[path = "../../drawn.rs"] mod drawn;
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::blend::{chamfer_edges, fillet_edges};
use sweep::test_support::{at_rest, extruded, sketch_from_axes};
fn main() {
    let tol = Tol::witness(); std::panic::set_hook(Box::new(|_| {}));
    let part: usize = std::env::args().nth(1).unwrap().parse().unwrap();
    for (k, (name, o)) in drawn::drawn().into_iter().enumerate() { if k % 2 != part { continue; } if std::env::var("NAME").is_ok_and(|n| !name.contains(&n)) { continue; } for turned in [false, true] { for kind in ["plate", "mouth", "floor", "foot"] {
        let (f, u, v) = if turned { let n = Vec3::new(0.3, -0.5, 0.8).normalize(); let u = n.cross(Vec3::new(0.2, 1.0, 0.1)).normalize(); (Point3::new(0.3, -0.2, 0.7), u, n.cross(u)) } else { (Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0)) };
        let n = u.cross(v);
        let slab = |o: &Vec<(f64, f64, f64)>, z: f64, h: f64| at_rest(&extruded(sketch_from_axes(f + n * z, u, v, tol), vec![bulge_loop(o.iter().map(|&(x, y, q)| (Point2::new(x, y), q)).collect())], h, tol), tol);
        let sq = vec![(-6.0, -6.0, 0.0), (7.0, -6.0, 0.0), (7.0, 7.0, 0.0), (-6.0, 7.0, 0.0)];
        let b = match kind { "plate" => slab(&o, -1.5, 3.0), "mouth" => { let m = topo::boolean::subtract(&slab(&sq, -1.5, 3.0), &slab(&o, -2.0, 4.0), tol).unwrap(); at_rest(&m.body().unwrap().body, tol) } "floor" => { let m = topo::boolean::subtract(&slab(&sq, -1.5, 6.0), &slab(&o, 1.5, 4.0), tol).unwrap(); at_rest(&m.body().unwrap().body, tol) } _ => { let m = topo::boolean::union(&slab(&sq, -1.5, 3.0), &slab(&o, 1.0, 4.0), tol).unwrap(); at_rest(&m.body().unwrap().body, tol) } };
        let es: Vec<_> = topo::query::all_edges(&b).into_iter().filter(|&e| { let (s, t) = b.edge_vertices(e).unwrap(); [s, t].iter().all(|&v| { let p = *b.get_point(b.get_vertex(v).unwrap().point).unwrap() - f; (p.dot(n) - 1.5).abs() < 1e-9 && p.dot(u).abs() < 5.0 && p.dot(n.cross(u)).abs() < 5.0 }) }).collect();
        for verb in ["fillet", "chamfer"] { let mut s = 0.02; while s < 1.4 {
            let r = catch_unwind(AssertUnwindSafe(|| if verb == "fillet" { fillet_edges(&b, &es, s, tol) } else { chamfer_edges(&b, &es, s, tol) }));
            println!("{name}|{kind}|{turned}|{verb}|{s:.4}|{}", match r { Err(_) => "PANIC".into(), Ok(Ok(_)) => "built".into(), Ok(Err(e)) => format!("{:.90}", format!("{:?}", e.error)) });
            s *= 1.1;
        } }
    } } }
}
