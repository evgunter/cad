//! Review probe: shells a CSG scene per stdin line and holds it to references that no offset
//! door makes. Line: `name;t;mode,mode;prim;prim;..`, prim = `op kind r a b spin tilt az dx dy dz [slope]`,
//! mm and degrees. Modes: open, rb (read back first), again (use the result), quiet.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::disallowed_methods, missing_docs)]
use core::f64::consts::FRAC_PI_2;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use std::io::BufRead;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{ball_poled_z, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

#[derive(Clone, Debug)]
struct Prim { op: char, kind: String, r: f64, a: f64, b: f64, spin: f64, tilt: f64, az: f64, d: [f64; 3], slope: f64 }

impl Prim {
    fn parse(s: &str) -> Self {
        let w: Vec<&str> = s.split_whitespace().collect();
        let f = |i: usize| w.get(i).map_or(0.0, |x| x.parse::<f64>().unwrap());
        Prim { op: w[0].chars().next().unwrap(), kind: w[1].into(), r: f(2) * 1e-3, a: f(3) * 1e-3, b: f(4) * 1e-3,
            spin: f(5).to_radians(), tilt: f(6).to_radians(), az: f(7).to_radians(), d: [f(8) * 1e-3, f(9) * 1e-3, f(10) * 1e-3], slope: f(11) }
    }
    /// Moved by `t` into the material, its ends by `e`.
    fn inset(&self, t: f64, e: f64) -> Self {
        let s = if self.op == '-' { -1.0 } else { 1.0 };
        let mut p = self.clone();
        if self.kind == "box" { p.r -= s * t; p.slope = self.slope * 1e-3; p.slope -= s * t; p.slope *= 1e3; } else { p.r -= s * t * self.slope.hypot(1.0); }
        let arc = self.kind.starts_with("arc");
        if arc { p.r = self.r - s * t; }
        if !(arc && self.slope == 1.0) { p.a += s * e; }
        if !(arc && self.slope == 2.0) { p.b -= s * e; }
        p
    }
    fn map(&self) -> Affine3<f64> {
        let turned = |axis, by| Affine3::rotation_about_axis(Point3::origin(), axis, by);
        Affine3::translation(Vec3::new(self.d[0], self.d[1], self.d[2])) * turned(Vec3::unit_z(), self.az) * turned(Vec3::unit_y(), self.tilt) * turned(Vec3::unit_z(), self.spin)
    }
    fn body(&self) -> AtRestBody<f64> {
        let tol = Tol::witness();
        let mut m = self.map();
        let body: Body<f64> = match &self.kind[..] {
            // N equal arcs, the first corner at +x turned `spin`; one arc is a revolve.
            k if k.starts_with("arc") => {
                let n: usize = k[3..].parse().unwrap();
                if n == 1 {
                    m = m * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
                    revolved_about_y([(0.0, self.a), (self.r, self.a), (self.r, self.b), (0.0, self.b)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(), sweep::Revolution::Full, tol).into()
                } else {
                    let st = 2.0 * std::f64::consts::PI / n as f64;
                    prism_at((0..n).map(|i| { let (y, x) = (st * i as f64).sin_cos(); (Point2::new(self.r * x, self.r * y), (st / 4.0).tan()) }).collect(), self.a, self.b - self.a, tol).into()
                }
            }
            "rod" => prism_at(vec![(Point2::new(-self.r, 0.0), 1.0), (Point2::new(self.r, 0.0), 1.0)], self.a, self.b - self.a, tol).into(),
            "box" => { let (h, w) = (self.r, self.slope * 1e-3); prism_at(vec![(Point2::new(-h, -w), 0.0), (Point2::new(h, -w), 0.0), (Point2::new(h, w), 0.0), (Point2::new(-h, w), 0.0)], self.a, self.b - self.a, tol).into() }
            "cone" => {
                let r = |z: f64| self.r - self.slope * z;
                let v = [(0.0, self.a), (r(self.a), self.a), (r(self.b), self.b), (0.0, self.b)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
                m = m * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
                revolved_about_y(v, sweep::Revolution::Full, tol).into()
            }
            "ball" => ball_poled_z(self.r, Vec3::new(0.0, 0.0, 0.0), tol),
            k => panic!("kind {k}"),
        };
        let m = geom_core::test_support::rigid(&m, tol);
        finished("prim", topo::transform_rigid(&body, &m).unwrap(), tol)
    }
    /// A signed distance bound, negative inside.
    fn sd(&self, p: [f64; 3]) -> f64 {
        let rot = |(x, y): (f64, f64), a: f64| (x * a.cos() - y * a.sin(), x * a.sin() + y * a.cos());
        let (x, y, z) = (p[0] - self.d[0], p[1] - self.d[1], p[2] - self.d[2]);
        let (x, y) = rot((x, y), -self.az);
        let (z, x) = rot((z, x), -self.tilt);
        let (x, y) = rot((x, y), -self.spin);
        let rho = x.hypot(y);
        let ends = (self.a - z).max(z - self.b);
        match &self.kind[..] {
            "rod" => (rho - self.r).max(ends),
            k if k.starts_with("arc") => (rho - self.r).max(ends),
            "box" => (x.abs() - self.r).max(y.abs() - self.slope * 1e-3).max(ends),
            "cone" => ((rho - self.r + self.slope * z) / self.slope.hypot(1.0)).max(ends),
            _ => rho.hypot(z) - self.r,
        }
    }
}
fn csg_sd(ps: &[Prim], p: [f64; 3]) -> f64 {
    let mut s = f64::INFINITY;
    for q in ps { let d = q.sd(p); s = match q.op { '+' => s.min(d), '-' => s.max(-d), _ => s.max(d) }; }
    s
}
fn build(ps: &[Prim]) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let mut it = ps.iter();
    let mut body = it.next().unwrap().body();
    for p in it {
        let q = p.body();
        let r = match p.op { '+' => topo::union(&body, &q, tol), '-' => topo::subtract(&body, &q, tol), _ => topo::intersect(&body, &q, tol) };
        body = match r { Ok(BooleanResult::Body(b)) => b.body, o => return Err(cut(&format!("{o:?}"))) };
    }
    Ok(body)
}
fn cut(s: &str) -> String { s.chars().take(700).collect() }
fn measured(b: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let e = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure;
    (e.volume, e.surface_area)
}
fn cells(b: &Body<f64>) -> [i64; 3] { [b.faces().count() as i64, b.edges().count() as i64, b.vertices().count() as i64] }
fn v3(p: Point3<f64>) -> [f64; 3] { [p.x, p.y, p.z] }
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn norm(a: [f64; 3]) -> f64 { dot(a, a).sqrt() }
type Tris = Vec<(FaceKey, [[f64; 3]; 3])>;
fn tris(m: &mesh::Mesh) -> Tris {
    m.patches.iter().flat_map(|p| p.triangles.iter().map(move |t| (p.face, t.map(|i| v3(m.positions[i as usize]))))).collect()
}
fn winding(ts: &Tris, p: [f64; 3]) -> f64 {
    let mut w = 0.0;
    for (_, t) in ts {
        let [a, b, c] = t.map(|q| sub(q, p));
        let (la, lb, lc) = (norm(a), norm(b), norm(c));
        w += 2.0 * dot(a, cross(b, c)).atan2(la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb);
    }
    w / (4.0 * std::f64::consts::PI)
}
struct Rng(u64);
impl Rng { fn next(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 } }
/// Points beside the triangles of `at` whose membership in the mesh `ts` is not `want`'s.
fn misplaced(ts: &Tris, at: &[&Tris], want: impl Fn([f64; 3]) -> f64, delta: f64, n: usize) -> (usize, usize) {
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let (mut bad, mut asked) = (0, 0);
    for t in at { for _ in 0..n {
        let (_, q) = &t[(rng.next() * t.len() as f64) as usize];
        let (mut u, mut v) = (rng.next(), rng.next()); if u + v > 1.0 { u = 1.0 - u; v = 1.0 - v; }
        let (e, f) = (sub(q[1], q[0]), sub(q[2], q[0]));
        let nn = cross(e, f); let l = norm(nn); if l == 0.0 { continue; }
        let h = (if rng.next() < 0.5 { -1.0 } else { 1.0 }) * delta * (3.0 + 6.0 * rng.next());
        let p = [0, 1, 2].map(|k| q[0][k] + u * e[k] + v * f[k] + h * nn[k] / l);
        let s = want(p); if s.abs() < 2.0 * delta { continue; }
        asked += 1;
        let w = winding(ts, p);
        if (w > 0.5) != (s < 0.0) || (w - w.round()).abs() > 1e-3 { bad += 1; }
    } }
    (bad, asked)
}
/// The sketch records of `b`: how many, and how far the worst runs from its edge.
fn records(b: &Body<f64>) -> String {
    let (mut n, mut none, mut worst) = (0, 0, 0.0f64);
    for (_, r) in b.edges() {
        let Some(c) = b.get_curve_geom(r.curve).and_then(topo::CurveGeom::certified) else { continue };
        let Some(d) = c.authority().declared() else { none += usize::from(matches!(c.carrier(), geom::Curve3::Line(_))); continue };
        n += 1; let (t0, t1) = c.params();
        for i in 0..=10 { let s = i as f64 / 10.0; worst = worst.max(d.eval(s).distance(c.carrier().eval(t0 + (t1 - t0) * s))); }
    }
    format!(" records={n} bare-lines={none} off={worst:.1e}")
}
fn step(b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let text = step_export::step_string(b, &step_export::StepOptions::default(), tol).map_err(|e| cut(&format!("export {e:?}")))?;
    match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
        Ok(step_import::StepImport::Solid { body, .. }) => Ok(body), Ok(o) => Err(cut(&format!("no solid {o:?}"))), Err(e) => Err(cut(&format!("import {}", e.render()))),
    }
}
// HEAD-ONLY BEGIN
fn dist_tri(p: [f64; 3], t: &[[f64; 3]; 3]) -> f64 {
    let (n, mut best) = (6, f64::INFINITY);
    for i in 0..=n { for j in 0..=(n - i) { let (u, v) = (i as f64 / n as f64, j as f64 / n as f64);
        let q = [0, 1, 2].map(|k| t[0][k] + u * (t[1][k] - t[0][k]) + v * (t[2][k] - t[0][k])); best = best.min(norm(sub(p, q))); } }
    best
}
fn samples(b: &Body<f64>, e: topo::EdgeKey) -> Vec<[f64; 3]> {
    let c = b.get_curve_geom(b.get_edge(e).unwrap().curve).and_then(topo::CurveGeom::certified).unwrap();
    let (t0, t1) = c.params(); (0..=40).map(|i| v3(c.carrier().eval(t0 + (t1 - t0) * i as f64 / 40.0))).collect()
}
/// The farthest that a cell stands from the one it is said to be: vertices, edges, faces; and a tally of origins.
fn origins(before: &Body<f64>, bm: &Tris, after: &Body<f64>, am: &Tris,
    vs: &[(topo::VertexKey, topo::VertexOrigin)], es: &[(topo::EdgeKey, topo::EdgeOrigin)], fs: &[(FaceKey, FaceKey)]) -> String {
    use topo::{EdgeOrigin as E, VertexOrigin as V};
    let at = |b: &Body<f64>, v| v3(*b.get_point(b.get_vertex(v).unwrap().point).unwrap());
    let mut far = String::new();
    let (mut dv, mut de, mut df): (f64, f64, f64) = (0.0, 0.0, 0.0);
    let mut seen = std::collections::BTreeMap::new();
    let mut tally = [0; 6];
    for (k, o) in vs { if after.get_vertex(*k).is_none() { continue; } match o {
        V::Vertex(s) => { let (p, q) = (at(after, *k), at(before, *s)); if norm(sub(p, q)) > dv { far = format!(" far {k:?} at {:.2?} is said to be {s:?} at {:.2?}", p.map(|x| x * 1e3), q.map(|x| x * 1e3)); } dv = dv.max(norm(sub(at(after, *k), at(before, *s)))); *seen.entry(format!("{s:?}")).or_insert(0) += 1; }
        V::Crossing { edge, .. } => { tally[0] += 1; let p = at(after, *k); let d = samples(before, *edge).iter().map(|q| norm(sub(p, *q))).fold(f64::INFINITY, f64::min); dv = dv.max(d); } } }
    for (k, o) in es { if after.get_edge(*k).is_none() { continue; } match o { E::Edge(s) => { *seen.entry(format!("{s:?}")).or_insert(0) += 1; } E::Whole(_) => tally[1] += 1, E::PartOf(_) => tally[2] += 1 }
        let old: Vec<_> = o.edges().iter().flat_map(|&e| samples(before, e)).collect();
        let new = samples(after, *k);
        for p in &new[4..37] { de = de.max(old.iter().map(|q| norm(sub(*p, *q))).fold(f64::INFINITY, f64::min)); } }
    let twice = seen.iter().filter(|(_, n)| **n > 1).count();
    for (k, s) in fs { let old: Vec<_> = bm.iter().filter(|t| t.0 == *s).collect(); let new: Vec<_> = am.iter().filter(|t| t.0 == *k).collect();
        for t in new.iter().step_by((new.len() / 12).max(1)) { let c = [0, 1, 2].map(|i| (t.1[0][i] + t.1[1][i] + t.1[2][i]) / 3.0); df = df.max(old.iter().map(|q| dist_tri(c, &q.1)).fold(f64::INFINITY, f64::min)); } }
    format!("dv={:.3} de={:.3} df={:.3} twice={twice} cross={} whole={} part={}{far}", dv * 1e3, de * 1e3, df * 1e3, tally[0], tally[1], tally[2])
}
// HEAD-ONLY END
fn run(line: &str) -> Result<String, String> {
    let tol = Tol::witness();
    let mut w = line.split(';');
    let _ = w.next();
    let t = w.next().unwrap().trim().parse::<f64>().unwrap() * 1e-3;
    let modes: Vec<&str> = w.next().unwrap().split(',').map(str::trim).collect();
    let has = |m: &str| modes.contains(&m);
    let alone = modes.iter().find_map(|m| m.strip_prefix("move")).map(|i| i.parse::<usize>().unwrap());
    let ps: Vec<Prim> = w.map(Prim::parse).collect();
    let e = if has("open") || alone.is_some() { 0.0 } else { t };
    let inner: Vec<Prim> = ps.iter().enumerate().map(|(k, p)| if alone.is_some_and(|a| a != k) { p.clone() } else { p.inset(t, e) }).collect();
    let native = build(&ps).map_err(|e| format!("NOBUILD {e}"))?;
    let body = if has("rb") { step(&native).map_err(|e| format!("NORB {e}"))? } else { native };
    let reference = build(&inner).map_err(|e| format!("NOREF {e}"));
    let clock = std::time::Instant::now();
    let flat: Vec<FaceKey> = if has("open") { body.faces().filter(|(k, _)| matches!(body.face_surface(*k), Ok(geom::Surface::Plane { .. }))).map(|(k, _)| k).collect() } else { vec![] };
    let refused = |s: String, r: String| { let short = s.split_whitespace().collect::<Vec<_>>().join(" "); format!("REFUSED [{}] {}", if reference.is_ok() { "ref builds" } else { "no ref" }, cut(&(short + " || " + &r))) };
    #[allow(unused_mut, unused_assignments)]
    let mut note = String::new();
    #[allow(unused_mut)]
    let mut oracle: Option<String> = None;
    let delta = if t < 3e-4 { 2e-5 } else { 1e-4 };
    let bm = tris(&mesh::tessellate(&body, delta, tol).map_err(|e| cut(&format!("OPMESH {e:?}")))?);
    let out: AtRestBody<f64> = if let Some(k) = alone {
        let mut b = body.clone().into_body();
        let r = ps[k].r;
        let sg = if ps[k].op == '-' { 1.0 } else { -1.0 };
        let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).filter(|f| matches!(body.face_surface(*f), Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - r).abs() < 1e-7)).collect();
        // The offset is along the chart normal: a rod shrinks and a hole grows.
        let got = topo::replace_faces_offset(&mut b, &faces, sg * t, tol, WorkAllowance::ONE);
        match got { Ok(_o) => {
            let b = finished("moved", b, tol);
            // HEAD-ONLY BEGIN
            let am = tris(&mesh::tessellate(&b, delta, tol).map_err(|e| cut(&format!("BADMESH {e:?}")))?);
            oracle = topo::test_support::origins_stand(&body, &b, &topo::test_support::SaidOrigins::of_move(&b, &_o.moved), 12.0 * t.abs(), tol).err();
            if _o.joins.is_empty() {
                let vs: Vec<_> = b.vertices().map(|(k, _)| (k, _o.moved.vertex(k))).collect();
                let es: Vec<_> = b.edges().map(|(k, _)| (k, _o.moved.edge(k))).collect();
                let fs: Vec<_> = b.faces().map(|(k, _)| (k, _o.moved.face(k))).collect();
                note = origins(&body, &bm, &b, &am, &vs, &es, &fs);
            } else { note = "joined".into(); }
            // HEAD-ONLY END
            b }
            Err(e) => return Err(refused(format!("{e}"), format!("{e:?}"))) }
    } else {
        let went = topo::shell_open(&body, t, &flat, tol, WorkAllowance::ONE);
        note = format!("{}ms ", clock.elapsed().as_millis());
        if has("time") { return Ok(format!("door {note}")); }
        match went {
            Ok(s) => {
                // HEAD-ONLY BEGIN
                let am = tris(&mesh::tessellate(&s.body, delta, tol).map_err(|e| cut(&format!("BADMESH {e:?}")))?);
                let said = topo::test_support::SaidOrigins::of_shell(&s.naming);
                oracle = topo::test_support::origins_stand(&body, &s.body, &said, 12.0 * t.abs(), tol).err();
                let dead = &s.naming.dead.faces;
                let fs: Vec<_> = s.naming.inner.iter().filter(|(k, _)| !dead.contains(k)).copied().collect();
                note += &origins(&body, &bm, &s.body, &am, &s.naming.inner_vertices, &s.naming.inner_edges, &fs);
                // HEAD-ONLY END
                if has("names") { println!("  naming {:?}", s.naming); }
                s.body
            }
            Err(e) => return Err(refused(format!("{e}"), format!("{e:?}"))),
        }
    };
    let ms = clock.elapsed().as_millis();
    note += &records(&out);
    let mut flags = Vec::new();
    if let Some(e) = oracle { flags.push(cut(&format!("ORACLE {e}"))); }
    if let Err(e) = topo::validate_geometric(&out, tol) { flags.push(cut(&format!("TIER3 {e:?}"))); }
    let (v, area) = measured(&out);
    let (co, cb) = (cells(&out), cells(&body));
    let whole = alone.is_some();
    match &reference {
        Ok(r) => {
            let (vi, _) = measured(r); let want = if whole { vi } else { measured(&body).0 - vi };
            let rel = (v - want) / want;
            if (v - want).abs() > 2e-9 * want.abs() + 3.0 * area * tol.eps() { flags.push(format!("VOLUME got {v:e} want {want:e} rel {rel:e}")); }
            let ci = cells(r); let mine = if whole { co } else { [0, 1, 2].map(|k| co[k] - cb[k]) };
            if !has("open") && mine != ci { flags.push(format!("cells {mine:?} ref {ci:?}")); }
        }
        Err(e) => flags.push(e.clone()),
    }
    match mesh::tessellate(&out, delta, tol) {
        Err(e) => flags.push(cut(&format!("MESH {e:?}"))),
        Ok(m) => {
            if let Err(e) = mesh::validate::check_mesh(&m) { flags.push(cut(&format!("MESHCHECK {e:?}"))); }
            if let Err(e) = mesh::validate::check_volume(&m, v, area, delta) { flags.push(cut(&format!("MESHVOL {e:?}"))); }
            let ts = tris(&m);
            let rm = reference.as_ref().ok().and_then(|r| mesh::tessellate(r, delta, tol).ok()).map(|m| tris(&m));
            let mut at = vec![&ts]; if let Some(r) = &rm { at.push(r); }
            let (bad, asked) = misplaced(&ts, &at, |p| { let i = csg_sd(&inner, p); if whole { i } else { csg_sd(&ps, p).max(-i) } }, delta, 150);
            if bad > 0 { flags.push(format!("MEMBERSHIP {bad}/{asked}")); }
        }
    }
    if has("again") {
        let try_shell = |b: &AtRestBody<f64>, t: f64| topo::shell(b, t, tol, WorkAllowance::ONE).map(|s| s.body);
        match step(&out) { Ok(b) => { let (w, _) = measured(&b); if (w - v).abs() > 1e-8 * v + 3.0 * area * tol.eps() || cells(&b) != co { flags.push(format!("ROUNDTRIP {w} {v} {:?} {co:?}", cells(&b))); } } Err(e) => flags.push(format!("ROUNDTRIP {e}")) }
        match try_shell(&out, t * 0.2) { Ok(b) => { let g = measured(&b).0; if topo::validate_geometric(&b, tol).is_err() { flags.push("AGAIN TIER3".into()); }
            if !has("open") { let f = |x: f64| -> Result<f64, String> { let q: Vec<Prim> = ps.iter().map(|p| p.inset(x, x)).collect(); Ok(measured(&build(&q)?).0) };
                // The wall's own wall: beside the outer skin and beside the inner one.
                if let (Ok(a), Ok(b2), Ok(c), Ok(d)) = (f(0.0), f(t * 0.2), f(t * 0.8), f(t)) { let want = a - b2 + c - d; if (g - want).abs() > 1e-8 * want + 6.0 * area * tol.eps() { flags.push(format!("AGAIN volume {g:e} want {want:e}")); } } }
            note += " again:ok"; } Err(e) => note += &format!(" again:REFUSED {}", cut(&format!("{e}"))) }
        let knife = Prim { op: '-', kind: "rod".into(), r: 0.0021, a: -0.1, b: 0.1, spin: 0.4, tilt: 1.1, az: 0.9, d: [0.0, 0.0007, 0.0013], slope: 0.0 };
        match topo::subtract(&out, &knife.body(), tol) { Ok(BooleanResult::Body(b)) => {
            let g = measured(&b.body).0; let k = |q: &[Prim]| build(q).and_then(|b| { let mut k = knife.clone(); k.op = '&'; let _ = &b; let mut q = q.to_vec(); q.push(k); build(&q) }).map(|b| measured(&b).0);
            match (k(&ps), k(&inner)) { (Ok(a), Ok(b)) => { let want = v - (a - b); if (g - want).abs() > 1e-8 * want + 6.0 * area * tol.eps() { flags.push(format!("CUT volume {g:e} want {want:e}")); } else { note += " cut:ok"; } } _ => note += " cut:noref" } }
            Ok(_) => flags.push("CUT empty".into()), Err(e) => note += &format!(" cut:REFUSED {}", cut(&format!("{e:?}"))) }
    }
    let head = format!("cells {co:?} {ms}ms vol {v:.12e} {note}");
    if flags.is_empty() { Ok(format!("ok {head}")) } else { Err(format!("FLAG {} | {head}", flags.join(" ; "))) }
}
pub fn answer(line: &str) -> String {
    catch_unwind(AssertUnwindSafe(|| run(line))).unwrap_or_else(|p| {
        let s = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        Err(format!("PANIC {}", cut(&s))) }).unwrap_or_else(|e| e)
}
#[allow(dead_code)]
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        if line.trim().is_empty() || line.starts_with('#') { continue; }
        let name = line.split(';').next().unwrap().to_string();
        println!("{name}: {}", answer(&line));
    }
}
