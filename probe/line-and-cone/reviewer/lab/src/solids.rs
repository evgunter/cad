#![allow(warnings, clippy::all)]
//! `solids <from> <to>`: drawn cones against cones and blocks, every op both orders, against an integral of the drawing.
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution; use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{AtRestBody, BooleanResult, intersect, subtract, union};
type B = AtRestBody<f64>;
struct R(u64);
impl R { fn n(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); z ^ (z >> 31) }
 fn k(&mut self, n: usize) -> usize { (self.n() % n as u64) as usize } fn of<T: Copy>(&mut self, x: &[T]) -> T { x[self.k(x.len())] } fn u(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * (self.n() >> 11) as f64 / (1u64 << 53) as f64 } }
fn tol() -> Tol { Tol::witness() }
#[derive(Clone, Debug)] enum K { Turned(Vec<(f64, f64)>), Block([f64; 6]) }
#[derive(Clone, Debug)] struct S { k: K, m: Vec<(Vec3<f64>, f64, Vec3<f64>)> } // rotation axis,angle then shift, in turn
fn aff(m: &(Vec3<f64>, f64, Vec3<f64>)) -> Affine3<f64> { if m.1 == 0.0 { Affine3::translation(m.2) } else { let a = Affine3::rotation_about_axis(Point3::origin(), m.0, m.1); Affine3::translation(m.2) * a } }
impl S {
 fn body(&self) -> Option<B> { let c = self.clone(); std::panic::catch_unwind(move || { let b = match &c.k { K::Turned(p) => revolved_about_y(p.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(), Revolution::Full, tol()), K::Block(b) => brick::<f64>((b[0], b[1]), (b[2], b[3]), (b[4], b[5]), tol()) };
   let mut b = finished("drawn", b, tol()); for m in &c.m { let r = geom_core::test_support::rigid(&aff(m), tol()); b = finished("moved", topo::transform_rigid(&b, &r).unwrap(), tol()); } b }).ok() }
 fn rot(v: Vec3<f64>, a: Vec3<f64>, t: f64) -> Vec3<f64> { let (s, c) = t.sin_cos(); v * c + a.cross(v) * s + a * (a.dot(v) * (1.0 - c)) }
 fn back(&self, p: Vec3<f64>, d: bool) -> Vec3<f64> { let mut p = p; for m in self.m.iter().rev() { if !d { p = p - m.2; } if m.1 != 0.0 { p = Self::rot(p, m.0.normalize(), -m.1); } } p }
 fn has(&self, p: Vec3<f64>) -> bool { let p = self.back(p, false); match &self.k { K::Block(b) => p.x > b[0] && p.x < b[1] && p.y > b[2] && p.y < b[3] && p.z > b[4] && p.z < b[5],
   K::Turned(q) => { let r = p.x.hypot(p.z); let mut c = false; for i in 0..q.len() { let (a, b) = (q[i], q[(i + 1) % q.len()]); if (a.1 > p.y) != (b.1 > p.y) && r < a.0 + (p.y - a.1) / (b.1 - a.1) * (b.0 - a.0) { c = !c; } } c } } }
 fn cuts(&self, o: Vec3<f64>, d: Vec3<f64>, out: &mut Vec<f64>) { let (o, d) = (self.back(o, false), self.back(d, true)); let mut pl = |x: f64, dx: f64, c: f64| if dx != 0.0 { out.push((c - x) / dx) };
   match &self.k { K::Block(b) => { pl(o.x, d.x, b[0]); pl(o.x, d.x, b[1]); pl(o.y, d.y, b[2]); pl(o.y, d.y, b[3]); pl(o.z, d.z, b[4]); pl(o.z, d.z, b[5]); }
   K::Turned(q) => for i in 0..q.len() { let (a, b) = (q[i], q[(i + 1) % q.len()]); if a.1 == b.1 { if d.y != 0.0 { out.push((a.1 - o.y) / d.y) } } else if a.0 != 0.0 || b.0 != 0.0 { let m = (b.0 - a.0) / (b.1 - a.1); let (r0, r1) = (a.0 + m * (o.y - a.1), m * d.y);
      let (qa, qb, qc) = (d.x * d.x + d.z * d.z - r1 * r1, o.x * d.x + o.z * d.z - r0 * r1, o.x * o.x + o.z * o.z - r0 * r0); if qa.abs() < 1e-13 { if qb != 0.0 { out.push(-qc / qb / 2.0) } } else { let e = qb * qb - qa * qc; if e >= 0.0 { let e = e.sqrt(); out.push((-qb + e) / qa); out.push((-qb - e) / qa) } } } } } }
}
fn truth(a: &S, b: &S, f: &dyn Fn(bool, bool) -> bool) -> f64 { let n = 260; let l = 5.0; let d = Vec3::new(0.0113, 0.0171, 1.0).normalize(); let h = 2.0 * l / n as f64; let (mut v, mut c) = (0.0, vec![]);
  for i in 0..n { for j in 0..n { let o = Vec3::new(-l + h * (i as f64 + 0.5), -l + h * (j as f64 + 0.5), 0.0); c.clear(); a.cuts(o, d, &mut c); b.cuts(o, d, &mut c); c.sort_by(f64::total_cmp); for w in c.windows(2) { if w[1] - w[0] > 1e-12 { let m = o + d * (0.5 * (w[0] + w[1])); if f(a.has(m), b.has(m)) { v += w[1] - w[0]; } } } } } v * h * h * d.z }
