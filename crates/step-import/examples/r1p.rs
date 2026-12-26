//! Review probe: random round bodies shelled, held to an analytic CSG
//! (winding of the mesh at points near the cuts), to the inset solid's own
//! volume, to tier 3, to its records; native, opened and read back.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3, WorkAllowance};
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

#[derive(Clone, Debug)]
struct Prim {
    r: f64,      // radius at z=0
    slope: f64,  // r(z) = r - slope z
    lo: f64,
    hi: f64,
    segs: usize, // arcs of the circle; 0 = a revolve
    spin: f64,
    tilt: f64,
    turn: f64,
    shift: Vec3<f64>,
    add: bool,
    move_lo: bool,
    move_hi: bool,
    /// Straight sides: `segs` planes at inradius `r`.
    poly: bool,
}
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.u() }
    fn k(&mut self, n: usize) -> usize { (self.u() * n as f64) as usize }
}
impl Prim {
    fn rod(r: f64, half: f64) -> Self {
        Prim { r, slope: 0.0, lo: -half, hi: half, segs: 2, spin: 0.0, tilt: 0.0, turn: 0.0,
            shift: Vec3::new(0.0, 0.0, 0.0), add: true, move_lo: true, move_hi: true, poly: false }
    }
    fn m(&self) -> Affine3<f64> {
        let t = |a, b| Affine3::rotation_about_axis(Point3::origin(), a, b);
        Affine3::translation(self.shift) * t(Vec3::unit_z(), self.turn) * t(Vec3::unit_y(), self.tilt)
            * t(Vec3::unit_z(), self.spin)
    }
    fn inset(&self, t: f64, ends: f64) -> Self {
        let s = if self.add { 1.0 } else { -1.0 };
        let mut p = self.clone();
        p.r -= s * t * self.slope.hypot(1.0);
        if self.move_lo { p.lo += s * ends; }
        if self.move_hi { p.hi -= s * ends; }
        p
    }
    fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let raw = if self.segs > 0 {
            assert!(self.slope == 0.0);
            let n = self.segs;
            let (b, rr) = if self.poly { (0.0, self.r / (PI / n as f64).cos()) } else { ((PI / 2.0 / n as f64).tan(), self.r) };
            let v = (0..n).map(|k| {
                let a = 2.0 * PI * k as f64 / n as f64;
                (Point2::new(rr * a.cos(), rr * a.sin()), b)
            }).collect();
            prism_at(v, self.lo, self.hi - self.lo, tol)
        } else {
            let r = |z: f64| self.r - self.slope * z;
            let turn = [(0.0, self.lo), (r(self.lo), self.lo), (r(self.hi), self.hi), (0.0, self.hi)];
            let b = revolved_about_y(turn.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(), sweep::Revolution::Full, tol);
            let m = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
            topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol)).unwrap()
        };
        let m = geom_core::test_support::rigid(&self.m(), tol);
        finished("prim", topo::transform_rigid(&raw, &m).unwrap(), tol)
    }
    fn local(&self, p: Point3<f64>) -> (f64, f64, f64) {
        let q = p - self.shift;
        let (x, y, z) = (q.x, q.y, q.z);
        let (c, s) = (self.turn.cos(), self.turn.sin());
        let (x, y) = (c * x + s * y, -s * x + c * y);
        let (c, s) = (self.tilt.cos(), self.tilt.sin());
        let (x, z) = (c * x - s * z, s * x + c * z);
        (x, y, z)
    }
    fn holds(&self, p: Point3<f64>) -> bool {
        let (x, y, z) = self.local(p);
        if self.poly {
            let n = self.segs;
            let (c, s) = (self.spin.cos(), self.spin.sin());
            let (x, y) = (c * x + s * y, -s * x + c * y);
            return z > self.lo && z < self.hi && (0..n).all(|k| { let a = 2.0 * PI * (k as f64 + 0.5) / n as f64; x * a.cos() + y * a.sin() < self.r });
        }
        z > self.lo && z < self.hi && x.hypot(y) < self.r - self.slope * z
    }
    fn at(&self, z: f64, ang: f64, out: f64) -> Point3<f64> {
        let r = self.r - self.slope * z + out;
        let m = self.m();
        // the matrix has the spin: a cut of the prim is at angle 2 pi k / segs
        m.transform_point(Point3::new(r * ang.cos(), r * ang.sin(), z))
    }
}
fn csg(ps: &[Prim], p: Point3<f64>) -> bool {
    let mut on = false;
    for q in ps { if q.holds(p) { on = q.add; } }
    on
}
fn build(ps: &[Prim], tol: Tol) -> Result<AtRestBody<f64>, String> {
    let mut b = ps[0].body(tol);
    for p in &ps[1..] {
        let q = p.body(tol);
        let m = if p.add { topo::union(&b, &q, tol) } else { topo::subtract(&b, &q, tol) };
        b = match m { Ok(BooleanResult::Body(m)) => m.body, Ok(_) => return Err("empty".into()), Err(e) => return Err(short(&format!("{e:?}"))) };
    }
    Ok(b)
}
fn short(s: &str) -> String { s.chars().take(230).collect::<String>().replace('\n', " ") }
fn vol(b: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let e = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure;
    (e.volume, e.surface_area)
}
fn records(b: &Body<f64>, eps: f64) -> (usize, usize) {
    let (mut n, mut bad) = (0, 0);
    for (_, r) in b.edges() {
        let Some(c) = b.get_curve_geom(r.curve).and_then(topo::CurveGeom::certified) else { continue };
        let Some(d) = c.authority().declared() else { continue };
        n += 1;
        let (t0, t1) = c.params();
        if [0.0, 0.037, 0.31, 0.553, 0.871, 1.0].iter().any(|&s| d.eval(s).distance(c.carrier().eval(t0 + (t1 - t0) * s)) > 2.0 * eps) { bad += 1; }
    }
    (n, bad)
}
fn cells(b: &Body<f64>) -> (usize, usize, usize) { (b.faces().count(), b.edges().count(), b.vertices().count()) }
/// What `got` gets wrong against `outer` less `inner`.
fn judge(got: &AtRestBody<f64>, outer: &[Prim], inner: &[Prim], want: Option<f64>, t: f64, tol: Tol, rng: &mut Rng) -> String {
    let mut out = String::new();
    let (f, e, v) = cells(got);
    out += &format!("F{f}E{e}V{v}");
    if let Err(e) = topo::validate_geometric(got, tol) { out += &format!(" !!TIER3 {}", short(&format!("{e:?}"))); }
    let (vo, ar) = vol(got, tol);
    if let Some(w) = want {
        if (vo - w).abs() > 1e-8 * w + 2e-2 * tol.eps() { out += &format!(" !!VOL {vo:e} want {w:e}"); }
    } else { out += " noref"; }
    let (n, bad) = records(got, tol.eps());
    out += &format!(" rec{n}");
    if bad > 0 { out += &format!(" !!REC {bad}"); }
    let delta = 1e-4f64.min(t / 6.0);
    match mesh::tessellate(got, delta, tol) {
        Err(e) => out += &format!(" !!MESH {}", short(&format!("{e:?}"))),
        Ok(m) => {
            if let Err(e) = mesh::validate::check_mesh(&m) { out += &format!(" !!MESHV {}", short(&format!("{e:?}"))); }
            if let Err(e) = mesh::validate::check_volume(&m, want.unwrap_or(vo), ar, delta) { out += &format!(" !!MVOL {}", short(&format!("{e:?}"))); }
            let mut tri: Vec<[Point3<f64>; 3]> = Vec::new();
            for p in &m.patches { for q in &p.triangles { tri.push([m.positions[q[0] as usize], m.positions[q[1] as usize], m.positions[q[2] as usize]]); } }
            let (mut asked, mut wrong) = (0, 0);
            let mut tries = 0;
            while asked < 120 && tries < 6000 {
                tries += 1;
                let k = rng.k(inner.len());
                let q = &inner[k];
                let z = rng.r(q.lo, q.hi);
                let cut = 2.0 * PI * rng.k(q.segs.max(1)) as f64 / q.segs.max(1) as f64;
                let (ang, off) = if rng.u() < 0.7 { (cut + rng.r(-0.35, 0.35), rng.r(-0.9, 0.9) * t.max(4.0 * delta)) } else { (rng.r(0.0, 2.0 * PI), rng.r(-2.0, 2.0) * t) };
                let p = q.at(z, ang, off);
                let w = |p| csg(outer, p) && !csg(inner, p);
                let here = w(p);
                let h = 2.5 * delta;
                let near = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].iter().any(|&u| w(p + u * h) != here || w(p - u * h) != here)
                    || [(1., 1., 1.), (1., 1., -1.), (1., -1., 1.), (-1., 1., 1.)].iter().any(|&(a, b, c)| { let u = Vec3::new(a, b, c) * (h * 0.6); w(p + u) != here || w(p - u) != here });
                if near { continue; }
                // half of what is asked is material
                if !here && rng.u() < 0.5 { continue; }
                asked += 1;
                let mut s = 0.0;
                for [a, b, c] in &tri {
                    let (a, b, c) = (*a - p, *b - p, *c - p);
                    let (la, lb, lc) = (a.norm(), b.norm(), c.norm());
                    let det = a.dot(b.cross(c));
                    s += 2.0 * det.atan2(la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb);
                }
                let wn = s / (4.0 * PI);
                if (wn - if here { 1.0 } else { 0.0 }).abs() > 0.1 { wrong += 1; }
            }
            out += &format!(" pts{asked}");
            if wrong > 0 { out += &format!(" !!PTS {wrong}/{asked}"); }
        }
    }
    out
}
fn flat(b: &Body<f64>) -> Vec<FaceKey> {
    b.faces().filter(|(k, _)| matches!(b.face_surface(*k), Ok(geom::Surface::Plane { .. }))).map(|(k, _)| k).collect()
}
fn norm(s: &str) -> u64 {
    let s: String = s.replace("Edge(", "").replace("Vertex(", "").replace(')', "");
    let mut h = 0xcbf29ce484222325u64;
    for b in s.bytes() { h = (h ^ b as u64).wrapping_mul(0x100000001b3); }
    h
}
fn read_back(b: &AtRestBody<f64>, tol: Tol) -> Result<AtRestBody<f64>, String> {
    let text = step_export::step_string(b, &step_export::StepOptions::default(), tol).map_err(|e| format!("EXPORT {}", short(&format!("{e:?}"))))?;
    match step_import::import_step(&text, &step_import::ImportOptions::default(), tol) {
        Ok(step_import::StepImport::Solid { body, .. }) => Ok(body),
        Ok(o) => Err(format!("NOSOLID {}", short(&format!("{o:?}")))),
        Err(e) => Err(format!("IMPORT {}", short(&e.render()))),
    }
}
fn origins(n: &topo::ShellNaming) -> String {
    let s = format!("{:?}", n.inner_edges);
    let v = format!("{:?}", n.inner_vertices);
    format!("W{}P{}X{}", s.matches("Whole").count(), s.matches("PartOf").count(), v.matches("Crossing").count())
}
fn one(b: &AtRestBody<f64>, ps: &[Prim], t: f64, open: &[FaceKey], ends: f64, tol: Tol, seed: u64) -> (String, Option<AtRestBody<f64>>) {
    let at = std::time::Instant::now();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::shell_open(b, t, open, tol, WorkAllowance::ONE)));
    let ms = at.elapsed().as_millis();
    let r = match r { Ok(r) => r, Err(_) => return ("!!PANIC".into(), None) };
    match r {
        Err(e) => (format!("REF {} op{:?} in{:?} <<{}>>", short(&format!("{e:?}")), cells(b), build(&ps.iter().map(|p| p.inset(t, ends)).collect::<Vec<_>>(), tol).map(|b| cells(&b)), if std::env::var("SAY").is_ok() { e.to_string() } else { String::new() }), None),
        Ok(s) => {
            let inner: Vec<Prim> = ps.iter().map(|p| p.inset(t, ends)).collect();
            let made = build(&inner, tol).ok();
            let want = made.as_ref().map(|i| vol(b, tol).0 - vol(i, tol).0);
            let truth = made.as_ref().map(|i| cells(i));
            let mut rng = Rng(seed ^ 77);
            let j = judge(&s.body, ps, &inner, want, t, tol, &mut rng);
            let j = match truth { Some(i) if open.is_empty() => { let (o, g) = (cells(b), cells(&s.body)); if (o.0 + i.0, o.1 + i.1, o.2 + i.2) == g { j } else { format!("{j} !!CELLS op{o:?} in{i:?}") } } _ => j };
            let h = norm(&format!("{:?}", s.naming));
            let hb = norm(&format!("{:?}", &*s.body));
            (format!("OK {j} {} n{h:016x} b{hb:016x} [{ms}ms]", origins(&s.naming)), Some(s.body))
        }
    }
}
fn made(kind: &str, r: &mut Rng) -> (Vec<Prim>, f64) {
    const R: f64 = 0.010;
    const H: f64 = 0.030;
    let mut run = Prim::rod(R, H);
    run.spin = r.r(0.0, PI);
    let segs = |r: &mut Rng| [2, 2, 2, 3, 1, 0][r.k(6)];
    run.segs = segs(r);
    if run.segs == 1 { run.segs = 4; }
    let thin = |r: &mut Rng, rad: f64, add: bool, tilt: f64, turn: f64, off: f64, z: f64| {
        let mut p = Prim::rod(rad, 3.0 * H);
        p.add = add; p.tilt = tilt; p.turn = turn;
        p.spin = r.r(0.0, 2.0 * PI);
        p.segs = segs(r);
        if p.segs == 1 { p.segs = 4; }
        p.shift = Vec3::new(-off * turn.sin(), off * turn.cos(), z);
        p.move_lo = false; p.move_hi = false;
        if add { p.lo = 0.0; p.hi = H; p.move_hi = true; }
        p
    };
    match kind {
        "tee" | "bore" | "blind" => {
            let rad = r.r(0.002, 0.0085);
            let off = r.r(-1.0, 1.0) * (0.0093 - rad).max(0.0) * 0.6;
            let room = if kind == "tee" { rad.min(R) } else { (R - rad - off.abs()) / 2.0 };
            let t = r.r(0.05, 0.92) * room.min(0.003);
            let mut p = thin(r, rad, kind == "tee", FRAC_PI_2, 0.0, off, 0.0);
            if kind == "blind" { p.lo = -0.002; p.move_lo = true; p.hi = 3.0 * H; if t > 0.0025 { return (vec![run, p], 0.0015) } }
            (vec![run, p], t)
        }
        "slant" => {
            run.lo = -0.08; run.hi = 0.08;
            let rad = r.r(0.001, 0.005);
            let tilt = r.r(22.0, 80.0f64).to_radians();
            let off = r.r(-1.0, 1.0) * (0.008 - rad) * 0.5;
            let t = r.r(0.1, 0.8) * ((R - rad - off.abs()) / 2.0).min(0.0028);
            let mut p = thin(r, rad, false, tilt, 0.0, off, 0.0);
            p.lo = -0.08; p.hi = 0.08;
            (vec![run, p], t)
        }
        "cone" => {
            run.slope = r.r(0.03, 0.35); run.segs = 0; run.lo = -0.014; run.hi = 0.014;
            let add = r.u() < 0.5;
            let rad = r.r(0.0015, 0.0035);
            let off = r.r(-0.0008, 0.0008);
            let t = r.r(0.05, 0.6) * rad.min(0.0015);
            let z = r.r(-0.004, 0.003); let p = thin(r, rad, add, FRAC_PI_2, 0.0, off, z);
            (vec![run, p], t)
        }
        "conehole" => {
            // a conical hole or branch in a rod
            let (add, off) = (r.u() < 0.5, r.r(-0.001, 0.001)); let mut p = thin(r, 0.004, add, FRAC_PI_2, 0.0, off, 0.0);
            p.segs = 0; p.slope = r.r(0.02, 0.08);
            p.lo = if p.add { 0.0 } else { -0.02 }; p.hi = 0.02; p.move_hi = p.add;
            (vec![run, p], r.r(0.0002, 0.0017))
        }
        "two" | "three" => {
            // holes and branches along the run, at any turns
            let n = if kind == "two" { 2 } else { 3 };
            let mut v = vec![run];
            for k in 0..n {
                let z = if n == 2 { [-0.013, 0.013][k] } else { [-0.019, 0.0, 0.019][k] };
                let rad = r.r(0.003, if n == 2 { 0.0065 } else { 0.0055 });
                let add = r.u() < 0.4;
                let turn = if r.u() < 0.4 { 0.0 } else { r.r(0.0, 2.0 * PI) };
                let off = r.r(-0.0008, 0.0008); v.push(thin(r, rad, add, FRAC_PI_2, turn, off, z));
            }
            (v, r.r(0.0003, 0.0014))
        }
        "near" => {
            // seams near 37..51 deg, where the case changes, one or both ways
            let hole = r.u() < 0.6;
            let t = r.r(0.0004, 0.0016);
            let rad = 0.006;
            run.segs = 2;
            let p = thin(r, rad, hole == false, FRAC_PI_2, 0.0, 0.0, 0.0);
            let (a, b) = if hole { ((rad / R).asin(), ((rad + t) / (R - t)).min(1.0).asin()) } else { (((rad - t) / (R - t)).asin(), (rad / R).asin()) };
            run.spin = r.r(a, b);
            (vec![run, p], t)
        }
        "farside" => {
            // the run's seam runs well through branch or hole A at +x, and stands
            // where the infinite wall of a branch B, which leaves at the back,
            // begins or ceases to meet the seam's line on A's side
            run.segs = 2; run.spin = r.r(-0.15, 0.15);
            let t = r.r(0.0003, 0.0015);
            let rad = 0.006;
            let adda = r.u() < 0.6;
            let mut a = thin(r, rad, adda, FRAC_PI_2, 0.0, 0.0, -0.013); a.segs = 2;
            let mut b = thin(r, rad, true, FRAC_PI_2, 0.0, 0.0, 0.013); b.segs = 2;
            let (x, y) = (((rad - t) / (R - t)).asin(), (rad / R).asin());
            let side = if r.u() < 0.5 { 1.0 } else { -1.0 };
            b.turn = PI + run.spin + side * r.r(x, y);
            (vec![run, a, b], t)
        }
        "peanut" => {
            // two holes that overlap along the run, a seam at their waist
            run.segs = 2;
            let rad = r.r(0.004, 0.006);
            let gap = r.r(0.5, 1.6) * rad;
            let t = r.r(0.0003, 0.0014);
            let a = thin(r, rad, false, FRAC_PI_2, 0.0, 0.0, -gap / 2.0);
            let b = thin(r, rad, false, FRAC_PI_2, 0.0, 0.0, gap / 2.0);
            run.spin = r.r(0.8 * (rad / R * 0.5), ((rad + t) / (R - t) * 1.05).min(1.0).asin());
            (vec![run, a, b], t)
        }
        "swap" => {
            // many rulings into one hole or off one branch
            run.segs = 3 + r.k(5);
            let t = r.r(0.0004, 0.0016);
            let rad = r.r(0.003, 0.0063);
            let add = r.u() < 0.5;
            let off = r.r(-0.001, 0.001); let mut p = thin(r, rad, add, FRAC_PI_2, 0.0, off, 0.0);
            p.segs = 3 + r.k(5);
            (vec![run, p], t)
        }
        _ => panic!("kind"),
    }
}
fn main() {
    std::panic::set_hook(Box::new(|i| eprintln!("PANIC {i}")));
    let a: Vec<String> = std::env::args().collect();
    let tol = Tol::witness();
    if a[1] == "specs" {
        // id|stages|t|r,slope,lo,hi,segs,spin,tilt,turn,x,y,z,add,move_lo,move_hi,poly;...
        for line in std::io::stdin().lines() {
            let line = line.unwrap();
            let f: Vec<&str> = line.split('|').collect();
            if f.len() < 4 { continue; }
            let ps: Vec<Prim> = f[3].split(';').filter(|x| !x.trim().is_empty()).map(|p| {
                let v: Vec<f64> = p.split(',').map(|x| x.trim().parse().unwrap()).collect();
                Prim { r: v[0], slope: v[1], lo: v[2], hi: v[3], segs: v[4] as usize, spin: v[5], tilt: v[6], turn: v[7], shift: Vec3::new(v[8], v[9], v[10]),
                    add: v[11] > 0.5, move_lo: v[12] > 0.5, move_hi: v[13] > 0.5, poly: v[14] > 0.5 }
            }).collect();
            body(f[0], "spec", &ps, f[2].trim().parse().unwrap(), f[1], 7, tol);
        }
        return;
    }
    let (kind, seed, from, n, stages) = (&a[1], a[2].parse::<u64>().unwrap(), a[3].parse::<u64>().unwrap(), a[4].parse::<u64>().unwrap(), a.get(5).cloned().unwrap_or("nos".into()));
    for k in from..from + n {
        let mut r = Rng(seed.wrapping_mul(1_000_003).wrapping_add(k * 7919));
        for _ in 0..3 { r.u(); }
        let (ps, t) = made(kind, &mut r);
        let id = format!("{kind}/{seed}/{k}");
        body(&id, kind, &ps, t, &stages, k, tol);
    }
}
fn body(id: &str, kind: &str, ps: &[Prim], t: f64, stages: &str, k: u64, tol: Tol) {
    {
        if stages.contains('d') { println!("{id} DESC t={t} {ps:?}"); }
        let b = match build(ps, tol) { Ok(b) => b, Err(e) => { println!("{id} NOBODY {e}"); return } };
        let mut kept = None;
        if stages.contains('n') {
            let (s, g) = one(&b, ps, t, &[], t, tol, k);
            println!("{id} native t={t:.6} {:?} {s}", cells(&b));
            if stages.contains('g') { if let Some(g) = &g { for (e, r) in g.edges() { let c = g.get_curve_geom(r.curve).and_then(topo::CurveGeom::certified).unwrap(); let (a, z) = c.params(); let c = c.carrier(); println!("{id}   edge {e:?} {:?} {:?} {:?}", c.eval(a), c.eval((a + z) / 2.0), c.eval(z)); } } }
            kept = g;
        }
        if stages.contains('o') {
            let ends = flat(&b);
            let outer: Vec<FaceKey> = ends;
            if kind != "blind" { let (s, _) = one(&b, ps, t, &outer, 0.0, tol, k); println!("{id} open {s}"); }
        }
        if stages.contains('s') {
            match read_back(&b, tol) {
                Err(e) => println!("{id} step {e}"),
                Ok(b2) => { let (s, _) = one(&b2, ps, t, &[], t, tol, k); println!("{id} step {:?} {s}", cells(&b2)); }
            }
        }
        if let (true, Some(g)) = (stages.contains('p'), kept) {
            let v = vol(&g, tol).0;
            match read_back(&g, tol) {
                Err(e) => println!("{id} post-rb !!{e}"),
                Ok(b2) => { let w = vol(&b2, tol).0; println!("{id} post-rb {} {:?} {}", if (v - w).abs() > 1e-8 * v + 2e-2 * tol.eps() { "!!VOL" } else { "ok" }, cells(&b2), cells(&g) == cells(&b2)); }
            }
            match topo::shell(&g, t / 5.0, tol, WorkAllowance::ONE) {
                Err(e) => println!("{id} post-shell REF {}", short(&format!("{e:?}"))),
                Ok(s) => { let (n, bad) = records(&s.body, tol.eps());
                    // wall of the wall: outer less inset t/5, and the cavity grown by t/5
                    let q = t / 5.0;
                    let i = |x: f64| build(&ps.iter().map(|p| p.inset(x, x)).collect::<Vec<_>>(), tol).ok().map(|b| vol(&b, tol).0);
                    let want = match (i(0.0), i(q), i(t - q), i(t)) { (Some(a), Some(b), Some(c), Some(d)) => Some(a - b + c - d), _ => None };
                    let w = vol(&s.body, tol).0;
                    println!("{id} post-shell {} tier3 {:?} rec {n} bad {bad}", match want { Some(x) if (x - w).abs() > 1e-7 * x + 2e-2 * tol.eps() => format!("!!VOL {w:e} {x:e}"), Some(_) => "ok".into(), None => "noref".into() }, topo::validate_geometric(&s.body, tol).is_ok()); }
            }
            // half of it, cut by a plane block through the axis region
            let block = finished("block", prism_at(vec![(Point2::new(-0.2, -0.2), 0.0), (Point2::new(0.2, -0.2), 0.0), (Point2::new(0.2, 0.00031), 0.0), (Point2::new(-0.2, 0.00031), 0.0)], -0.3, 0.6, tol), tol);
            let two = [topo::subtract(&g, &block, tol), topo::intersect(&g, &block, tol)].map(|m| match m { Ok(BooleanResult::Body(m)) => Ok(vol(&m.body, tol).0), Ok(_) => Ok(0.0), Err(e) => Err(short(&format!("{e:?}"))) });
            match two { [Ok(a), Ok(b)] => println!("{id} post-cut {}", if (a + b - v).abs() > 1e-7 * v + 4e-2 * tol.eps() { format!("!!VOL {a:e}+{b:e} vs {v:e}") } else { "ok".into() }), [x, y] => println!("{id} post-cut REF {x:?} {y:?}") }
        }
    }
}
