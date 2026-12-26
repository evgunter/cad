//! Review probes of the spheroid lane (PR 11524's reviewer).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::Surface;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use test_utils::fuzz::Rng;
use topo::Body;

/// Own oracle: distance from an inside (or just outside) point to the spheroid, by bisection.
pub(crate) fn dist(a: f64, c: f64, p: [f64; 3]) -> f64 {
    let (r, z) = (p[0].hypot(p[1]), p[2].abs());
    let f = |t: f64| (a * r / (a * a + t)).powi(2) + (c * z / (c * c + t)).powi(2) - 1.0;
    let m2 = a.min(c).powi(2);
    if f(0.0) >= 0.0 {
        let (mut lo, mut hi) = (0.0, 4.0 * a.max(c).powi(2));
        for _ in 0..200 { let m = 0.5 * (lo + hi); if f(m) > 0.0 { lo = m } else { hi = m } }
        return lo * (r / (a * a + lo)).hypot(z / (c * c + lo));
    }
    // s = m2 + t in (0, m2]
    let g = |s: f64| (a * r / ((a * a - m2) + s)).powi(2) + (c * z / ((c * c - m2) + s)).powi(2) - 1.0;
    let (mut lo, mut hi) = (0.0, m2);
    if !(g(1e-300_f64.max(m2 * 1e-18)) > 0.0) {
        // on the long axis inside the evolute
        let (l, m, x) = if a > c { (a, c, r) } else { (c, a, z) };
        if a == c { return a - r.hypot(z); }
        let foot = l * l * x / (l * l - m * m);
        return (foot - x).hypot(m * (1.0 - (foot / l).powi(2)).max(0.0).sqrt());
    }
    for _ in 0..200 { let m = 0.5 * (lo + hi); if g(m) > 0.0 { lo = m } else { hi = m } }
    let s = 0.5 * (lo + hi);
    (m2 - s) * (r / ((a * a - m2) + s)).hypot(z / ((c * c - m2) + s))
}

fn tri_off(a: f64, c: f64, t: [[f64; 3]; 3], n: usize) -> f64 {
    let mut w = 0.0f64;
    for i in 0..=n { for j in 0..=(n - i) {
        let (x, y) = (i as f64 / n as f64, j as f64 / n as f64);
        let q = [0, 1, 2].map(|k| t[0][k] * (1.0 - x - y) + t[1][k] * x + t[2][k] * y);
        w = w.max(dist(a, c, q));
    } }
    w
}

fn mesh_check(at: &str, body: &Body<f64>, delta: f64, stats: &mut Stats) {
    let tol = Tol::witness();
    let mesh = match crate::tessellate::tessellate_impl(body, delta, tol, None) {
        Ok((m, _)) => m,
        Err(e) => { stats.refused.push(format!("{at}: {e:?}")); return; }
    };
    assert_eq!(crate::validate::check_mesh(&mesh), Ok(()), "{at}");
    assert!(crate::validate::check_winding(&mesh).is_ok(), "{at}");
    let mut n = 0;
    let mut worst = 0.0f64;
    for patch in &mesh.patches {
        let Ok(&Surface::Spheroid { frame, radii }) = body.face_surface(patch.face) else { continue };
        let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
        for t in &patch.triangles {
            let pts = t.map(|i| mesh.positions[i as usize]);
            let loc = pts.map(|p| { let d = p - frame.origin(); [d.dot(frame.u_ref()), d.dot(frame.v_ref()), d.dot(frame.axis())] });
            let off = tri_off(a, c, loc, 6);
            let cert = crate::cert::cert_spheroid(frame, radii, pts);
            assert!(off <= cert * (1.0 + 1e-6) + 1e-12 * (a.max(c) + frame.origin().x.abs()+ frame.origin().y.abs()), "{at}: cert {cert} under {off}");
            worst = worst.max(off / delta);
            n += 1;
        }
    }
    assert!(n > 0, "{at}");
    stats.n += 1;
    stats.tris += n;
    if worst > stats.worst.0 { stats.worst = (worst, at.to_string()); }
    if worst < stats.least.0 { stats.least = (worst, at.to_string()); }
}
struct Stats { n: usize, tris: usize, worst: (f64, String), least: (f64, String), refused: Vec<String> }
impl Stats { fn new() -> Self { Stats { n: 0, tris: 0, worst: (0.0, String::new()), least: (9.0, String::new()), refused: vec![] } }
 fn say(&self, what: &str) { eprintln!("== {what}: {} meshed, {} triangles, worst {:?}, least-worst {:?}, refused {}", self.n, self.tris, self.worst, self.least, self.refused.len());
  for r in self.refused.iter().take(12) { eprintln!("   REFUSED {r}"); } } }

