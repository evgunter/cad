//! Review probe: Booleans of cone bodies against posed boxes, held to an
//! independent slice quadrature, to additivity, and to later use.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{brick, finished};
use topo::{AtRestBody, BooleanError, BooleanResult};

type B = AtRestBody<f64>;
type V2 = (f64, f64);

fn tol() -> Tol { Tol::witness() }

/// A solid of revolution about y from a wall polyline `(r, y)`, bottom to top.
fn spun(wall: &[V2]) -> B {
    let (y0, y1) = (wall[0].1, wall[wall.len() - 1].1);
    let mut pts = vec![];
    if wall[0].0 > 0. { pts.push((0., y0)); }
    pts.extend_from_slice(wall);
    if wall[wall.len() - 1].0 > 0. { pts.push((0., y1)); }
    let lp = ProfileLoop::polygon(pts.into_iter().map(|(x, y)| Point2::new(x, y)));
    let vp = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
    let ax = sweep::RevolveAxis { origin: Point2::new(0., 0.), dir: geom_core::Vec2::new(0., 1.) };
    finished("spun", sweep::revolve(&vp, ax, sweep::Revolution::Full, tol()).unwrap().body, tol())
}
fn boxed(b: [V2; 3], m: Affine3<f64>) -> B {
    let raw = brick::<f64>(b[0], b[1], b[2], tol());
    finished("box", topo::transform_rigid(&raw, &geom_core::test_support::rigid(&m, tol())).unwrap(), tol())
}
fn moved(b: &B, m: Affine3<f64>) -> B {
    finished("moved", topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol())).unwrap(), tol())
}
fn rot(ax: Vec3<f64>, t: f64) -> Affine3<f64> { Affine3::rotation_about_axis(Point3::origin(), ax.normalize(), t) }
fn tr(x: f64, y: f64, z: f64) -> Affine3<f64> { Affine3::translation(Vec3::new(x, y, z)) }