fn turned(r: &mut R, s: f64) -> (Vec<(f64, f64)>, &'static str, f64, f64) { let h = r.of(&[0.4, 0.6, 1.0]); let q = r.of(&[1.0, 1.2, 0.8]); let up = r.k(2) == 0; let e = if up { s * h } else { -s * h };
  // returns also the outer wall's radius at 0 and its signed slope
  match r.k(8) { 0 => { let b = q + e; if b > 0.05 { (vec![(0.0, 0.0), (q, 0.0), (b, h), (0.0, h)], "frustum", q, e / h) } else { (vec![(0.0, 0.0), (q, 0.0), (0.0, q / s)], "cone", q, -s) } }
   1 | 2 => { let w = r.of(&[0.1, 0.2]); let q = q + if up { 0.0 } else { s * h }; (vec![(q - w, 0.0), (q, 0.0), (q + e, h), (q - w + e, h)], "tube", q, e / h) }
   3 => { let t = r.of(&[0.1f64, 0.2]).min(0.2 / s); let g = t * s; (vec![(0.0, 0.0), (q, 0.0), (q, 0.2), (q - g, 0.2 + t), (q, 0.2 + 2.0 * t), (q, 0.4 + 2.0 * t), (0.0, 0.4 + 2.0 * t)], "groove", q + 0.2 * s, -s) }
   4 => { let t = r.of(&[0.3, 0.5]); let w = s * t; if w < q { (vec![(q, t), (q - w, 0.0), (q + w, 0.0)], "ring", q + w, -s) } else { (vec![(0.0, 0.0), (q, 0.0), (0.0, q / s)], "cone", q, -s) } }
   5 => { let h = h.min(0.6 * q / s); (vec![(0.0, -0.3), (2.0, -0.3), (2.0, 0.0), (q, 0.0), (q - s * h, h), (0.0, h)], "boss", q, -s) }
   6 => { let d = 0.3; (vec![(0.4, -0.5), (2.0, -0.5), (2.0, d), (0.4 + s * d, d), (0.4, 0.0)], "sunk", 0.4, s) }
   _ => { let c = 0.2; (vec![(0.0, -0.5), (q, -0.5), (q, 0.0), (q - s * c, c), (0.0, c)], "chamfer", q, -s) } } }