fn posed(b: &Body<f64>, axis: Vec3<f64>, turn: f64, by: Vec3<f64>) -> Body<f64> {
    let tol = Tol::witness();
    let r = topo::transform_rigid(b, &geom_core::test_support::rigid(&Affine3::rotation_about_axis(Point3::origin(), axis, turn), tol)).unwrap();
    topo::transform_rigid(&r, &geom_core::test_support::rigid(&Affine3::translation(by), tol)).unwrap()
}
fn centre(b: &Body<f64>) -> (Point3<f64>, Vec3<f64>) {
    b.faces().find_map(|(k, _)| match b.face_surface(k) { Ok(Surface::Sphere { frame, .. }) => Some((frame.origin(), frame.axis())), _ => None }).unwrap()
}
fn whole(r: f64, equator: bool, rev: Revolution<f64>) -> Body<f64> {
    let q = (PI / 8.0).tan();
    let v = if equator { vec![(Point2::new(0.0, -r), q), (Point2::new(r, 0.0), q), (Point2::new(0.0, r), 0.0)] } else { vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)] };
    revolved_about_y(v, rev, Tol::witness())
}
fn boolean(op: topo::BooleanOp, a: Body<f64>, b: Body<f64>) -> Option<Body<f64>> {
    let tol = Tol::witness();
    let fin = |b| topo::test_support::finished("operand", b, tol);
    match topo::boolean_op_with(op, &fin(a), &fin(b), topo::SweepStrategy::Realized, tol) { Ok(r) => r.body().map(|x| (*x.body).clone()), Err(e) => { eprintln!("bool refused: {:.120}", format!("{e:?}")); None } }
}
fn zone(r: f64, lo: f64, hi: f64, split: Option<f64>, rev: Revolution<f64>) -> Body<f64> {
    let b = whole(r, split.is_some(), rev);
    if lo <= -FRAC_PI_2 && hi >= FRAC_PI_2 { return b; }
    let y = |v: f64| if v <= -FRAC_PI_2 { -5.0 * r } else if v >= FRAC_PI_2 { 5.0 * r } else { r * v.sin() };
    let slab = sweep::test_support::brick::<f64>((-5.0 * r, 5.0 * r), (y(lo), y(hi)), (-5.0 * r, 5.0 * r), Tol::witness());
    boolean(topo::BooleanOp::Intersect, b, slab).unwrap()
}