// --- the reference: discs against a convex polygon, slice by slice ---
fn clip(poly: Vec<V2>, a: f64, b: f64, c: f64) -> Vec<V2> { // keep a x + b z <= c
    let f = |p: V2| a * p.0 + b * p.1 - c;
    let mut out = vec![];
    for i in 0..poly.len() {
        let (p, q) = (poly[i], poly[(i + 1) % poly.len()]);
        let (fp, fq) = (f(p), f(q));
        if fp <= 0. { out.push(p); }
        if (fp < 0. && fq > 0.) || (fp > 0. && fq < 0.) { let t = fp / (fp - fq); out.push((p.0 + t * (q.0 - p.0), p.1 + t * (q.1 - p.1))); }
    }
    out
}
fn disc_poly(r: f64, poly: &[V2]) -> f64 {
    let mut s = 0.;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let d = (b.0 - a.0, b.1 - a.1);
        let (qa, qb, qc) = (d.0 * d.0 + d.1 * d.1, a.0 * d.0 + a.1 * d.1, a.0 * a.0 + a.1 * a.1 - r * r);
        if qa == 0. { continue; }
        let disc = qb * qb - qa * qc;
        let (mut t0, mut t1) = (2., 2.);
        if disc > 0. { t0 = (-qb - disc.sqrt()) / qa; t1 = (-qb + disc.sqrt()) / qa; }
        let at = |t: f64| (a.0 + t * d.0, a.1 + t * d.1);
        let sec = |p: V2, q: V2| 0.5 * r * r * (p.0 * q.1 - p.1 * q.0).atan2(p.0 * q.0 + p.1 * q.1);
        let tri = |p: V2, q: V2| 0.5 * (p.0 * q.1 - p.1 * q.0);
        let (u, v) = (t0.clamp(0., 1.), t1.clamp(0., 1.));
        if disc <= 0. || u >= v { s += sec(a, b); } else {
            let (p, q) = (at(u), at(v));
            if u > 0. { s += sec(a, p); } s += tri(p, q); if v < 1. { s += sec(q, b); }
        }
    }
    s.abs()
}
fn quad(f: &dyn Fn(f64) -> f64, a: f64, b: f64, eps: f64) -> f64 {
    fn go(f: &dyn Fn(f64) -> f64, a: f64, fa: f64, b: f64, fb: f64, m: f64, fm: f64, w: f64, eps: f64, d: u32) -> f64 {
        let (l, r) = ((a + m) / 2., (m + b) / 2.); let (fl, fr) = (f(l), f(r));
        let (sl, sr) = ((m - a) / 6. * (fa + 4. * fl + fm), (b - m) / 6. * (fm + 4. * fr + fb));
        let e = sl + sr - w;
        if d == 0 || e.abs() < 15. * eps { return sl + sr + e / 15.; }
        go(f, a, fa, m, fm, l, fl, sl, eps / 2., d - 1) + go(f, m, fm, b, fb, r, fr, sr, eps / 2., d - 1)
    }
    let m = (a + b) / 2.; let (fa, fb, fm) = (f(a), f(b), f(m));
    go(f, a, fa, b, fb, m, fm, (b - a) / 6. * (fa + 4. * fm + fb), eps, 26)
}
fn wall_r(w: &[V2], y: f64) -> f64 {
    for k in w.windows(2) { if y >= k[0].1 && y <= k[1].1 { return k[0].0 + (k[1].0 - k[0].0) * (y - k[0].1) / (k[1].1 - k[0].1); } }
    0.
}
fn spun_volume(w: &[V2]) -> f64 { w.windows(2).map(|k| std::f64::consts::PI / 3. * (k[1].1 - k[0].1) * (k[0].0 * k[0].0 + k[0].0 * k[1].0 + k[1].0 * k[1].0)).sum() }
/// The overlap of the spun wall with the box `b` posed by `m`.
fn overlap(w: &[V2], b: [V2; 3], m: Affine3<f64>) -> f64 {
    let o = m.transform_point(Point3::origin());
    let ax = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|e| m.transform_point(Point3::origin() + e) - o);
    let rmax = w.iter().fold(0f64, |a, p| a.max(p.0));
    let area = |y: f64| {
        let r = wall_r(w, y);
        if r <= 0. { return 0.; }
        let g = 2. * rmax;
        let mut poly = vec![(-g, -g), (g, -g), (g, g), (-g, g)];
        for i in 0..3 { let n = ax[i]; let base = n.dot(o - Point3::origin());
            // lo <= n.p - base <= hi
            let k = base - n.y * y;
            poly = clip(poly, n.x, n.z, b[i].1 + k); if poly.len() < 3 { return 0.; }
            poly = clip(poly, -n.x, -n.z, -(b[i].0 + k)); if poly.len() < 3 { return 0.; }
        }
        disc_poly(r, &poly)
    };
    // break at the wall's stations and the box's corners
    let mut ys: Vec<f64> = w.iter().map(|p| p.1).collect();
    for i in 0..8 { let q = m.transform_point(Point3::new(if i & 1 == 0 { b[0].0 } else { b[0].1 }, if i & 2 == 0 { b[1].0 } else { b[1].1 }, if i & 4 == 0 { b[2].0 } else { b[2].1 })); ys.push(q.y); }
    let (lo, hi) = (w[0].1, w[w.len() - 1].1);
    ys.retain(|y| *y >= lo && *y <= hi); ys.sort_by(f64::total_cmp);
    let scale = spun_volume(w);
    ys.windows(2).filter(|k| k[1] - k[0] > 1e-14 * (hi - lo)).map(|k| {
        (0..8).map(|i| { let s = (k[1] - k[0]) / 8.; quad(&area, k[0] + s * i as f64, k[0] + s * (i + 1) as f64, 1e-12 * scale) }).sum::<f64>()
    }).sum()
}

fn op(k: usize, a: &B, b: &B) -> Result<BooleanResult<f64>, BooleanError> {
    match k { 0 => topo::union(a, b, tol()), 1 => topo::intersect(a, b, tol()), 2 => topo::subtract(a, b, tol()), _ => topo::subtract(b, a, tol()) }
}
fn measure(b: &B) -> Result<(f64, f64), String> {
    let m = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol())).map_err(|e| format!("{e:?}"))?.enclosure;
    Ok((m.volume, m.volume_pad))
}
fn short(e: &impl std::fmt::Debug) -> String { format!("{e:?}").chars().take(230).collect() }
fn mesh_volume(m: &mesh::Mesh) -> f64 {
    m.patches.iter().flat_map(|p| p.triangles.iter()).map(|t| { let q = |i: usize| m.positions[t[i] as usize] - Point3::origin(); q(0).dot(q(1).cross(q(2))) / 6. }).sum()
}
/// Later use of a built body. Returns what went wrong or refused.
fn used(label: &str, b: &B, v: f64, size: f64, far: bool, log: &mut Vec<String>) {
    match mesh::tessellate(b, 2e-3 * size, tol()) {
        Ok(m) => { if let Err(e) = mesh::validate::check_mesh(&m) { log.push(format!("BAD {label} check_mesh {}", short(&e))); }
            let mv = mesh_volume(&m); if (mv - v).abs() > 0.02 * size.powi(3) { log.push(format!("BAD {label} mesh volume {mv} vs {v}")); } }
        Err(e) => log.push(format!("refuse {label} mesh {}", short(&e))),
    }
    match step_export::step_string(b, &step_export::StepOptions::default(), tol()) {
        Ok(s) => match step_import::import_step(&s, &step_import::ImportOptions::default(), tol()) {
            Ok(step_import::StepImport::Solid { body, .. }) => match measure(&body) { Ok((w, p)) => if (w - v).abs() > p + 1e-7 * size.powi(3) { log.push(format!("BAD {label} step volume {w} vs {v}")); }, Err(e) => log.push(format!("BAD {label} step mass {e}")) },
            Ok(_) => log.push(format!("BAD {label} step kind")),
            Err(e) => log.push(format!("refuse {label} step-import {} || {e}", short(&e))),
        },
        Err(e) => log.push(format!("refuse {label} step-export {}", short(&e))),
    }
    if !far {
        let m = tr(0.3 * size, -0.2 * size, 0.1 * size) * rot(Vec3::new(1., 2., -0.5), 0.7);
        match topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol())) {
            Ok(q) => { let q = finished("moved result", q, tol()); let (w, p) = measure(&q).unwrap(); if (w - v).abs() > 2. * p + 1e-9 * size.powi(3) { log.push(format!("BAD {label} moved volume {w} vs {v}")); } }
            Err(e) => log.push(format!("refuse {label} move {}", short(&e))),
        }
    }
}

