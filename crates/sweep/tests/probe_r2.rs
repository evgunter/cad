//! Review probes for PR 10381 (r2). `CASES=<name-substring>` picks families.
#![allow(warnings, clippy::all, clippy::pedantic)]
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{ball_poled_z, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

#[derive(Clone, Debug)]
struct C {
    name: String,
    big: f64,
    thin: f64,
    off: f64,
    ang: f64, // degrees between axes
    sb: f64,
    st: f64,
    half: f64,
    reach: f64,
    through: bool,
    t: f64,
    scale: f64,
    far: f64,
    pose: bool,
    flip: bool,     // union(b, a)
    revolved: u8,   // bit0 big, bit1 thin
    open: Vec<usize>,
    openall: bool,
    dir_rev: bool, // thin sketched the other way along its axis
}
impl Default for C {
    fn default() -> Self {
        C { name: String::new(), big: 10., thin: 6., off: 0., ang: 90., sb: 0., st: 0., half: 30., reach: 30.,
            through: false, t: 1., scale: 1e-3, far: 0., pose: false, flip: false, revolved: 0, open: vec![], openall: false, dir_rev: false }
    }
}
fn moved(b: &Body<f64>, m: Affine3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let m = geom_core::test_support::rigid(&m, tol);
    finished("moved", topo::transform_rigid(b, &m).unwrap(), tol)
}
fn rot(axis: Vec3<f64>, by: f64) -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), axis, by)
}
fn rod(r: f64, z0: f64, z1: f64, revolved: bool, rev: bool) -> AtRestBody<f64> {
    let tol = Tol::witness();
    if revolved {
        let v = [(0.0, z0), (r, z0), (r, z1), (0.0, z1)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        let b = revolved_about_y(v, sweep::Revolution::Full, tol);
        let b = finished("rev rod", b, tol);
        return moved(&b, rot(Vec3::unit_x(), FRAC_PI_2)); // y -> z
    }
    let half = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
    if rev {
        let b = finished("rod", prism_at(half, -z1, z1 - z0, tol), tol);
        return moved(&b, rot(Vec3::unit_x(), PI));
    }
    finished("rod", prism_at(half, z0, z1 - z0, tol), tol)
}
fn unite(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    match topo::union(a, b, Tol::witness()) {
        Ok(BooleanResult::Body(u)) => Ok(u.body),
        Ok(o) => Err("union: not a body".into()),
        Err(e) => Err(format!("union: {}", trunc(&format!("{e:?}")))),
    }
}
fn trunc(s: &str) -> String {
    s.chars().take(700).collect()
}
fn volume(body: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure.volume
}
fn ends(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces().filter(|(k, _)| matches!(body.face_surface(*k), Ok(geom::Surface::Plane { .. }))).map(|(k, _)| k).collect()
}
/// union volume: big rod |z|<=half; arm(s) thin at angle `ang`, axis off by `off` in y.
fn vol(big: f64, half_lo: f64, half_hi: f64, thin: f64, off: f64, ang: f64, reaches: &[f64]) -> f64 {
    let n = 20000;
    let step = PI / n as f64;
    let mut v = PI * big * big * (half_lo + half_hi);
    for &reach in reaches {
        for i in 0..n {
            let (s, c) = ((i as f64 + 0.5) * step).sin_cos();
            let y = off + thin * c;
            v += 2.0 * (thin * s).powi(2) * (reach - (big * big - y * y).max(0.0).sqrt() / ang.sin()) * step;
        }
    }
    v
}
impl C {
    fn body(&self) -> Result<AtRestBody<f64>, String> {
        let k = self.scale;
        let a = moved(&rod(self.big * k, -self.half * k, self.half * k, self.revolved & 1 != 0, false), rot(Vec3::unit_z(), self.sb));
        let from = if self.through { -self.reach * k } else { 0.0 };
        let b = rod(self.thin * k, from, self.reach * k, self.revolved & 2 != 0, self.dir_rev);
        let m = Affine3::translation(Vec3::new(0.0, self.off * k, 0.0)) * rot(Vec3::unit_y(), self.ang.to_radians()) * rot(Vec3::unit_z(), self.st);
        let b = moved(&b, m);
        let u = if self.flip { unite(&b, &a) } else { unite(&a, &b) }?;
        if self.pose || self.far != 0.0 {
            let f = self.far;
            let mut m = Affine3::translation(Vec3::new(f, -0.7 * f, 0.4 * f));
            if self.pose {
                m = m * rot(Vec3::unit_x(), 0.7) * rot(Vec3::unit_y(), -1.1) * rot(Vec3::unit_z(), 0.37);
            }
            return Ok(moved(&u, m));
        }
        Ok(u)
    }
    /// Which end each plane face is: 0 big lo, 1 big hi, 2 arm +, 3 arm -.
    fn run(&self) -> String {
        let t0 = std::time::Instant::now();
        let r = catch_unwind(AssertUnwindSafe(|| self.go()));
        let r = match r {
            Ok(Ok(s)) => s,
            Ok(Err(s)) => s,
            Err(p) => {
                let m = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
                format!("PANIC {}", trunc(&m))
            }
        };
        format!("{:<34} {:6.1}s {}", self.name, t0.elapsed().as_secs_f64(), r)
    }
    fn go(&self) -> Result<String, String> {
        let tol = Tol::witness();
        let body = self.body()?;
        let k = self.scale;
        let a = self.ang.to_radians();
        let arms: Vec<f64> = if self.through { vec![self.reach, self.reach] } else { vec![self.reach] };
        let whole = vol(self.big * k, self.half * k, self.half * k, self.thin * k, self.off * k, a, &arms.iter().map(|x| x * k).collect::<Vec<_>>());
        let v0 = volume(&body);
        let un = (v0 - whole) / whole;
        let fs = ends(&body);
        let nfaces = fs.len();
        // find which end each is, by its area's rank is no use: open by index and identify by volume afterwards.
        let open: Vec<FaceKey> = if self.openall { fs.clone() } else { self.open.iter().map(|i| fs[*i]).collect() };
        // identify opened ends geometrically in the un-posed frame.
        let mut inset = [true; 4];
        if !open.is_empty() {
            let f = self.far;
            let mut m = Affine3::translation(Vec3::new(f, -0.7 * f, 0.4 * f));
            if self.pose { m = m * rot(Vec3::unit_x(), 0.7) * rot(Vec3::unit_y(), -1.1) * rot(Vec3::unit_z(), 0.37); }
            let posed = self.pose || f != 0.0;
            for o in &open {
                let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(*o) else { panic!() };
                let mut p = frame.origin();
                if posed { p = m.inverse().transform_point(p); }
                let d = Vec3::new(a.sin(), 0.0, a.cos());
                let v = p - Point3::origin();
                let along = v.dot(d) / k;
                let cands = [(v.z / k + self.half).abs(), (v.z / k - self.half).abs(), (along - self.reach).abs(), (along + self.reach).abs()];
                let i = (0..4).min_by(|x, y| cands[*x].total_cmp(&cands[*y])).unwrap();
                assert!(cands[i] < 1e-3, "{cands:?}");
                inset[i] = false;
            }
        }
        let t = self.t;
        let out = match topo::shell_open(&body, t * k, &open, tol) {
            Ok(o) => o.body,
            Err(e) => {
                return Err(format!("REFUSED(union rel {un:.1e}, ends {nfaces}) {}\n        | {e}", trunc(&format!("{e:?}"))));
            }
        };
        let val = topo::validate_geometric(&out, tol);
        let got = volume(&out);
        let e = |i: usize| if inset[i] { t } else { 0.0 };
        let arms_in: Vec<f64> = (0..arms.len()).map(|i| (self.reach - e(2 + i)) * k).collect();
        let cav = vol((self.big - t) * k, (self.half - e(0)) * k, (self.half - e(1)) * k, (self.thin - t) * k, self.off * k, a, &arms_in);
        let want = whole - cav;
        let rel = (got - want) / want;
        let bad = if rel.abs() > 1e-6 || val.is_err() { "*** WRONG" } else { "ok" };
        Ok(format!("{bad} rel {rel:.2e} union rel {un:.1e} valid {} open {inset:?}", val.is_ok()))
    }
}
fn d() -> C { C::default() }
fn cases() -> Vec<C> {
    let mut v = vec![];
    let mut p = |n: &str, c: C| v.push(C { name: n.into(), ..c });
    p("base", d());
    for ang in [75., 60., 45., 30.] {
        p(&format!("ang{ang}"), C { ang, half: 60., reach: 50., ..d() });
        p(&format!("ang{ang} off2 spin"), C { ang, off: 2., st: 1.0, half: 60., reach: 50., ..d() });
        p(&format!("ang{ang} through open"), C { ang, st: 0.7, half: 60., reach: 50., through: true, openall: true, ..d() });
    }
    for (r, t) in [(5.0, 1.0), (2.0, 0.5), (1.0, 0.3), (0.5, 0.2), (0.5, 0.05)] {
        p(&format!("ratio{r} t{t}"), C { thin: r, t, ..d() });
        p(&format!("ratio{r} t{t} spun off"), C { thin: r, t, st: 0.9, sb: 0.4, off: 1.5, ..d() });
    }
    for t in [0.001, 0.01, 0.1, 3.0, 5.0, 5.9, 5.99] {
        p(&format!("thick{t}"), C { t, ..d() });
        p(&format!("thick{t} spun"), C { t, sb: 0.5, st: 0.9, ..d() });
    }
    for s in [1e-5, 1e-4, 1e-2, 0.1] {
        p(&format!("scale{s}"), C { scale: s, st: 0.6, sb: 0.3, ..d() });
    }
    for f in [0.1, 1.0, 10.0, 100.0] {
        p(&format!("far{f}"), C { far: f, ..d() });
        p(&format!("far{f} pose"), C { far: f, pose: true, st: 0.6, off: 1.0, ..d() });
    }
    for o in [vec![0], vec![1], vec![2], vec![0, 1], vec![0, 2], vec![1, 2], vec![0, 1, 2]] {
        p(&format!("open{o:?}"), C { open: o.clone(), pose: true, st: 0.5, ..d() });
    }
    for rv in [1u8, 2, 3] {
        p(&format!("revolved{rv}"), C { revolved: rv, ..d() });
        p(&format!("revolved{rv} spun open"), C { revolved: rv, st: 0.8, sb: 0.3, openall: true, ..d() });
    }
    p("dirrev", C { dir_rev: true, ..d() });
    p("dirrev open", C { dir_rev: true, st: 0.8, openall: true, ..d() });
    p("flip", C { flip: true, ..d() });
    p("flip off open", C { flip: true, off: 2., st: 1., openall: true, ..d() });
    // near-equal, both sides of equality
    for r in [9.0, 9.9, 9.99, 9.999, 9.99999, 10.0, 10.00001, 10.001, 10.01, 10.1, 11.0] {
        for (tag, st) in [("s0", 0.0), ("s.4", 0.4)] {
            p(&format!("near{r} {tag}"), C { thin: r, st, half: 40., reach: 40., through: true, ..d() });
        }
    }
    // walls that close: gap between loops a wall apart; off axis near tangency
    for off in [3.0, 3.9, 3.99, 4.0] {
        p(&format!("edge-off{off}"), C { off, st: 0.8, ..d() });
        p(&format!("edge-off{off} through"), C { off, st: 0.8, through: true, ..d() });
    }
    // spin sweep: generic seams
    for i in 0..12 {
        let st = 0.13 + 0.26 * i as f64;
        p(&format!("spin{i} st{st:.2} off2"), C { off: 2.0, st, ..d() });
        p(&format!("spinB{i} sb{st:.2}"), C { sb: st, st: 0.3, thin: 5., ..d() });
    }
    v
}
#[test]
fn probes() {
    let pick = std::env::var("CASES").unwrap_or_default();
    let picks: Vec<&str> = pick.split(',').collect();
    std::panic::set_hook(Box::new(|_| {}));
    let todo: Vec<C> = cases().into_iter().filter(|c| picks.iter().any(|p| c.name.starts_with(p))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(c) = todo.get(i) else { break };
                println!("{}", c.run());
            });
        }
    });
}