fn random_faces(seed: u64, draws: usize, big: bool) {
    let mut rng = Rng::from_seed(seed);
    let mut st = Stats::new();
    for k in 0..draws {
        let mut lats = [rng.range(-FRAC_PI_2, FRAC_PI_2), rng.range(-FRAC_PI_2, FRAC_PI_2)];
        lats.sort_by(f64::total_cmp);
        let (mut lo, mut hi) = (lats[0], lats[1]);
        match k % 5 { 0 => lo = -FRAC_PI_2, 1 => hi = FRAC_PI_2, 2 => { lo = -FRAC_PI_2; hi = FRAC_PI_2 }, 3 => hi = (lo + 0.02).min(1.5), _ => {} }
        if hi - lo < 0.01 { continue; }
        let r = if big { rng.log_uniform(1e-3, 1e2) } else { 1.0 };
        let rev = if rng.unit() < 0.4 { Revolution::Full } else { Revolution::Partial(rng.range(0.05, 6.1)) };
        let split = (rng.unit() < 0.3).then(|| lo + (hi - lo) * rng.range(0.2, 0.8));
        let ratio = if k % 7 == 0 { 1.0 } else { rng.log_uniform(0.01, 100.0) };
        let what = format!("#{k} r {r:.3e} [{lo:.3},{hi:.3}] split {split:?} {rev:?} ratio {ratio:.3}");
        let b = zone(r, lo, hi, split, rev);
        let ax = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)).normalize();
        let b = if big { posed(&b, ax, rng.range(0.0, 3.0), ax * (r * rng.range(0.0, 50.0)).min(400.0)) } else { b };
        let b = topo::test_support::stretched_along(&b, centre(&b), ratio, Tol::witness());
        for part in [0.3, 0.03, rng.log_uniform(3e-3, 5.0)] {
            // keep counts moderate at the extreme ratios
            let d = part * r * ratio.min(1.0) ;
            let est = r * r * ratio.max(1.0).powi(2) / (d * r * ratio.min(1.0));
            if est > 1e5 { continue; }
            mesh_check(&format!("{what} δ/min {part:.4}"), &b, d, &mut st);
        }
    }
    st.say("random faces");
}
#[test] fn rp_random_faces_a() { random_faces(11, 40, false); }
#[test] fn rp_random_faces_b() { random_faces(12, 40, true); }
#[test] fn rp_random_faces_c() { random_faces(13, 40, true); }

/// Pockets (holes) and notches in a ball, cut in quarters at the axis; seam turned.
#[test]
fn rp_holes_and_seams() {
    let tol = Tol::witness();
    let mut st = Stats::new();
    for turn in [0.0, 0.7, -0.7, 2.5] {
        for (y0, y1) in [(-0.3, 0.4), (0.2, 0.9), (0.5, 5.0), (-5.0, 5.0), (-1.2, -0.9)] {
            let ball = posed(&zone(1.0, -FRAC_PI_2, FRAC_PI_2, None, Revolution::Full), Vec3::unit_y(), turn, Vec3::zero());
            let cutter = sweep::test_support::brick::<f64>((0.0, 5.0), (y0, y1), (0.0, 5.0), tol);
            let fin = |w, b| topo::test_support::finished(w, b, tol);
            let got = topo::boolean_op_with(topo::BooleanOp::Subtract, &fin("ball", ball), &fin("cutter", cutter), topo::SweepStrategy::Realized, tol);
            let body: Body<f64> = match got { Ok(r) => (*r.body().unwrap().body).clone(), Err(e) => { eprintln!("bool refused {turn} {y0} {e:?}"); continue } };
            let nfaces = body.faces().count(); let _ = nfaces;
            let rings: usize = body.faces().map(|(_, f)| f.rings.len()).sum();
            eprintln!("  turn {turn} cut {y0}..{y1}: {nfaces} faces, {rings} rings");
            for ratio in [1.0, 0.1, 10.0] {
                let b = topo::test_support::stretched_along(&body, centre(&body), ratio, tol);
                for part in [0.3, 0.03, 0.01] {
                    if ratio.max(1.0 / ratio) > 20.0 && part < 0.02 { continue }
                    mesh_check(&format!("turn {turn} cut {y0}..{y1} rings {rings} ratio {ratio} part {part}"), &b, part * ratio.min(1.0), &mut st);
                }
            }
        }
    }
    st.say("holes and seams");
}