fn name(e: &dyn std::fmt::Debug) -> String { let s = format!("{e:?}"); let mut w: Vec<&str> = s.split(|c: char| !c.is_alphanumeric()).filter(|w| w.len() > 4 && w.chars().next().unwrap().is_uppercase()).collect(); w.truncate(2); w.join("/") }
fn vol(b: &B) -> f64 { topo::test_support::pinned_volume("v", b, tol()).volume }
fn run(op: usize, a: &B, b: &B) -> Result<Option<(B, bool, usize)>, String> { let (a, b) = (a.clone(), b.clone()); std::panic::catch_unwind(move || { let r = match op { 0 => union(&a, &b, tol()), 1 => intersect(&a, &b, tol()), _ => subtract(&a, &b, tol()) }; match r { Ok(BooleanResult::Body(m)) => { let ok = topo::validate_pseudomanifold(&m.body, m.contacts(), tol()).is_ok(); let n = m.body.solids().count(); Ok(Some((m.body, ok, n))) } Ok(_) => Ok(None), Err(e) => Err(name(&e)) } }).unwrap_or_else(|_| Err("PANIC".into())) }
fn doc(seed: u64) -> String { let r = &mut R(seed.wrapping_mul(0x9234_5678_9abc_def1) ^ 1982); let eps = tol().eps(); let mut out = String::new();
  let s = r.of(&[0.02, 0.1, 0.25, 0.5, 1.0, 1.0, 3f64.sqrt().recip(), 2.0]); let (pa, na, qa, sa) = turned(r, s); let a = S { k: K::Turned(pa), m: vec![] };
  let y = Vec3::unit_y(); let z = Vec3::unit_z(); let mut what = String::new();
  let mut b = if r.k(3) > 0 { let t = if r.k(5) == 0 { s * r.of(&[1.0 + 1e-7, 1.01, 1.5]) } else { s }; let (pb, nb, _, _) = turned(r, t); what = nb.into(); let mut m = vec![]; if r.k(3) == 0 { m.push((Vec3::unit_x(), core::f64::consts::PI, Vec3::new(0.0, r.of(&[0.0, 0.5, 1.0, 0.7]), 0.0))); what += "~"; }
     let turn = r.of(&[0.0, 0.7, 0.3]); let sh = match r.k(6) { 0 | 1 => Vec3::new(0.0, 0.0, 0.0), 2 => Vec3::new(0.0, r.of(&[0.2, 0.4, 0.6, 1.0, -0.3, -0.1]), 0.0), 3 => Vec3::new(r.of(&[0.3, 0.1, 1.2]), r.of(&[0.0, 0.2]), 0.0), 4 => Vec3::new(r.u(-1.0, 1.0), r.u(-0.5, 0.5), r.u(-1.0, 1.0)), _ => Vec3::new(r.of(&[0.0, 0.2]), r.of(&[eps * 0.5, eps * 30.0, 1e-3]), 0.0) }; m.push((y, turn, sh)); if r.k(6) == 0 { m.push((z, r.of(&[2.0 * s.atan(), s.atan(), 0.4]), Vec3::new(0.0, 0.0, 0.0))); what += "/"; } S { k: K::Turned(pb), m } }
   else { let l = 6.0; let k = r.k(6); what = format!("block{k}"); match k {
     0 => S { k: K::Block([0.0, l / 2.0, -2.0, 2.0, -l / 2.0, l / 2.0]), m: vec![(y, r.of(&[0.0, 0.4]), Vec3::new(0.0, 0.0, 0.0))] }, // face through the axis
     1 => { let c = r.of(&[0.0, 0.3, 0.55]); let w = r.of(&[0.2, 0.3, 0.5]); S { k: K::Block([c, c + w, -1.5, 1.5, -w, w * r.of(&[1.0, 0.0])]), m: vec![(y, r.of(&[0.0, 0.7]), Vec3::new(0.0, 0.0, 0.0))] } }
     5 => S { k: K::Block([-3.0, 3.0, r.of(&[0.1, 0.2, 0.3]), 3.0, -3.0, 3.0]), m: vec![(y, 0.3, Vec3::new(0.0, 0.0, 0.0))] }, // level
     // an edge along or beside a ruling of a's outer wall: the block's corner edge x=0,z=0 leaned with the wall
     _ => { let w = r.of(&[0.3, 0.6]); let off = r.of(&[0.0, 0.0, eps * 0.5, eps * 3.0, eps * 30.0, eps * 300.0, 1e-3, 0.05]) * r.of(&[1.0, -1.0]); let lean = -(sa.atan()); let (x0, x1) = if r.k(2) == 0 { (0.0, w) } else { (-w, 0.0) }; what += &format!("off{:.1e}", off); let z0 = if r.k(2) == 0 { 0.0 } else { -w / 2.0 };
        // corner turned about its edge so that no face holds the axis plane
        S { k: K::Block([x0, x1, -r.of(&[2.0, 0.0]), 2.0, z0, z0 + w]), m: vec![(y, r.of(&[0.0, 0.3, 0.8]), Vec3::new(0.0, 0.0, 0.0)), (z, lean, Vec3::new(qa + off, 0.0, 0.0)), (y, r.of(&[0.0, 0.9]), Vec3::new(0.0, 0.0, 0.0))] } } } };
  let mut a = a; if r.k(2) == 0 { let g = (Vec3::new(0.3, 0.5, 0.8), r.u(0.1, 1.0), Vec3::new(0.1, -0.2, 0.3)); a.m.push(g); b.m.push(g); }
  if std::env::var_os("SHOW").is_some() { eprintln!("{a:?}\n{b:?}"); }
  let head = format!("{seed} s{s:.3} {na} {what}"); let (Some(ba), Some(bb)) = (a.body(), b.body()) else { return format!("{head} | NOBODY\n") };
  let (va, vb) = (vol(&ba), vol(&bb)); let both = truth(&a, &b, &|x, y| x && y); let ta = truth(&a, &b, &|x, _| x); if (ta - va).abs() > 0.03 { out += &format!("{head} | ORACLE {ta} {va}\n"); }
  let h = S { k: K::Block([0.13, 9.0, -9.0, 9.0, -9.0, 9.0]), m: vec![(y, 0.45, Vec3::new(0.0, 0.0, 0.0))] }.body().unwrap();
  for (nm, op, x, y, want) in [("aUb", 0, &ba, &bb, va + vb - both), ("bUa", 0, &bb, &ba, va + vb - both), ("aNb", 1, &ba, &bb, both), ("bNa", 1, &bb, &ba, both), ("a-b", 2, &ba, &bb, va - both), ("b-a", 2, &bb, &ba, vb - both)] {
    let line = match run(op, x, y) { Err(e) => format!("ERR {e}"), Ok(None) => format!("EMPTY{}", if want > 2e-2 { format!(" BAD want {want}") } else { String::new() }),
      Ok(Some((m, ok, n))) => { let v = vol(&m); let bad = (v - want).abs() > 2e-2; let (p, q) = (run(1, &m, &h), run(2, &m, &h)); let val = |x: &Result<Option<(B, bool, usize)>, String>| match x { Ok(None) => Ok(0.0), Ok(Some(b)) => Ok(vol(&b.0)), Err(e) => Err(e.clone()) }; let then = match (val(&p), val(&q)) { (Ok(i), Ok(j)) => if (i + j - v).abs() > 1e-6 { format!("THENBAD {i}+{j}!={v}") } else { "then".into() }, (Err(e), _) | (_, Err(e)) => format!("THENERR {e}") };
        format!("BODY n{n} v{v:.7}{}{} {then}", if bad { format!(" BAD want {want}") } else { String::new() }, if ok { "" } else { " INVALID" }) } }; out += &format!("{head} | {nm} | {line}\n"); }
  out }
fn main() { let a: Vec<u64> = std::env::args().skip(1).map(|s| s.parse().unwrap()).collect(); std::panic::set_hook(Box::new(|_| {})); let next = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(a[0])); let to = a[1];
  let hs: Vec<_> = (0..3).map(|_| { let next = next.clone(); std::thread::Builder::new().stack_size(256 << 20).spawn(move || loop { let s = next.fetch_add(1, std::sync::atomic::Ordering::SeqCst); if s >= to { break } let d = std::panic::catch_unwind(|| doc(s)).unwrap_or_else(|_| format!("{s} DOCPANIC\n")); print!("{d}"); }).unwrap() }).collect(); for h in hs { h.join().unwrap(); } }