// ---- second set: single-wall offsets, cut and glued bodies, mitres.
fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let k = 1e-3;
    let b: Body<f64> = sweep::test_support::brick((x.0 * k, x.1 * k), (y.0 * k, y.1 * k), (z.0 * k, z.1 * k), tol);
    finished("box", b, tol)
}
fn op(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let r = match what { "sub" => topo::subtract(a, b, tol), "int" => topo::intersect(a, b, tol), _ => topo::union(a, b, tol) };
    match r {
        Ok(BooleanResult::Body(u)) => Ok(u.body),
        Ok(_) => Err(format!("{what}: no body")),
        Err(e) => Err(format!("{what}: {}", trunc(&format!("{e:?}")))),
    }
}
fn walls(b: &Body<f64>, r: f64) -> Vec<FaceKey> {
    b.faces().filter(|(k, _)| match b.face_surface(*k) { Ok(geom::Surface::Cylinder { radius, .. }) => (radius.get() - r).abs() < 1e-7, _ => false }).map(|(k, _)| k).collect()
}
fn report(got: f64, want: f64, valid: bool) -> String {
    let rel = (got - want) / want;
    format!("{} rel {rel:.2e} valid {valid}", if rel.abs() > 1e-6 || !valid { "*** WRONG" } else { "ok" })
}
/// `c` with the walls grown by each step in turn; radii after against the integral.
fn grow(c: &C, steps: &[(bool, f64)]) -> Result<String, String> {
    let tol = Tol::witness();
    let k = c.scale;
    let mut body: Body<f64> = (*c.body()?).clone();
    let (mut big, mut thin) = (c.big, c.thin);
    for (i, (is_big, by)) in steps.iter().enumerate() {
        let r = if *is_big { &mut big } else { &mut thin };
        let fs = walls(&body, *r * k);
        if fs.is_empty() { return Err("no wall".into()); }
        topo::replace_faces_offset(&mut body, &fs, by * k, tol).map_err(|e| format!("step {i} REFUSED {}\n        | {e}", trunc(&format!("{e:?}"))))?;
        *r += by;
    }
    let out = finished("grown", body, tol);
    let valid = topo::validate_geometric(&out, tol).is_ok();
    let a = c.ang.to_radians();
    let arms: Vec<f64> = if c.through { vec![c.reach * k; 2] } else { vec![c.reach * k] };
    let want = vol(big * k, c.half * k, c.half * k, thin * k, c.off * k, a, &arms);
    Ok(report(volume(&out), want, valid))
}
fn shelled(body: &AtRestBody<f64>, t: f64, want: f64) -> Result<String, String> {
    let tol = Tol::witness();
    match topo::shell(body, t, tol) {
        Ok(o) => Ok(report(volume(&o.body), want, topo::validate_geometric(&o.body, tol).is_ok())),
        Err(e) => {
            let mut at = String::new();
            if let topo::ShellError::Face { error, .. } = &e {
                if let topo::ReplaceFaceError::CornerSection { vertex, edge, .. } = &**error {
                    let p = body.vertex_points().find(|(k, _)| k == vertex).map(|(_, p)| p);
                    at = format!(" vertex at {p:?}");
                    for v in body.edge_views() {
                        let (s, z) = (v.key(), v.certified());
                        if let Some(c) = z {
                            let (a, b) = c.params();
                            let near = p.is_some_and(|p| c.carrier().eval(a).distance(p) < 1e-8 || c.carrier().eval(b).distance(p) < 1e-8);
                            if near || s == *edge { at += &format!("\n          {s:?} {} {} from {:?} to {:?}", if s == *edge { "NAMED" } else { "" }, match c.carrier() { geom::Curve3::Line(_) => "line", geom::Curve3::Nurbs(_) => "nurbs", geom::Curve3::Periodic(_) => "periodic", _ => "conic" }, c.carrier().eval(a), c.carrier().eval(b)); }
                        }
                    }
                }
            }
            Err(format!("REFUSED {}\n        | {e}{at}", trunc(&format!("{e:?}"))))
        }
    }
}
fn verts_on_two(b: &Body<f64>) -> String {
    format!("V{} E{} F{}", b.vertices().count(), b.edges().count(), b.faces().count())
}
type F = Box<dyn Fn() -> Result<String, String> + Send + Sync>;
fn more() -> Vec<(String, F)> {
    let mut v: Vec<(String, F)> = vec![];
    let tee = |thin: f64, off: f64, st: f64, through: bool| C { thin, off, st, through, ..d() };
    for (n, c) in [("tee", tee(6., 0., 0., false)), ("off", tee(6., 2., 1., false)), ("cross", tee(5., 1., 0.7, true)), ("ang", C { ang: 55., half: 60., reach: 50., ..tee(5., 1., 0.7, true) }), ("near", tee(9.5, 0., 0.4, true))] {
        for (sn, steps) in [
            ("big+1", vec![(true, 1.0)]), ("big-1", vec![(true, -1.0)]), ("thin+1", vec![(false, 1.0)]), ("thin-1", vec![(false, -1.0)]),
            ("big+5", vec![(true, 5.0)]), ("thin-3", vec![(false, -3.0)]), ("big-3", vec![(true, -3.0)]),
            ("b-1t-1", vec![(true, -1.0), (false, -1.0)]), ("t-1b-1", vec![(false, -1.0), (true, -1.0)]),
            ("b+1t+1b-1t-1", vec![(true, 1.0), (false, 1.0), (true, -1.0), (false, -1.0)]),
        ] {
            let c = c.clone();
            v.push((format!("grow {n} {sn}"), Box::new(move || grow(&c, &steps))));
        }
    }
    // cut through the branch, the run, the loop; then shell against inset operands.
    let cut = |c: C, b: [(f64, f64); 3], glue: bool| -> F {
        Box::new(move || {
            let t = c.t;
            let u = c.body()?;
            let tool = boxed(b[0], b[1], b[2]);
            let rest = op("sub", &u, &tool)?;
            if glue {
                let piece = op("int", &u, &tool)?;
                let whole = op("uni", &rest, &piece)?;
                let k = 1e-3;
                let a = c.ang.to_radians();
                let of = |t: f64| vol((c.big - t) * k, (c.half - t) * k, (c.half - t) * k, (c.thin - t) * k, c.off * k, a, &vec![(c.reach - t) * k; if c.through { 2 } else { 1 }]);
                return shelled(&whole, t * k, of(0.0) - of(t)).map(|s| format!("{} {s}", verts_on_two(&whole))).map_err(|s| format!("{} {s}", verts_on_two(&whole)));
            }
            let mut ci = c.clone();
            ci.big -= t; ci.thin -= t; ci.half -= t; ci.reach -= t;
            let ui = ci.body()?;
            let grown = boxed((b[0].0 - t, b[0].1 + t), (b[1].0 - t, b[1].1 + t), (b[2].0 - t, b[2].1 + t));
            let cav = op("sub", &ui, &grown)?;
            shelled(&rest, t * 1e-3, volume(&rest) - volume(&cav))
        })
    };
    let far = 100.0;
    for (n, b) in [
        ("branch-end", [(20.0, far), (-far, far), (-far, 0.7)]),
        ("branch-mid-notch", [(18.0, 22.0), (-far, far), (3.0, far)]),
        ("loop-half", [(-far, far), (-far, far), (-far, 1.3)]),
        ("loop-side", [(-far, far), (2.2, far), (-far, far)]),
        ("loop-corner", [(-far, far), (2.2, far), (1.3, far)]),
        ("run-low", [(-far, far), (-far, far), (-far, -20.0)]),
    ] {
        for (m, c) in [("tee", tee(6., 0., 0.3, false)), ("cross", tee(6., 1., 0.8, true)), ("tee0", tee(6., 0., 0.0, false))] {
            v.push((format!("cut {n} {m}"), cut(c.clone(), b, false)));
            v.push((format!("glue {n} {m}"), cut(c, b, true)));
        }
    }
    // equal rods, seams through nodes
    for (sb, st) in [(0.0, 0.0), (90.0, 0.0), (0.0, 90.0), (90.0, 90.0), (30.0, 50.0), (89.9999, 0.0)] {
        for through in [false, true] {
            let c = C { big: 10., thin: 10., sb: f64::to_radians(sb), st: f64::to_radians(st), through, ..d() };
            v.push((format!("equal sb{sb} st{st} {through}"), Box::new(move || c.go())));
            let c = C { big: 10., thin: 10., sb: f64::to_radians(sb), st: f64::to_radians(st), through, ang: 60., half: 60., reach: 50., pose: true, ..d() };
            v.push((format!("equal60 sb{sb} st{st} {through}"), Box::new(move || c.go())));
        }
    }
    // A seam that slides off the loop, or past the other seam, at thin walls.
    for (n, sb, st, off, t) in [
        ("off .5", 0.595f64.asin(), 0.3, 0.0, 0.5),
        ("off .2", 0.598f64.asin(), 0.3, 0.0, 0.2),
        ("off .1", 0.599f64.asin(), 0.3, 0.0, 0.1),
        ("off -.5", -(0.595f64.asin()), 0.3, 0.0, 0.5),
        ("past .5", 0.152f64.asin(), 0.95f64.asin(), -3.9, 0.5),
        ("past .1", 0.152f64.asin(), 0.95f64.asin(), -3.9, 0.1),
        ("past .3", 0.152f64.asin(), 0.95f64.asin(), -3.9, 0.3),
        ("past .35", 0.152f64.asin(), 0.95f64.asin(), -3.9, 0.35),
        ("past .4", 0.152f64.asin(), 0.95f64.asin(), -3.9, 0.4),
    ] {
        let c = C { sb, st, off, t, ..d() };
        v.push((format!("seam {n}"), Box::new(move || {
            let b = c.body()?;
            let mut lens: Vec<f64> = b.edges().filter_map(|(k, _)| {
                let e = b.edge_views().find(|v| v.key() == k)?;
                let cv = e.certified()?;
                if !matches!(cv.carrier(), geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_)) { return None; }
                let (a, z) = cv.params();
                let n = 2000;
                Some((0..n).map(|i| cv.carrier().eval(a + (z - a) * i as f64 / n as f64).distance(cv.carrier().eval(a + (z - a) * (i + 1) as f64 / n as f64))).sum::<f64>() * 1e3)
            }).collect();
            lens.sort_by(f64::total_cmp);
            let r = c.go();
            let f = |s: String| format!("loop edges mm {lens:.3?} {s}");
            r.map(f).map_err(f)
        })));
    }
    for t in [0.02, 0.1, 0.3] {
        for (r, off) in [(9.0, 0.0), (9.5, 0.0), (9.9, 0.0), (9.99, 0.0), (6.0, 3.0), (6.0, 3.5), (6.0, 3.8), (6.0, 3.9), (3.0, 6.0), (3.0, 6.8), (9.0, 0.9)] {
            for st in [0.0, 0.4, 0.9, 1.3] {
                let c = C { thin: r, off, st, sb: 0.05, t, ..d() };
                v.push((format!("wall t{t} r{r} off{off} st{st}"), Box::new(move || c.go())));
            }
        }
    }
    // Curved walls of other kinds, held to the union of the inset operands.
    let k = 1e-3;
    let cone = move |slope: f64, t: f64| {
        let r = move |y: f64| 12.0 + slope * y - t * (1.0 + slope * slope).sqrt();
        let (a, b) = (t - 15.0, 15.0 - t);
        let v = [(0.0, a), (r(a), a), (r(b), b), (0.0, b)].map(|(x, y)| (Point2::new(x * k, y * k), 0.0)).to_vec();
        finished("cone", revolved_about_y(v, sweep::Revolution::Full, Tol::witness()), Tol::witness())
    };
    let ball = move |t: f64| finished("ball", ball_poled_z((10.0 - t) * k, Vec3::new(0.0, 0.0, 0.0), Tol::witness()), Tol::witness());
    let arm = move |r: f64, t: f64, off: f64, ang: f64, st: f64, turn: f64| {
        let b = rod((r - t) * k, 0.0, (40.0 - t) * k, false, false);
        moved(&b, rot(Vec3::unit_y(), turn) * Affine3::translation(Vec3::new(0.0, off * k, 0.0)) * rot(Vec3::unit_z(), PI / 2.0 - ang) * rot(Vec3::unit_y(), PI / 2.0) * rot(Vec3::unit_z(), st))
    };
    for (n, slope) in [("cone.1", -0.1), ("cone.5", -0.5), ("cone+.5", 0.5), ("ball", 0.0)] {
        for (r, off, ang, st) in [(4.0, 0.0, 90.0f64, 0.0), (4.0, 1.0, 70.0, 0.7), (6.0, -2.0, 110.0, 1.2), (2.0, 3.0, 60.0, 2.0), (3.0, 2.0, 90.0, 2.6)] {
            for t in [0.3, 1.0] {
                for pose in [false, true] {
                    let ang = ang.to_radians();
                    v.push((format!("kind {n} r{r} off{off} a{ang:.2} t{t} {pose}"), Box::new(move || {
                        let of = |t: f64| unite(&if n == "ball" { ball(t) } else { cone(slope, t) }, &arm(r, t, off, ang, st, 0.4));
                        let mut b = of(0.0)?;
                        let want = volume(&b) - volume(&of(t)?);
                        if pose { b = moved(&b, Affine3::translation(Vec3::new(1.0, 2.0, -0.5)) * rot(Vec3::unit_x(), 0.7) * rot(Vec3::unit_y(), -1.1)); }
                        shelled(&b, t * k, want)
                    })));
                }
            }
        }
    }
    // A manifold: two branches on one run, the second crossing the first or beside it.
    for (n, z, st) in [("beside", 14.0, 0.3), ("crossing", 5.0, 0.3)] {
        v.push((format!("kind manifold {n}"), Box::new(move || {
            let of = |t: f64| {
                let run = rod((10.0 - t) * k, (t - 30.0) * k, (30.0 - t) * k, false, false);
                let one = |z: f64, turn: f64, r: f64| moved(&rod((r - t) * k, 0.0, (30.0 - t) * k, false, false), Affine3::translation(Vec3::new(0.0, 0.0, z * k)) * rot(Vec3::unit_z(), turn) * rot(Vec3::unit_y(), PI / 2.0) * rot(Vec3::unit_z(), st));
                let a = unite(&run, &one(-z / 2.0, 0.0, 6.0))?;
                unite(&a, &one(z / 2.0, 0.6, 5.0))
            };
            let b = of(0.0)?;
            let want = volume(&b) - volume(&of(1.0)?);
            shelled(&b, k, want)
        })));
    }
    for t in [0.05, 0.1] {
        for x0 in [0.5, 0.2] {
            v.push((format!("mitre t{t} x0{x0}"), Box::new(move || mitre(t, x0))));
        }
    }
    v
}
#[allow(unused)]
fn mitre(t: f64, x0: f64) -> Result<String, String> {
    let tol = Tol::witness();
    let a = rod(1.0, -3.0, 3.0, false, false);
    let slab = sweep::test_support::brick((-50., 50.), (-50., 50.), (-100., 0.), tol);
    let under = moved(&slab, rot(Vec3::unit_y(), -PI / 4.0));
    let a = op("sub", &a, &under)?;
    let b = moved(&rod(1.0, x0, 3.0, false, false), rot(Vec3::unit_y(), FRAC_PI_2));
    let u = op("uni", &a, &b)?;
    shelled(&u, t, 1.0)
}
#[test]
fn probes2() {
    let pick = std::env::var("CASES").unwrap_or_default();
    let picks: Vec<&str> = pick.split(',').collect();
    std::panic::set_hook(Box::new(|_| {}));
    let todo: Vec<(String, F)> = more().into_iter().filter(|c| picks.iter().any(|p| c.0.starts_with(p))).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..2 {
            s.spawn(|| loop {
                let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some((n, f)) = todo.get(i) else { break };
                let t0 = std::time::Instant::now();
                let r = match catch_unwind(AssertUnwindSafe(|| f())) {
                    Ok(Ok(s) | Err(s)) => s,
                    Err(p) => format!("PANIC {}", trunc(&p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())),
                };
                println!("{n:<34} {:6.1}s {r}", t0.elapsed().as_secs_f64());
            });
        }
    });
}