/// The steps against (✦), a brute search, and the true distance.
#[test]
fn rp_steps() {
    let mut rng = Rng::from_seed(5);
    let tol = Tol::witness();
    let (mut worst_bound, mut worst_short, mut bad, mut hits) = (0.0f64, 1.0f64, 0, [0usize; 2]);
    let mut worst_true = 0.0f64;
    let mut subopt = 0.0f64;
    for k in 0..400_000 {
        let a = rng.log_uniform(1e-3, 1e3);
        let c = match k % 4 { 0 => a, 1 => a * (1.0 + 1e-15 * rng.range(-9.0, 9.0)), _ => a * rng.log_uniform(1e-2, 1e2) };
        let radii = geom::SpheroidRadii::fixture(a, c, tol);
        let d = a.min(c) * rng.log_uniform(1e-9, 10.0);
        let mut near: f64 = rng.range(0.0, FRAC_PI_2).cos();
        let mut far: f64 = match k % 7 { 0 => near * (1.0 - rng.log_uniform(1e-16, 1e-3)), 1 => 0.0, 2 => rng.log_uniform(1e-12, 1.0) * near, 3 => near, _ => near * rng.unit() };
        if k % 5 == 0 { near = 1.0; if k % 3 == 0 { far = 1.0 - rng.log_uniform(1e-16, 1e-6); } }
        if k % 97 == 0 { near = 0.0; far = 0.0; }
        far = far.min(near);
        let (hu, hv) = crate::sizing::spheroid_grid_steps(d, radii, (near, far));
        if !(hu > 0.0 && hv > 0.0) { bad += 1; if bad < 8 { eprintln!("BAD a {a:e} c {c:e} d {d:e} near {near:?} far {far:?}: {hu} {hv}"); } continue; }
        let (cu, cv) = (crate::sizing::turn_step(hu), crate::sizing::turn_step(hv));
        let s = |x: f64| 1.0 / (x / a / a + (1.0 - x) / c / c).sqrt();
        let spent = |x: f64, hu: f64, hv: f64| s(x) * (2.0 * (hv / 4.0).sin().powi(2) + x * (hu / 2.0).tan().powi(2) / 2.0) / d;
        let (x1, x0) = (near * near, far * far);
        for i in 0..=20 { let x = x0 + (x1 - x0) * i as f64 / 20.0; worst_bound = worst_bound.max(spent(x, cu, cv)); }
        if hv.is_finite() && hu < 3.0 { hits[0] += 1; worst_short = worst_short.min(spent(x1, hu, hv).max(spent(x0, hu, hv))); 
            let (p, q) = (2.0 * (hv / 4.0).sin().powi(2), (hu / 2.0).tan().powi(2) / 2.0);
            if k % 50 == 0 { for j in 1..400 { let q1 = q * 0.01 * j as f64 * 1.3; let p1 = (d / s(x1) - x1 * q1).min(d / s(x0) - x0 * q1); subopt = subopt.max(p1 * q1 / (p * q)); } } }
        if k % 40 == 0 {
            // true distance of random triangles in the box of the capped steps, centred in the window
            let (l0, l1) = (near.min(1.0).acos(), far.min(1.0).acos());
            let m = l0 + (l1 - l0) * rng.unit();
            let on = |u: f64, v: f64| [a * v.cos() * u.cos(), a * v.cos() * u.sin(), c * v.sin()];
            let pick = |rng: &mut Rng| on(if rng.unit() < 0.6 { cu * (rng.unit() < 0.5) as i32 as f64 } else { cu * rng.unit() }, (m + cv * if rng.unit() < 0.6 { if rng.unit() < 0.5 { 0.5 } else { -0.5 } } else { rng.range(-0.5, 0.5) }).clamp(-FRAC_PI_2, FRAC_PI_2));
            let t = [pick(&mut rng), pick(&mut rng), pick(&mut rng)];
            worst_true = worst_true.max(tri_off(a, c, t, 8) / d);
            hits[1] += 1;
        }
    }
    eprintln!("== steps: bound spent at most {worst_bound:.12}, uncapped spends at least {worst_short:.9}, product beaten by {subopt:.9}, worst true {worst_true:.6}, bad {bad}, hits {hits:?}");
}

