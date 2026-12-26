//! Review probe: prisms along `y` over a polygon in `(x, z)`, joined with or cut by tori about `y`.
//! `name; U|D; W; x,z x,z ..; R,r,x,z R,r,x,z ..; pose` : pose `0` or `nx,ny,nz,deg,tx,ty,tz`.
#![allow(dead_code, unused, clippy::all, unreachable_pub)]
use geom_core::{Affine3, Bounds, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{at_rest, extruded, finished, revolved_about_y, sketch_from_axes};
use topo::AtRestBody;
fn tol() -> Tol { Tol::witness() }
fn nums(s: &str) -> Vec<f64> { s.split(',').map(|x| x.trim().parse().unwrap()).collect() }
fn torus(big: f64, r: f64) -> AtRestBody<f64> { at_rest(&revolved_about_y(vec![(Point2::new(big, -r), 1.0), (Point2::new(big, r), 1.0)], Revolution::Full, tol()), tol()) }
fn moved(b: &AtRestBody<f64>, a: Affine3<f64>) -> AtRestBody<f64> { finished("moved", topo::transform_rigid(b, &geom_core::test_support::rigid(&a, tol())).unwrap(), tol()) }
fn one(l: &str) -> String {
    let f: Vec<&str> = l.split(';').map(str::trim).collect(); let w: f64 = f[2].parse().unwrap();
    let poly: Vec<Vec<f64>> = f[3].split_whitespace().map(nums).collect();
    let bar = extruded(sketch_from_axes(Point3::new(0., -w / 2., 0.), Vec3::new(0., 0., 1.), Vec3::new(1., 0., 0.), tol()), vec![bulge_loop(poly.iter().map(|p| (Point2::new(p[1], p[0]), 0.)).collect())], w, tol());
    let bar = at_rest(&bar, tol()); let mut tori: Option<AtRestBody<f64>> = None;
    macro_rules! took { ($e:expr) => { match $e { Ok(r) => match r.body() { Some(b) => b.body.clone(), None => return "EMPTY".into() }, Err(e) => return format!("REFUSED {}", format!("{e:?}").chars().take(160).collect::<String>().replace('\n', " ")) } } }
    for t in f[4].split_whitespace() { let t = nums(t); let at = moved(&torus(t[0], t[1]), Affine3::translation(Vec3::new(t[2], 0., t[3])));
        tori = Some(match tori { None => at, Some(was) => took!(topo::union(&was, &at, tol())) }); }
    let tori = tori.unwrap();
    let mut body = if f[1] == "U" { took!(topo::union(&tori, &bar, tol())) } else { took!(topo::subtract(&bar, &tori, tol())) };
    if f[5] != "0" { let p = nums(f[5]); body = moved(&body, Affine3::translation(Vec3::new(p[4], p[5], p[6])) * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(p[0], p[1], p[2]).normalize(), p[3].to_radians())); }
    let body = body.into_body();
    let n = *topo::test_support::rotate_shell_faces(&mut body.clone(), 0).iter().max().unwrap();
    if std::env::var_os("DUMP").is_some() { use std::io::Write as _; let mut f = std::fs::File::create(format!("{}/dump.{}", std::env::var("DUMP").unwrap(), l.split(';').next().unwrap())).unwrap();
        for (k, _) in body.faces() { match body.face_surface(k).unwrap() { geom::Surface::Plane { frame, .. } => { let (o, n) = (frame.origin(), frame.axis()); writeln!(f, "P {k:?} {:e} {:e} {:e} {:e} {:e} {:e}", o.x, o.y, o.z, n.x, n.y, n.z).unwrap(); } s => writeln!(f, "T {k:?} {s:?}").unwrap() } }
        for (v, p) in body.vertex_points() { writeln!(f, "V {:e} {:e} {:e} {}", p.x, p.y, p.z, body.faces_of_vertex(v).unwrap().iter().map(|k| format!("{k:?}")).collect::<Vec<_>>().join(" ")).unwrap(); } }
    let mut out = String::new();
    let step = std::env::var("STEP").ok().and_then(|s| s.parse().ok()).unwrap_or(1usize);
    for k in (0..n).step_by(step) {
        let mut b = body.clone(); topo::test_support::rotate_shell_faces(&mut b, k);
        let regions = topo::test_support::region_carries_of(&b, geom_core::Band::linear(tol()).unwrap()); let carried: usize = regions.iter().map(|(_, r)| r.iter().filter(|(_, c)| c.is_some()).count()).sum(); let all: usize = regions.iter().map(|(_, r)| r.len()).sum();
        let r = match topo::mass_properties(&finished("m", b, tol()), tol(), match std::env::var("RES") { Ok(r) => topo::test_support::resolution(r.parse().unwrap()), _ => topo::test_support::pinned_resolution(tol()) }) { Ok(m) => { let w = m.stop.word(); let e = m.enclosure; if std::env::var_os("PARTS").is_some() { use geom_core::test_support::RawEnds as _; let (q0, q1) = m.enclosure.quadrature.as_ref().map_or((0., 0.), |q| (q.volume.lo(), q.volume.hi())); use std::io::Write as _; let mut f = std::fs::OpenOptions::new().create(true).append(true).open(format!("{}/{}", std::env::var("PARTS").unwrap(), l.split(';').next().unwrap())).unwrap(); writeln!(f, "{k} {:e} {:e} {:e}", m.enclosure.closed.volume, q0, q1).unwrap(); }
            format!("{:.17e},{:.6e},{:.17e},{:.6e},{w}", e.volume, e.volume_pad, e.surface_area, e.area_pad) } Err(e) => format!("ERR {}", format!("{e:?}").chars().take(120).collect::<String>().replace([' ', '\n'], "_")) };
        out += &format!(" {k}:{carried}/{all}:{r}");
    }
    format!("OK{out}")
}
/// The interval scalar, home order alone.
fn one_iv(l: &str) -> String {
    use geom_core::Interval; use topo::FinishedBody as _;
    type T = Interval; let iv = T::from_f64;
    use geom_core::Real as _;
    let f: Vec<&str> = l.split(';').map(str::trim).collect(); let w: f64 = f[2].parse().unwrap(); let v3 = |x, y, z| Vec3::new(iv(x), iv(y), iv(z));
    let poly: Vec<Vec<f64>> = f[3].split_whitespace().map(nums).collect();
    let bar = at_rest(&extruded::<T>(sketch_from_axes(Point3::new(iv(0.), iv(-w / 2.), iv(0.)), v3(0., 0., 1.), v3(1., 0., 0.), tol()), vec![bulge_loop(poly.iter().map(|p| (Point2::new(iv(p[1]), iv(p[0])), iv(0.))).collect())], iv(w), tol()), tol());
    let tori: Vec<_> = f[4].split_whitespace().map(|t| { let t = nums(t); let a = at_rest(&sweep::test_support::revolved_about_y_at::<T>(vec![(Point2::new(iv(t[0]), iv(-t[1])), iv(1.0)), (Point2::new(iv(t[0]), iv(t[1])), iv(1.0))], Revolution::Full, tol()), tol());
        finished("moved", topo::transform_rigid(&a, &geom_core::test_support::rigid(&Affine3::translation(v3(t[2], 0., t[3])), tol())).unwrap(), tol()) }).collect();
    let mut it = tori.into_iter(); let mut acc = it.next().unwrap();
    for t in it { acc = match topo::union(&acc, &t, tol()) { Ok(r) => r.body().unwrap().body.clone(), Err(e) => return format!("REFUSED {}", format!("{e:?}").chars().take(160).collect::<String>().replace('\n', " ")) }; }
    let got = if f[1] == "U" { topo::union(&acc, &bar, tol()) } else { topo::subtract(&bar, &acc, tol()) };
    let body = match got { Ok(r) => r.body().unwrap().body.clone(), Err(e) => return format!("REFUSED {}", format!("{e:?}").chars().take(160).collect::<String>().replace('\n', " ")) };
    let body = if f[5] != "0" { let p = nums(f[5]); finished("moved", topo::transform_rigid(&body, &geom_core::test_support::rigid(&(Affine3::translation(v3(p[4], p[5], p[6])) * Affine3::rotation_about_axis(Point3::origin(), v3(p[0], p[1], p[2]).normalize(), iv(p[3].to_radians()))), tol())).unwrap(), tol()) } else { body };
    let regions = topo::test_support::region_carries_of(&body.clone().into_body(), geom_core::Band::linear(tol()).unwrap()); let carried: usize = regions.iter().map(|(_, r)| r.iter().filter(|(_, c)| c.is_some()).count()).sum(); let all: usize = regions.iter().map(|(_, r)| r.len()).sum();
    match topo::mass_properties(&body, tol(), topo::test_support::pinned_resolution(tol())) { Ok(m) => { use geom_core::test_support::RawEnds as _; let b = m.enclosure.volume_bracket(); let (lo, hi) = (b.lo(), b.hi()); format!("OK 0:{carried}/{all}:{:.17e},{:.6e},{:.17e},{:.6e},{}", 0.5 * (lo + hi), 0.5 * (hi - lo), m.enclosure.surface_area, m.enclosure.area_pad, m.stop.word()) } Err(e) => format!("ERR {}", format!("{e:?}").chars().take(200).collect::<String>().replace('\n', " ")) }
}
#[test]
fn sweep_pads() {
    let txt = std::fs::read_to_string(std::env::var("SHAPES").unwrap()).unwrap(); let ls: Vec<&str> = txt.lines().filter(|l| !l.is_empty()).collect();
    let next = std::sync::atomic::AtomicUsize::new(0); let out = std::sync::Mutex::new(std::fs::File::create(std::env::var("OUT").unwrap()).unwrap());
    let jobs: usize = std::env::var("JOBS").ok().and_then(|j| j.parse().ok()).unwrap_or(4);
    std::panic::set_hook(Box::new(|_| {}));
    std::thread::scope(|s| for _ in 0..jobs { std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, || loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if i >= ls.len() { break; }
        let r = std::panic::catch_unwind(|| if std::env::var_os("IV").is_some() { one_iv(ls[i]) } else { one(ls[i]) }).unwrap_or_else(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(200).collect::<String>().replace('\n', " ")));
        use std::io::Write as _; writeln!(out.lock().unwrap(), "{} {r}", ls[i].split(';').next().unwrap()).unwrap();
    }).unwrap(); });
}
