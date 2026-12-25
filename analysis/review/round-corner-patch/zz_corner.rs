//! Review probe: blends of prisms from a text file, one line each.
//! `name; plate|pocket; h; x,y,q x,y,q ..[ | hole loop]; r; f|c; T B t0 b1 u0 U ..; seed; pose`
#![allow(dead_code, unused, clippy::all, unreachable_pub)]
use geom_core::{Bounds, Point2, Point3, Tol, Vec3};
use profile::{SketchPlane, test_support::bulge_loop};
use sweep::blend::{chamfer_edges, fillet_edges};
use sweep::test_support::{assert_naming_totality, at_rest, extruded, sketch_from_axes};
use topo::{Body, EdgeKey, validate_geometric};
fn point(b: &Body<f64>, v: topo::VertexKey) -> Point3<f64> { *b.get_point(b.get_vertex(v).unwrap().point).unwrap() }
fn frame(pose: &str) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    if pose == "0" { return (Point3::new(0., 0., 0.), Vec3::new(1., 0., 0.), Vec3::new(0., 1., 0.)); }
    let p: Vec<f64> = pose.split(',').map(|x| x.parse().unwrap()).collect();
    let n = Vec3::new(p[0], p[1], p[2]).normalize(); let (u, v) = n.orthonormal_basis();
    (Point3::new(p[3], p[4], p[5]), u, v)
}
fn near_void(f: &[&str], a: (f64, f64, f64)) -> bool { let c: Vec<f64> = f[12].split(',').map(|x| x.parse().unwrap()).collect(); (a.0 - c[0]).abs() < 2.0 * c[3] && (a.1 - c[1]).abs() < 2.0 * c[3] }
fn one(l: &str, tol: Tol) -> String {
    let f: Vec<&str> = l.split(';').map(str::trim).collect();
    let (o, u, v) = frame(f[8]); let n = u.cross(v);
    let h: f64 = f[2].parse().unwrap(); let r: f64 = f[4].parse().unwrap();
    let loops: Vec<Vec<(f64, f64, f64)>> = f[3].split('|').map(|l| l.split_whitespace().map(|q| { let c: Vec<f64> = q.split(',').map(|x| x.parse().unwrap()).collect(); (c[0], c[1], c[2]) }).collect()).collect();
    let pr = |ls: &Vec<Vec<(f64, f64, f64)>>, z: f64, h: f64| extruded(sketch_from_axes(o + n * z, u, v, tol), ls.iter().map(|l| bulge_loop(l.iter().map(|&(x, y, q)| (Point2::new(x, y), q)).collect())).collect(), h, tol);
    let body = if f[1] == "pocket" {
        let block = vec![vec![(-9., -9., 0.), (9., -9., 0.), (9., 9., 0.), (-9., 9., 0.)]];
        let slab = at_rest(&pr(&block, -h - 1.0, h + 1.0 + h), tol); let tool = at_rest(&pr(&loops, 0., 2.0 * h), tol);
        at_rest(&topo::boolean::subtract(&slab, &tool, tol).unwrap().body().expect("a body").body, tol)
    } else { at_rest(&pr(&loops, 0., h), tol) };
    let body = if let Some(vd) = f.get(12).filter(|v| !v.is_empty()) {
        let c: Vec<f64> = vd.split(',').map(|x| x.parse().unwrap()).collect(); let q = c[3];
        let sq = vec![vec![(c[0] - q, c[1] - q, 0.), (c[0] + q, c[1] - q, 0.), (c[0] + q, c[1] + q, 0.), (c[0] - q, c[1] + q, 0.)]];
        at_rest(&topo::boolean::subtract(&body, &at_rest(&if c.len() > 4 { pr(&sq, c[4], c[2] + q - c[4]) } else { pr(&sq, c[2] - q, 2.0 * q) }, tol), tol).unwrap().body().expect("a body").body, tol)
    } else { body };
    let loc = |p: Point3<f64>| { let d = p - o; (d.dot(u), d.dot(v), d.dot(n)) };
    let near = |a: (f64, f64, f64), x: f64, y: f64| (a.0 - x).hypot(a.1 - y) < 1e-7 * (1.0 + x.abs() + y.abs());
    let verts: Vec<(f64, f64, f64)> = loops.concat();
    // each loop's sides with their mid points
    let mut sides = vec![]; for lp in &loops { for i in 0..lp.len() { let (a, b) = (lp[i], lp[(i + 1) % lp.len()]); let (dx, dy) = (b.0 - a.0, b.1 - a.1); sides.push((0.5 * (a.0 + b.0) + 0.5 * a.2 * dy, 0.5 * (a.1 + b.1) - 0.5 * a.2 * dx)); } }
    let mut all = topo::query::all_edges(&*body); all.sort_unstable();
    let want: Vec<&str> = f[6].split_whitespace().collect();
    let top = h; let mut edges = vec![];
    for &e in &all {
        let (a, b) = body.edge_vertices(e).unwrap(); let (a, b) = (loc(point(&body, a)), loc(point(&body, b)));
        let ed = body.get_edge(e).unwrap(); let c = body.get_curve_geom(ed.curve).unwrap().certified().unwrap(); let (t0, t1) = c.params(); let m = loc(c.carrier().mid_point(t0, t1));
        let tag = if (a.2 - b.2).abs() > 1e-7 { verts.iter().position(|w| near(a, w.0, w.1)).map(|i| ("U", format!("u{i}"))) }
            else { sides.iter().position(|w| near(m, w.0, w.1)).and_then(|i| if (a.2 - top).abs() < 1e-7 && f[1] != "pocket" { Some(("T", format!("t{i}"))) } else if a.2.abs() < 1e-7 { Some(("B", format!("b{i}"))) } else { None }) };
        let tag = if f.get(12).is_some_and(|v| !v.is_empty()) && (a.0 - b.0).hypot(a.1 - b.1).hypot(a.2 - b.2) < 0.021 || (f.get(12).is_some_and(|v| v.split(',').count() > 4) && tag.as_ref().is_some_and(|(k, _)| *k == "B") && near_void(&f, a)) { None } else { tag };
        if let Some((k, t)) = tag { if want.contains(&k) || want.contains(&t.as_str()) { edges.push(e); } }
    }
    let mut s: u64 = f[7].parse().unwrap(); for i in (1..edges.len()).rev() { s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); edges.swap(i, (s >> 33) as usize % (i + 1)); }
    let k = edges.len();
    let got = if f[5] == "f" { fillet_edges(&body, &edges, r, tol) } else { chamfer_edges(&body, &edges, r, tol) };
    match got {
        Err(e) => { let d = format!("{:?}", e.error); format!("ERR {k} {} // {}", d.chars().take(230).collect::<String>().replace('\n', " "), format!("{}", e.error).replace('\n', " ")) }
        Ok(out) => {
            if let Err(e) = validate_geometric(&out.body, tol) { return format!("INVALID {k} {e:?}").chars().take(400).collect(); }
            let named = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| assert_naming_totality(&body, &out, &edges, "x"))).is_ok();
            use geom_core::test_support::RawEnds as _;
            let vol = match topo::mass_properties(&out.body, tol, topo::test_support::pinned_resolution(tol)) { Ok(p) => { let p = p.enclosure; format!("{:.12} {:.1e}", 0.5 * (p.volume.lo() + p.volume.hi()), 0.5 * (p.volume.hi() - p.volume.lo()) + p.volume_pad) } Err(e) => format!("NOVOL {e:?}").chars().take(200).collect() };
            format!("OK {k} {vol} corners={} mitres={} faces={}{}", out.naming.corners.len(), out.naming.mitres.len(), out.body.faces().count(), if named { "" } else { " UNNAMED" })
        }
    }
}
#[test]
fn sweep_shapes() {
    let txt = std::fs::read_to_string(std::env::var("SHAPES").unwrap()).unwrap(); let ls: Vec<&str> = txt.lines().filter(|l| !l.is_empty()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0); let out = std::sync::Mutex::new(vec![String::new(); ls.len()]);
    let jobs: usize = std::env::var("JOBS").ok().and_then(|j| j.parse().ok()).unwrap_or(3);
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|s| for _ in 0..jobs { std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= ls.len() { break; }
        let r = std::panic::catch_unwind(|| one(ls[i], Tol::witness())).unwrap_or_else(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(300).collect::<String>().replace('\n', " ")));
        out.lock().unwrap()[i] = format!("{} {r}", ls[i].split(';').next().unwrap());
    }).unwrap(); });
    std::fs::write(std::env::var("OUT").unwrap(), out.into_inner().unwrap().join("\n") + "\n").unwrap();
}