/// The certificate on triangles of every shape, to 100:1.
#[test]
fn rp_cert() {
    let mut rng = Rng::from_seed(9);
    let tol = Tol::witness();
    let (mut worst, mut loose, mut what) = (0.0f64, 0.0f64, String::new());
    let mut lw = String::new();
    let mut under = 0;
    for k in 0..60_000 {
        let a = rng.log_uniform(1e-3, 1e3);
        let c = a * if k % 9 == 0 { 1.0 } else { rng.log_uniform(1e-2, 1e2) };
        let any = |rng: &mut Rng| loop { let v = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), rng.range(-1.0, 1.0)); if v.norm() > 0.1 { break v * (1.0 / v.norm()) } };
        let f = if k % 4 == 0 { Vec3::unit_z() } else { any(&mut rng) };
        let cap = rng.log_uniform(1e-5, 3.0);
        let mut g = f + any(&mut rng) * cap; g = g * (1.0 / g.norm());
        // third corner: free, or a sliver beside the first two, or two far
        let h = match k % 3 { 0 => f + any(&mut rng) * cap, 1 => (f * rng.unit() + g * rng.unit()) + any(&mut rng) * (cap * rng.log_uniform(1e-6, 1e-1)), _ => g + any(&mut rng) * (cap * rng.log_uniform(1e-6, 1e-1)) };
        if h.norm() < 1e-6 { continue }
        let h = h * (1.0 / h.norm());
        let (e0, z) = { let z = any(&mut rng); let x = any(&mut rng); let x = x - z * x.dot(z); if x.norm() < 0.1 { continue } (x * (1.0 / x.norm()), z) };
        let far = if k % 2 == 0 { 0.0 } else { a.max(c) * rng.log_uniform(1.0, 1e3) };
        let o = Point3::origin() + any(&mut rng) * far;
        let frame = geom::Frame::new(o, z, e0);
        let e1 = z.cross(e0);
        let loc = [f, g, h].map(|v| [a * v.x, a * v.y, c * v.z]);
        let tri = loc.map(|p| o + e0 * p[0] + e1 * p[1] + z * p[2]);
        let cert = crate::cert::cert_spheroid(frame, geom::SpheroidRadii::fixture(a, c, tol), tri);
        let off = tri_off(a, c, loc, 12);
        // the corners' own rounding, amplified by the ratio of the radii
        let slack = 1e-14 * (far + a.max(c)) * (a / c).max(c / a);
        if !(off <= cert * (1.0 + 1e-9) + slack) { under += 1; if under < 9 { eprintln!("UNDER k {k} a {a:e} c {c:e} cap {cap:e} far {far:e}: cert {cert:e} off {off:e} slack {slack:e}"); } }
        if off > 1e3 * slack {
            if off / cert > worst { worst = off / cert; what = format!("a {a:e} c/a {:.3} cap {cap:.2e}", c / a); }
            if cert / off > loose { loose = cert / off; lw = format!("a {a:e} c/a {:.3} cap {cap:.2e} cert/min {:.3}", c / a, cert / a.min(c)); }
        }
    }
    eprintln!("== cert: under {under}; closest off/cert {worst:.9} ({what}); loosest cert/off {loose:.3} ({lw})");
}

/// Is a sphere's unfolded piece unfolded on its spheroid (join.rs's claim)?
#[test]
fn rp_fold_claim() {
    let mut rng = Rng::from_seed(3);
    let tol = Tol::witness();
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    for (a, c) in [(1.0, 1.0), (1.0, 2.0), (1.0, 10.0), (10.0, 1.0)] {
        let sph = Surface::Sphere { frame, radius: geom::Radius::fixture(1.0, tol) };
        let sp = Surface::Spheroid { frame, radii: geom::SpheroidRadii::fixture(a, c, tol) };
        let (mut n, mut f, mut ex) = (0, 0, String::new());
        for _ in 0..200_000 {
            let m = rng.range(-1.2, 1.2);
            let h = 0.3;
            let uv = [0, 1, 2].map(|_| [rng.range(0.0, h), m + rng.range(-0.5, 0.5) * h]);
            let nrm = |s: &Surface<f64>| { let t = uv.map(|[u, v]| s.eval(u, v)); ((t[1] - t[0]).cross(t[2] - t[0]), t) };
            let fold = |s: &Surface<f64>| { let (q, t) = nrm(s); crate::validate::folded(s, geom_brep::FaceSense::ALONG, q, t, [false; 3]) };
            if !fold(&sph) { n += 1; if fold(&sp) { f += 1; if ex.is_empty() { ex = format!("{uv:?}"); } } }
        }
        eprintln!("== fold: a {a} c {c}: of {n} unfolded on the sphere {f} read folded on the spheroid; first {ex}");
    }
}