struct Case { name: String, wall: Vec<V2>, bx: [V2; 3], m: Affine3<f64>, g: Affine3<f64>, size: f64, heavy: bool }
fn run(c: &Case) -> (String, Vec<String>) {
    let mut log = vec![];
    let cone = moved(&spun(&c.wall), c.g);
    let bx = boxed(c.bx, c.g * c.m);
    let (va, vb) = (spun_volume(&c.wall), c.bx.iter().map(|k| k.1 - k.0).product::<f64>());
    let ab = overlap(&c.wall, c.bx, c.m);
    let want = [va + vb - ab, ab, va - ab, vb - ab];
    let mut line = String::new();
    let mut got = [None; 4];
    for k in 0..4 { for sw in 0..2 {
        if k >= 2 && sw == 1 { continue; }
        let (x, y) = if sw == 0 { (&cone, &bx) } else { (&bx, &cone) };
        let name = ["u", "i", "a-b", "b-a"][k];
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| op(k, x, y))) {
            Err(_) => { line += &format!(" {name}:PANIC"); log.push(format!("BAD {name}{sw} PANIC")); }
            Ok(Err(e)) => { line += &format!(" {name}:x"); log.push(format!("refuse {name}{sw} {}", short(&e))); }
            Ok(Ok(BooleanResult::Empty)) => { line += &format!(" {name}:empty"); if want[k].abs() > 1e-9 * c.size.powi(3) { log.push(format!("BAD {name}{sw} EMPTY want {}", want[k])); } else { got[k] = Some((0., 0.)); } }
            Ok(Ok(r)) => { let b = &r.body().unwrap().body;
                match measure(b) { Err(e) => log.push(format!("BAD {name}{sw} mass {e}")), Ok((v, p)) => {
                    let off = (v - want[k]).abs();
                    if off > p + 3e-9 * c.size.powi(3) { log.push(format!("BAD {name}{sw} volume {v} +- {p:e} want {} off {off:e}", want[k])); line += &format!(" {name}:WRONG"); } else { line += &format!(" {name}:ok"); }
                    if let Err(e) = topo::validate_geometric(b, tol()) { log.push(format!("BAD {name}{sw} tier3 {}", short(&e))); }
                    got[k] = Some((v, p));
                    if sw == 0 && c.heavy { used(name, b, v, c.size, false, &mut log); }
                } } }
        }
    } }
    if let [Some(u), Some(i), ..] = got { let e = (va + vb - u.0 - i.0).abs(); if e > u.1 + i.1 + 1e-9 * c.size.powi(3) { log.push(format!("BAD additivity {e:e}")); } }
    (line, log)
}
fn drive(cases: Vec<Case>) {
    std::panic::set_hook(Box::new(|i| eprintln!("PANIC {i}")));
    let next = std::sync::atomic::AtomicUsize::new(0);
    let tally = std::sync::Mutex::new(std::collections::BTreeMap::<String, usize>::new());
    let start = std::time::Instant::now();
    let budget: u64 = std::env::var("SECS").ok().and_then(|s| s.parse().ok()).unwrap_or(50);
    std::thread::scope(|s| for _ in 0..std::env::var("J").ok().and_then(|s| s.parse().ok()).unwrap_or(3) { s.spawn(|| loop {
        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        if i >= cases.len() || start.elapsed().as_secs() > budget { break; }
        let c = &cases[i];
        let t = std::time::Instant::now();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(c)));
        let (line, log) = r.unwrap_or_else(|_| (" SETUP PANIC".into(), vec!["BAD setup".into()]));
        let mut out = format!("{}:{line} [{:.1}s]\n", c.name, t.elapsed().as_secs_f64());
        for l in &log { out += &format!("      {l}\n"); }
        print!("{out}");
        let mut t = tally.lock().unwrap();
        *t.entry(line).or_default() += 1; *t.entry("cases".into()).or_default() += 1;
        *t.entry("BAD lines".into()).or_default() += log.iter().filter(|l| l.starts_with("BAD")).count();
    }); });
    println!("== {:?}", tally.lock().unwrap());
}
struct R(u64);
impl R {
    fn u(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn dir(&mut self) -> Vec3<f64> { Vec3::new(self.r(-1., 1.), self.r(-1., 1.), self.r(-1.0, 1.) + 1e-3).normalize() }
}
fn seed() -> R { R(std::env::var("SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9E3779B97F4A7C15)) }
fn sc(w: &[V2], k: f64) -> Vec<V2> { w.iter().map(|p| (p.0 * k, p.1 * k)).collect() }
fn sb(b: [V2; 3], k: f64) -> [V2; 3] { b.map(|p| (p.0 * k, p.1 * k)) }
fn id() -> Affine3<f64> { tr(0., 0., 0.) }

/// Hand poses, each with later use.
#[test]
fn hand() {
    let cone = vec![(1., 0.), (0., 1.)];
    let fr = vec![(0.5, 0.), (1., 1.)];
    let hour = vec![(1., -1.), (0.25, 0.), (1., 1.)];
    let big = 5.;
    let mut v = vec![];
    let mut add = |name: &str, wall: &[V2], bx: [V2; 3], m: Affine3<f64>| v.push(Case { name: name.into(), wall: wall.to_vec(), bx, m, g: id(), size: 1., heavy: true });
    let half = |x: f64| [(x, big), (-big, big), (-big, big)];
    add("cone x=.3", &cone, half(0.3), id());
    add("cone x=.95", &cone, half(0.95), id());
    add("frustum x=.3", &fr, half(0.3), id());
    add("frustum x=.7", &fr, half(0.7), id());
    add("hourglass x=.1", &hour, half(0.1), id());
    add("hourglass x=.4 two branches", &hour, half(0.4), id());
    add("corner on the vertex", &cone, [(0.3, big), (-big, 0.7), (-big, big)], id());
    add("corner on the vertex, below", &cone, [(0.3, big), (0.7, big), (-big, big)], id());
    add("edge at the vertex, z side", &cone, [(0.3, big), (-big, big), (0., big)], id());
    add("slab two hyperbolas", &cone, [(-0.3, 0.4), (-big, big), (-big, big)], id());
    add("bar near apex", &cone, [(-0.05, 0.05), (0.3, big), (-0.05, 0.07)], id());
    add("through base and apex region", &cone, [(-0.02, 0.3), (-big, big), (-0.01, 0.2)], id());
    add("quarter", &cone, [(0.2, big), (-big, big), (0.25, big)], id());
    add("bite", &cone, [(0.2, 0.5), (0.2, 0.6), (-0.1, 0.1)], id());
    drive(v);
}
/// Cuts at multiples of the half angle about one point of the wall.
#[test]
fn angles() {
    let mut v = vec![];
    for (i, al) in [10f64, 30., 45., 70.].into_iter().enumerate() {
        let t = al.to_radians().tan();
        let wall = vec![(t, 0.), (0., 1.)];
        for f in [0., 0.3, 0.9, 0.999, 0.999999, 1., 1.000001, 1.001, 1.1] {
            let m = tr(0.4 * t, 0.3, 0.) * rot(Vec3::unit_z(), f * al.to_radians());
            v.push(Case { name: format!("al {al} f {f} #{i}"), wall: wall.clone(), bx: [(0., 5.), (-5., 5.), (-5., 5.)], m, g: id(), size: 1., heavy: f == 0.9 || f == 1. });
        }
    }
    drive(v);
}
/// Random boxes at random poses, scales and places; the box axis kept along or
/// near the cone's axis so open conics are common.
#[test]
fn random() {
    let mut g = seed();
    let n: usize = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(400);
    let heavy = std::env::var("HEAVY").is_ok();
    let scale: f64 = std::env::var("SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1.);
    let far: f64 = std::env::var("FAR").ok().and_then(|s| s.parse().ok()).unwrap_or(0.);
    let mut v = vec![];
    for i in 0..n {
        let r = g.r(0.3, 1.5);
        let (wall, kind) = match i % 4 { 0 => (vec![(r, 0.), (0., 1.)], "cone"), 1 => (vec![(0.4 * r, 0.), (r, 1.)], "frustum"), 2 => { let k = g.r(0.05, 0.3); (vec![(r, -1.), (k, 0.), (g.r(0.4, 1.4), 1.)], "hourglass") }, _ => (vec![(0., 0.), (r, 0.6), (0.3 * r, 1.)], "bicone") };
        let m = tr(g.r(-0.5, 0.5) * r, g.r(0., 0.8), g.r(-0.5, 0.5) * r) * rot(g.dir(), match i % 3 { 0 => 0., 1 => g.r(0., 0.4), _ => g.r(0., 3.) }) * rot(Vec3::unit_y(), g.r(0., 6.28));
        let mut side = |w: f64| { let a = g.r(0.05, w); if g.u() < 0.3 { (-0.5 * a, 5.) } else { (-a * 0.5, a * 0.5) } };
        let bx = [side(1.5), side(2.), side(1.5)];
        let place = if far > 0. { tr(far, -0.7 * far, 0.4 * far) * rot(g.dir(), 1.) } else { rot(g.dir(), 0.9) };
        let m = { let o = m.transform_point(Point3::origin()) - Point3::origin(); Affine3::translation(o * (scale - 1.)) * m };
        v.push(Case { name: format!("rnd {i} {kind}"), wall: sc(&wall, scale), bx: sb(bx, scale), m, g: place, size: scale, heavy });
    }
    drive(v);
}
/// A hex blank cut down flat by flat, at a generic pose, held to a closed sum.
#[test]
fn hex() {
    for (k, scale) in [(0, 1.), (1, 1e-3), (2, 40.)] {
        let g = tr(0.3 * k as f64, 0.1, -2. * k as f64) * rot(Vec3::new(1., 0.3, -0.7), 0.8 * k as f64);
        let wall = sc(&[(1.35, 0.), (1.35, 0.6), (0.95, 1.)], scale);
        let mut body = moved(&spun(&wall), g);
        let mut want = spun_volume(&wall);
        for i in 0..6 {
            let bx = sb([(1., 5.), (-5., 5.), (-5., 5.)], scale);
            let m = rot(Vec3::unit_y(), i as f64 * std::f64::consts::FRAC_PI_3 + 0.137);
            want -= overlap(&wall, bx, m); // the flats' overlaps are disjoint: corners stand at 1.1547 < 1.35, so not disjoint; reported only
            match topo::subtract(&body, &boxed(bx, g * m), tol()) {
                Ok(r) => body = r.body().unwrap().body.clone(),
                Err(e) => { println!("hex {k} flat {i}: refuse {} || {e}", short(&e)); break; }
            }
            let (v, p) = measure(&body).unwrap();
            println!("hex {k} scale {scale} flat {i}: {v} +- {p:e}, naive {want}");
        }
        let mut log = vec![]; let (v, _) = measure(&body).unwrap(); used("hex", &body, v, scale, false, &mut log); for l in log { println!("   {l}"); }
        // closed: hexagon apothem 1 against the profile, per-point drop
        let f = |r: f64| r.powi(3) / 3. - 0.95 * r * r / 2.;
        let hexv = 6. * (std::f64::consts::FRAC_PI_6).tan() - 12. * quad(&|t| f(1. / t.cos()) - f(0.95), 0., std::f64::consts::FRAC_PI_6, 1e-14);
        println!("   closed form {} (scaled {})", hexv, hexv * scale.powi(3));
    }
}
/// A built body cut again across its own hyperbola edges.
#[test]
fn again() {
    let wall = vec![(1., 0.), (0., 1.)];
    let cone = spun(&wall);
    let va = spun_volume(&wall);
    for (n, d) in [("x=.3", 0.3), ("x=.05", 0.05)] {
        let first = [(d, 5.), (-5., 5.), (-5., 5.)];
        let base = topo::subtract(&cone, &boxed(first, id()), tol()).unwrap().body().unwrap().body.clone();
        for (w, b2, m2) in [
            ("z cut", [(-5., 5.), (-5., 5.), (0.2, 5.)], id()),
            ("x slab", [(-0.4, -0.2), (-5., 5.), (-5., 5.)], id()),
            ("tilted", [(0., 5.), (-5., 5.), (-5., 5.)], tr(0.0, 0.5, 0.) * rot(Vec3::unit_z(), 1.0)),
            ("lid", [(-5., 5.), (0.6, 5.), (-5., 5.)], id()),
            ("box over the edge", [(d - 0.1, d + 0.1), (0.2, 0.4), (-5., 5.)], id()),
            ("oblique", [(0., 5.), (-5., 5.), (-5., 5.)], tr(0.1, 0.4, 0.1) * rot(Vec3::new(0.3, 1., 0.4), 0.9) * rot(Vec3::unit_z(), 0.4)),
        ] {
            let other = boxed(b2, m2);
            let (vo, vbase) = (b2.iter().map(|k| k.1 - k.0).product::<f64>(), measure(&base).unwrap().0);
            let mut got = vec![];
            for k in 0..4 { match op(k, &base, &other) { Ok(r) => got.push(r.body().map_or(0., |b| { topo::validate_geometric(&b.body, tol()).unwrap(); measure(&b.body).unwrap().0 })), Err(e) => { got.push(f64::NAN); println!("   {n} {w} op {k}: {} || {e}", short(&e)); } } }
            println!("{n} {w}: u {} i {} a-b {} b-a {}; u+i-A-B {:e}, i+(a-b)-A {:e}, i+(b-a)-B {:e} (cone {va})", got[0], got[1], got[2], got[3], got[0] + got[1] - vbase - vo, got[1] + got[2] - vbase, got[1] + got[3] - vo);
        }
        for (w, o, nn) in [("x", Point3::new(-0.1, 0., 0.), Vec3::unit_x()), ("y", Point3::new(0., 0.4, 0.), Vec3::unit_y()), ("z", Point3::new(0., 0., 0.1), Vec3::unit_z()), ("obl", Point3::new(0., 0.3, 0.1), Vec3::new(0.2, 1., 0.3))] {
            let pl = topo::SplitPlane { origin: o, normal: geom_core::UnitVec3::new(nn, "r1", geom_core::Band::linear(tol()).unwrap()).unwrap() };
            match topo::split(&base, &pl, tol()) { Ok(_) => println!("{n} split {w}: ok"), Err(e) => println!("{n} split {w}: {} || {e}", short(&e)) }
        }
    }
}
/// The slab's intersection measured under rigid moves and resolutions.
#[test]
fn moved_mass() {
    let wall = vec![(1., 0.), (0., 1.)];
    for (nm, b) in [("slab", [(-0.3, 0.4), (-5., 5.), (-5., 5.)]), ("half", [(0.3, 5.), (-5., 5.), (-5., 5.)]), ("thin", [(-0.05, 0.4), (-5., 5.), (-5., 5.)])] {
        let want = overlap(&wall, b, id());
        let base = topo::intersect(&spun(&wall), &boxed(b, id()), tol()).unwrap().body().unwrap().body.clone();
        for t in [0., 0.7, 1.3, 2.9] {
            let m = tr(0.3, -0.2, 0.1) * rot(Vec3::new(1., 2., -0.5), t);
            let q = moved(&base, m);
            for res in [1e-3, 1e-5, 1e-7, 1e-8, 1e-9] {
                match topo::mass_properties(&q, tol(), topo::test_support::resolution(res)) {
                    Ok(r) => { let e = r.enclosure; println!("{nm} t {t} res {res:e}: {} +- {:e}, off {:e} {}", e.volume, e.volume_pad, e.volume - want, if (e.volume - want).abs() > e.volume_pad + 1e-11 { "OUTSIDE" } else { "" }) }
                    Err(e) => println!("{nm} t {t} res {res:e}: {}", short(&e)),
                }
            }
        }
    }
}
/// STEP round trip of cone bodies cut in each conic, and by a line pair.
#[test]
fn step() {
    let fr = vec![(0.5, 0.), (1., 1.)];
    let cone = vec![(1., 0.), (0., 1.)];
    for (nm, w, b, m) in [
        ("plain frustum", &fr, [(5., 6.), (-5., 5.), (-5., 5.)], id()),
        ("frustum ellipse", &fr, [(-5., 5.), (0., 5.), (-5., 5.)], tr(0., 0.5, 0.) * rot(Vec3::unit_z(), 0.2)),
        ("cone ellipse", &cone, [(-5., 5.), (0., 5.), (-5., 5.)], tr(0., 0.4, 0.) * rot(Vec3::unit_z(), 0.2)),
        ("frustum axis plane (lines)", &fr, [(0., 5.), (-5., 5.), (-5., 5.)], id()),
        ("frustum hyperbola", &fr, [(0.3, 5.), (-5., 5.), (-5., 5.)], id()),
        ("frustum parabola", &fr, [(0., 5.), (-5., 5.), (-5., 5.)], tr(0.5, 0.5, 0.) * rot(Vec3::unit_z(), -(0.5f64).atan())),
    ] {
        let r = topo::subtract(&spun(w), &boxed(b, m), tol());
        match r { Err(e) => println!("{nm}: boolean {}", short(&e)), Ok(r) => { let Some(x) = r.body() else { println!("{nm}: empty"); continue }; let v = measure(&x.body).unwrap().0; let mut log = vec![]; used(nm, &x.body, v, 1., false, &mut log); println!("{nm}: {v} {}", if log.is_empty() { "all fine".into() } else { log.join(" // ") }); } }
    }
}
/// Every edge the open conics leave, certified again at random rigid places.
#[test]
fn placed() {
    let mut g = seed();
    let n: usize = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(20);
    for al in [2f64, 5., 10., 30., 60., 80.] { for f in [0., 0.5, 0.9, 0.99, 1.] {
        let t = al.to_radians().tan();
        let wall = vec![(t, 0.), (0., 1.)];
        let m = tr(0.4 * t, 0.3, 0.) * rot(Vec3::unit_z(), f * al.to_radians());
        let bx = [(0., 5.), (-5., 5.), (-5., 5.)];
        for (nm, k) in [("i", 1), ("a-b", 2)] {
            let base = match op(k, &spun(&wall), &boxed(bx, m)) { Ok(r) => r.body().unwrap().body.clone(), Err(e) => { println!("al {al} f {f} {nm}: boolean {}", short(&e)); continue } };
            let (mut bad, mut boolbad, mut first, mut bfirst) = (0, 0, String::new(), String::new());
            for _ in 0..n {
                let p = tr(g.r(-1., 1.), g.r(-1., 1.), g.r(-1., 1.)) * rot(g.dir(), g.r(0., 3.1));
                let q = topo::transform_rigid(&base, &geom_core::test_support::rigid(&p, tol())).unwrap();
                if let Err(e) = topo::validate_geometric(&q, tol()) { bad += 1; if first.is_empty() { first = short(&e); } }
                match op(k, &moved(&spun(&wall), p), &boxed(bx, p * m)) { Ok(_) => {}, Err(e) => { boolbad += 1; if bfirst.is_empty() { bfirst = format!("{} || {e}", short(&e)); } } }
            }
            println!("al {al} f {f} {nm}: moved body fails tier 3 {bad}/{n} {first}; the Boolean at that place refuses {boolbad}/{n} {bfirst}");
        }
    } }
}
/// Near-parabolic cuts through a tall thin wall, a hair off the apex.
#[test]
fn near_parabola() {
    let mut tally = std::collections::BTreeMap::<String, u32>::new();
    let mut g = seed();
    for i in 0..400 {
        let al = [2f64, 10., 30., 45., 70.][i % 5].to_radians();
        let wall = vec![(al.tan(), 0.), (0., 1.)];
        let d = 10f64.powf(g.r(-5., -1.));
        let db = if i % 7 == 0 { 0. } else { 10f64.powf(g.r(-11., -6.)) * if g.u() < 0.5 { 1. } else { -1. } };
        // plane a distance d inside the apex, parallel to the +x generator turned by db
        let th = al + db; // the plane's in-plane axis direction leans outward by th
        let m = tr(0., 1. - d / th.sin().max(1e-9), 0.) * rot(Vec3::unit_z(), th);
        let bx = [(0., 5.), (-5., 5.), (-5., 5.)];
        let want = overlap(&wall, bx, m);
        let r = op(1, &spun(&wall), &boxed(bx, m));
        let key = match r { Err(e) => { let s = format!("{e:?}"); let k: String = s.chars().take(70).collect(); if k.starts_with("JoinDesync") || k.contains("nvariant") { println!("al {} d {d:e} db {db:e}: {} || {e}", al.to_degrees(), short(&e)); } k }
            Ok(r) => match r.body() { None => format!("empty (want {})", want > 1e-9), Some(b) => { let (v, p) = measure(&b.body).unwrap(); if (v - want).abs() > p + 3e-9 { println!("WRONG al {} d {d:e} db {db:e}: {v} +- {p:e} want {want} off {:e}", al.to_degrees(), v - want); "WRONG".into() } else { "ok".into() } } } };
        *tally.entry(key).or_default() += 1;
    }
    println!("== {tally:#?}");
}

/// Which placements: half-angle, plane tilt as a share of it (over 1 is an
/// ellipse, the control), and distance from the apex as a share of the slant.
#[test]
fn placed_map() {
    let mut g = seed();
    let n: usize = std::env::var("N").ok().and_then(|s| s.parse().ok()).unwrap_or(8);
    let poses: Vec<_> = (0..n).map(|_| tr(g.r(-1., 1.), g.r(-1., 1.), g.r(-1., 1.)) * rot(g.dir(), g.r(0., 3.1))).collect();
    for al in [2f64, 5., 10., 18., 30., 60., 75., 80.] {
        let mut line = format!("al {al:>2}:");
        for f in [0., 0.5, 0.9, 1., 1.1, 1.5] { for x in [0.05, 0.2, 0.4, 0.7] {
            let t = al.to_radians().tan();
            let wall = vec![(t, 0.), (0., 1.)];
            // through the wall point at height 1-x on the axis side: x·t/2 off the axis
            let m = tr(x * 0.5 * t, 1. - x, 0.) * rot(Vec3::unit_z(), f * al.to_radians());
            let bx = [(0., 5.), (-5., 5.), (-5., 5.)];
            let still = op(1, &spun(&wall), &boxed(bx, m)).is_ok();
            let bad = poses.iter().filter(|&&p| op(1, &moved(&spun(&wall), p), &boxed(bx, p * m)).is_err()).count();
            line += &format!(" {}{bad}", if still { "" } else { "x" });
        } line += " |"; }
        println!("{line}");
    }
}
/// The near-parabolic tally by distance and tilt, with the refusal's sentence.
#[test]
fn near_parabola_map() {
    for al in [10f64, 45., 70.] { for db in [0., 1e-10, 1e-9, 1e-8, 1e-7] { for sg in [1., -1.] { let mut line = format!("al {al} db {:e}:", sg * db);
        for d in [1e-5, 1e-4, 1e-3, 1e-2, 0.03, 0.1] {
            let a = al.to_radians(); let th = a + sg * db;
            let m = tr(0., 1. - d / th.sin(), 0.) * rot(Vec3::unit_z(), th);
            let wall = vec![(a.tan(), 0.), (0., 1.)];
            let r = op(1, &spun(&wall), &boxed([(0., 5.), (-5., 5.), (-5., 5.)], m));
            line += &match r { Ok(_) => " ok".to_string(), Err(e) => format!(" [{} || {}]", format!("{e:?}").chars().take(110).collect::<String>(), e.to_string().chars().take(160).collect::<String>()) };
        }
        println!("{line}"); } } }
}
#[test]
fn parabola_words() {
    let a = 45f64.to_radians();
    for x in [0.05, 0.1, 0.15, 0.2, 0.3] {
        let m = tr(x * 0.5, 1. - x, 0.) * rot(Vec3::unit_z(), a);
        match op(1, &spun(&[(1., 0.), (0., 1.)]), &boxed([(0., 5.), (-5., 5.), (-5., 5.)], m)) { Ok(_) => println!("x {x} ok"), Err(e) => println!("x {x} {e}\n   {:?}", format!("{e:?}").chars().take(1200).collect::<String>()) }
    }
}
/// `placed_map`'s cells by the refusal met, as drawn and at three places.
#[test]
fn placed_why() {
    let mut g = seed();
    let poses: Vec<_> = (0..3).map(|_| tr(g.r(-1., 1.), g.r(-1., 1.), g.r(-1., 1.)) * rot(g.dir(), g.r(0., 3.1))).collect();
    let why = |r: Result<BooleanResult<f64>, BooleanError>| match r { Ok(_) => "ok", Err(e) => { let s = format!("{e:?}"); if s.contains("ProbeSilent") { "tube" } else if s.contains("EnvelopeTerm") { "pcurve envelope" } else if s.contains("Coincidence(Section") { "coincidence" } else if s.contains("JoinDesync") { "desync" } else { "other" } } };
    for f in [0., 0.5, 0.9, 1.] {
        let (mut drawn, mut placed) = (std::collections::BTreeMap::<&str, u32>::new(), std::collections::BTreeMap::<&str, u32>::new());
        for al in [2f64, 5., 10., 18., 30., 60., 75., 80.] { for x in [0.05, 0.2, 0.4, 0.7] {
            let t = al.to_radians().tan();
            let wall = vec![(t, 0.), (0., 1.)];
            let m = tr(x * 0.5 * t, 1. - x, 0.) * rot(Vec3::unit_z(), f * al.to_radians());
            let bx = [(0., 5.), (-5., 5.), (-5., 5.)];
            *drawn.entry(why(op(1, &spun(&wall), &boxed(bx, m)))).or_default() += 1;
            for &p in &poses { *placed.entry(why(op(1, &moved(&spun(&wall), p), &boxed(bx, p * m)))).or_default() += 1; }
        } }
        println!("f {f}: as drawn {drawn:?}; at three places {placed:?}");
    }
}
