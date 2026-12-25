//! Review probe: walls of revolution, drilled, then combined with a tool.
//! `name; wall; pose; holes; tool; ops` : a hole or the tool is `s:az,x0,x1,y0,y1,reach` or `p:az,rho,x,y,reach`.
#![allow(dead_code, unused, clippy::all, unreachable_pub)]
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{at_rest, extruded, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, BooleanOp, BooleanResult};
type Solid = AtRestBody<f64>;
fn tol() -> Tol { Tol::witness() }
fn turned(at: &[(f64, f64, f64)]) -> Solid { at_rest(&revolved_about_y(at.iter().map(|&(r, y, q)| (Point2::new(r, y), q)).collect(), Revolution::Full, tol()), tol()) }
fn op(o: BooleanOp, a: &Solid, b: &Solid) -> Result<Solid, String> {
    let t0 = std::time::Instant::now(); let got = topo::boolean_op_with(o, a, b, topo::SweepStrategy::Realized, tol()); if std::env::var_os("TIMES").is_some() { eprintln!("T op {o:?} {:.1}s", t0.elapsed().as_secs_f64()); }
    match got { Ok(BooleanResult::Body(b)) => Ok(b.body), Ok(BooleanResult::Empty) => Err("EMPTY".into()), Err(e) => Err(format!("REFUSED {}", e.to_string().replace('\n', " ").chars().take(260).collect::<String>())) }
}
fn wall(k: &str) -> Solid {
    let (n, v) = k.split_once(':').unwrap_or((k, "0.55")); let b: f64 = v.parse().unwrap();
    match n {
        "pipe" => turned(&[(b, 0., 0.), (1., 0., 0.), (1., 2., 0.), (b, 2., 0.)]),
        "cup" => turned(&[(0., 0., 0.), (1., 0., 0.), (1., 2., 0.), (b, 2., 0.), (b, 0.3, 0.), (0., 0.3, 0.)]),
        "cone" => turned(&[(0.75, 0., 0.), (1.2, 0., 0.), (0.9, 2., 0.), (0.45, 2., 0.)]),
        "rod" => turned(&[(0., 0., 0.), (1., 0., 0.), (1., 2., 0.), (0., 2., 0.)]),
        "apex" => turned(&[(0., 0., 0.), (1.2, 0., 0.), (0., 2., 0.)]),
        "ball" => { let h = (1.0 - b * b).sqrt(); let half = (h / b).atan(); turned(&[(b, 1. - h, (half / 2.0).tan()), (b, 1. + h, 0.)]) }
        "sphere" => turned(&[(0., 0., 1.0), (0., 2., 0.)]),
        "torus" => turned(&[(1.0, 1. - b, 1.0), (1.0, 1. + b, 1.0)]),
        "bored" => { let c = extruded(sketch_from_axes(Point3::new(0., -1., 0.), Vec3::new(0., 0., 1.), Vec3::new(1., 0., 0.), tol()), vec![bulge_loop(vec![(Point2::new(-b, 0.), 1.0), (Point2::new(b, 0.), 1.0)])], 4., tol()); op(BooleanOp::Subtract, &wall("rod"), &at_rest(&c, tol())).unwrap() }
        "boredturned" => op(BooleanOp::Subtract, &wall("rod"), &turned(&[(0., -1., 0.), (b, -1., 0.), (b, 3., 0.), (0., 3., 0.)])).unwrap(),
        _ => panic!("wall {k}"),
    }
}
fn tool(t: &str) -> Solid { let mut p = t.split('+'); let mut a = tool1(p.next().unwrap()); for q in p { a = op(BooleanOp::Union, &a, &tool1(q)).unwrap(); } a }
fn tool1(t: &str) -> Solid {
    if let Some(v) = t.strip_prefix("w:") { let v: Vec<f64> = v.split(',').map(|x| x.parse().unwrap()).collect(); let at = |a: f64| { let (s, c) = a.to_radians().sin_cos(); (Point2::new(-3.0 * s, 3.0 * c), 0.0) };
        // sketch axes z, x: a point at azimuth a is (cos a, -sin a) in (x, z)
        return at_rest(&extruded(sketch_from_axes(Point3::new(0., v[2], 0.), Vec3::new(0., 0., 1.), Vec3::new(1., 0., 0.), tol()), vec![bulge_loop(vec![(Point2::new(0., 0.), 0.), at(v[1]), at(v[0])])], v[3] - v[2], tol()), tol()); }
    let (k, v) = t.split_once(':').unwrap(); let v: Vec<f64> = v.split(',').map(|x| x.parse().unwrap()).collect();
    let (outline, reach) = if k == "s" { (vec![(v[1], v[3], 0.), (v[2], v[3], 0.), (v[2], v[4], 0.), (v[1], v[4], 0.)], v[5]) } else { (vec![(v[2] - v[1], v[3], 1.0), (v[2] + v[1], v[3], 1.0)], v[4]) };
    let (s, c) = v[0].to_radians().sin_cos(); let along = Vec3::new(c, 0., -s); let up = Vec3::new(0., 1., 0.); let across = up.cross(along);
    let start = if reach > 1.5 { -2.0 } else { 0.0 };
    at_rest(&extruded(sketch_from_axes(Point3::origin() + along * start, across, up, tol()), vec![bulge_loop(outline.into_iter().map(|(x, y, q)| (Point2::new(x, y), q)).collect())], 2.0 - start, tol()), tol())
}
struct Tick(std::time::Instant);
impl Drop for Tick { fn drop(&mut self) { if std::env::var_os("TIMES").is_some() { eprintln!("T measured {:.1}s", self.0.elapsed().as_secs_f64()); } } }
fn meas(b: Result<Solid, String>) -> String {
    let b = match b { Ok(b) => b, Err(e) => return e };
    let t0 = std::time::Instant::now(); let _t = Tick(t0);
    if let Err(e) = topo::validate_geometric(&b, tol()) { return format!("INVALID {e:?}").chars().take(200).collect(); }
    let v = topo::test_support::pinned_volume("x", &b, tol()).volume;
    let m = if std::env::var_os("MESH").is_some() { match mesh::tessellate(&b, 5e-3, tol()) { Ok(m) => match mesh::validate::check_mesh(&m) { Ok(_) => " mesh ok".into(), Err(e) => format!(" BADMESH {e:?}").chars().take(160).collect::<String>() }, Err(e) => format!(" nomesh {e:?}").chars().take(120).collect() } } else { String::new() };
    format!("OK {v:.9}{m}")
}
fn one(l: &str) -> String {
    let f: Vec<&str> = l.split(';').map(str::trim).collect();
    let pose = |s: Solid| match f[2] { "m" => { let r = topo::Reflection::across(Point3::new(0.1, -0.2, 0.4), Vec3::new(1., 2., 3.), tol()).unwrap(); at_rest(&topo::mirror_body(&s, &r, tol()).unwrap(), tol()) }, _ => s };
    let mut w = pose(wall(f[1])); let mut out = String::new();
    for h in f[3].split_whitespace() { match op(BooleanOp::Subtract, &w, &pose(tool(h))) { Ok(b) => w = b, Err(e) => return format!("holes={e}") } }
    if let Some(k) = f[4].strip_prefix("k:") {
        let k: Vec<f64> = k.split(',').map(|x| x.parse().unwrap()).collect(); let n = Vec3::new(k[0], k[1], k[2]).normalize();
        out += &format!("holes={}", meas(Ok(w.clone())));
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match topo::split(&w, &topo::test_support::split_plane(Point3::new(0., 1., 0.) + n * k[3], n, tol()), tol()) {
            Ok(r) => [&r.above, &r.below].map(|p| match p { topo::SplitPart::Body(b) => meas(Ok(b.clone())), _ => "EMPTY".into() }),
            Err(e) => { let d = format!("REFUSED {}", format!("{e:?}").replace('\n', " ").replace('|', "/").chars().take(230).collect::<String>()); [d.clone(), d] } }));
        let [a, b] = r.unwrap_or_else(|_| ["PANIC".into(), "PANIC".into()]);
        return out + &format!(" | A={a} | B={b}");
    }
    let t = pose(tool(f[4]));
    out += &format!("holes={}", meas(Ok(w.clone())));
    for o in f[5].split_whitespace() {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| meas(match o { "D" => op(BooleanOp::Subtract, &w, &t), "E" => op(BooleanOp::Subtract, &t, &w), "I" => op(BooleanOp::Intersect, &w, &t), "J" => op(BooleanOp::Intersect, &t, &w), "U" => op(BooleanOp::Union, &w, &t), _ => op(BooleanOp::Union, &t, &w) })));
        out += &format!(" | {o}={}", r.unwrap_or_else(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(200).collect::<String>().replace('\n', " "))));
    }
    out
}
#[test]
fn sweep_walls() {
    let txt = std::fs::read_to_string(std::env::var("SHAPES").unwrap()).unwrap(); let ls: Vec<&str> = txt.lines().filter(|l| !l.is_empty()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0); let out = std::sync::Mutex::new(std::fs::File::create(std::env::var("OUT").unwrap()).unwrap());
    let jobs: usize = std::env::var("JOBS").ok().and_then(|j| j.parse().ok()).unwrap_or(4);
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|s| for _ in 0..jobs { std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= ls.len() { break; }
        let r = std::panic::catch_unwind(|| one(ls[i])).unwrap_or_else(|e| format!("holes=PANIC {}", e.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(200).collect::<String>().replace('\n', " ")));
        use std::io::Write as _; writeln!(out.lock().unwrap(), "{} {r}", ls[i].split(';').next().unwrap()).unwrap();
    }).unwrap(); });
    eprintln!("ZZ counts asked/agree/DIFFER/old silent/new silent/conflict/votes/thin/thin but in {:?}", topo::zz_counts());
}