/// The memo: warm equals cold, and two spheroids that differ in one radius keep apart.
#[test]
fn rp_memo() {
    let tol = Tol::witness();
    let ball = zone(1.0, -0.5, 1.0, None, Revolution::Partial(2.0));
    let mut memo = crate::memo::PatchMemo::new();
    for ratio in [1.0, 2.0, 3.0, 2.0, 1.0, 0.5] {
        let b = topo::test_support::stretched_along(&ball, centre(&ball), ratio, tol);
        let cold = crate::tessellate::tessellate_impl(&b, 0.02, tol, None).unwrap().0;
        let warm = crate::tessellate::tessellate_impl(&b, 0.02, tol, Some(&mut memo)).unwrap().0;
        assert!(cold.positions.iter().zip(&warm.positions).all(|(p, q)| (p.x, p.y, p.z) == (q.x, q.y, q.z)) && cold.positions.len() == warm.positions.len());
        assert!(cold.patches.iter().zip(&warm.patches).all(|(p, q)| p.triangles == q.triangles));
        eprintln!("== memo ratio {ratio}: hits {}", memo.hits());
    }
}

/// Two lunes on two meridians, a shell with a cavity, and forced splits.
#[test]
fn rp_neighbours() {
    let tol = Tol::witness();
    let mut st = Stats::new();
    let mut lunes = whole(1.0, false, Revolution::Full);
    sweep::test_support::two_lunes(&mut lunes, tol);
    let shell = boolean(topo::BooleanOp::Subtract, whole(1.0, true, Revolution::Full), whole(0.6, false, Revolution::Full)).unwrap();
    let half = boolean(topo::BooleanOp::Subtract, shell.clone(), sweep::test_support::brick::<f64>((0.0, 5.0), (-5.0, 5.0), (0.0, 5.0), tol)).unwrap();
    for (n, b) in [("lunes", lunes), ("shell", shell), ("quartered shell", half)] {
        for ratio in [1.0, 0.1, 10.0, 0.03, 30.0] { for part in [0.3, 0.05, 0.02] {
            let s = topo::test_support::stretched_along(&b, centre(&b), ratio, tol);
            mesh_check(&format!("{n} ratio {ratio} part {part}"), &s, part * ratio.min(1.0), &mut st);
        } }
    }
    st.say("neighbours");
}

/// Every inside side split, on the sphere and on its spheroids.
#[test]
fn rp_forced_splits() {
    let tol = Tol::witness();
    for (n, b) in [("ball", whole(1.0, false, Revolution::Full)), ("wedge 1", whole(1.0, false, Revolution::Partial(1.0))), ("wedge 4", whole(1.0, true, Revolution::Partial(4.0))), ("cap", zone(1.0, 0.7, FRAC_PI_2, None, Revolution::Partial(2.0))), ("zone", zone(1.0, -0.5, 0.9, None, Revolution::Partial(2.0)))] {
        for ratio in [1.0, 2.0, 0.5, 10.0, 0.1] {
            let s = topo::test_support::stretched_along(&b, centre(&b), ratio, tol);
            let mut out = vec![];
            for part in [0.3, 0.1, 0.03, 0.01] {
                crate::join::tests::FORCED.with(|f| f.set(true));
                let r = crate::tessellate::tessellate_impl(&s, part * ratio.min(1.0), tol, None);
                crate::join::tests::FORCED.with(|f| f.set(false));
                out.push(match r { Ok((m, _)) => { assert_eq!(crate::validate::check_mesh(&m), Ok(())); "ok".to_string() } Err(e) => format!("{e:?}").chars().take(40).collect() });
            }
            eprintln!("== forced {n} ratio {ratio}: {out:?}");
        }
    }
}
