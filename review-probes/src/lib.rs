//! Shared: my own shapes, with their own areas and moments.
#![allow(clippy::all)]
use geom_core::{Point2, Tol};
use profile::{ProfileLoop, SketchPlane, ValidatedProfile, test_support::bulge_loop};
pub fn tol() -> Tol { Tol::witness() }
pub type Lp = Vec<(f64, f64, f64)>; // x, y, bulge to next
pub fn lp(l: &Lp) -> ProfileLoop<f64> { bulge_loop(l.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect()) }
pub fn poly(p: &[(f64, f64)]) -> Lp { p.iter().map(|&(x, y)| (x, y, 0.0)).collect() }
pub fn rect(x: f64, y: f64, w: f64, h: f64) -> Lp { poly(&[(x, y), (x + w, y), (x + w, y + h), (x, y + h)]) }
pub fn circ(x: f64, y: f64, r: f64) -> Lp { vec![(x - r, y, 1.0), (x + r, y, 1.0)] }
pub fn rev(l: &Lp) -> Lp { let n = l.len(); (0..n).map(|k| { let i = n - 1 - k; let j = (i + n - 1) % n; (l[i].0, l[i].1, -l[j].2) }).collect() }
pub fn rot(l: &Lp, k: usize) -> Lp { let mut l = l.clone(); l.rotate_left(k); l }
/// (∮ x dy, ∮ x²/2 dy), signed, by composite Gauss.
pub fn moments(l: &Lp) -> (f64, f64) {
    let g = [(-0.906179845938664, 0.236926885056189), (-0.538469310105683, 0.478628670499366), (0.0, 0.568888888888889), (0.538469310105683, 0.478628670499366), (0.906179845938664, 0.236926885056189)];
    let (mut a, mut m) = (0.0, 0.0);
    for i in 0..l.len() {
        let (x0, y0, b) = l[i]; let (x1, y1, _) = l[(i + 1) % l.len()];
        if b == 0.0 { let dy = y1 - y0; a += 0.5 * (x0 + x1) * dy; m += (x0 * x0 + x0 * x1 + x1 * x1) / 6.0 * dy; continue; }
        let s = 4.0 * b.atan(); let (dx, dy) = (x1 - x0, y1 - y0);
        let h = (1.0 - b * b) / (4.0 * b);
        let (cx, cy) = (0.5 * (x0 + x1) - h * dy, 0.5 * (y0 + y1) + h * dx);
        let r = ((x0 - cx).powi(2) + (y0 - cy).powi(2)).sqrt(); let t0 = (y0 - cy).atan2(x0 - cx);
        let n = 32; let w = s / n as f64;
        for k in 0..n { for (u, wt) in g { let t = t0 + w * (k as f64 + 0.5 + 0.5 * u); let x = cx + r * t.cos(); let d = r * t.cos() * 0.5 * w * wt; a += x * d; m += 0.5 * x * x * d; } }
    }
    (a, m)
}
pub fn valid(ls: &[Lp]) -> Result<ValidatedProfile<f64>, profile::ProfileError> { profile::Profile::new(SketchPlane::xy(), ls.iter().map(lp).collect()).validate(tol()) }
pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> f64 { self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb); ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64 }
    pub fn n(&mut self, k: usize) -> usize { ((self.u() * k as f64) as usize).min(k - 1) }
    pub fn shuffle(&mut self, n: usize) -> Vec<usize> { let mut v: Vec<usize> = (0..n).collect(); for i in (1..n).rev() { let j = self.n(i + 1); v.swap(i, j); } v }
}
pub struct Drawn { pub l: Lp, pub inside: Vec<usize> }
/// Draw a shape in the disc (c, r) and recurse into discs strictly inside it or, for a C, in its mouth.
pub fn forest(rng: &mut Rng, c: (f64, f64), r: f64, up: &[usize], depth: usize, gap: f64, out: &mut Vec<Drawn>) {
    let th = rng.u() * 6.2831853;
    let at = |x: f64, y: f64| (c.0 + r * (x * th.cos() - y * th.sin()), c.1 + r * (x * th.sin() + y * th.cos()));
    let me = out.len(); let mut inn: Vec<(f64, f64, f64)> = vec![]; let mut sib: Vec<(f64, f64, f64)> = vec![];
    let g = gap / r;
    let raw: Lp = match rng.n(6) {
        0 => { if rng.u() < 0.5 { inn.push((0.0, 0.0, 1.0 - g)) } else { for k in 0..3 { let a = k as f64 * 2.0944; inn.push((0.5 * a.cos(), 0.5 * a.sin(), 0.4)) } } vec![(-1.0, 0.0, 1.0), (1.0, 0.0, 1.0)] }
        1 => { let n = 3 + rng.n(5); inn.push((0.0, 0.0, (3.14159265358979 / n as f64).cos() - g.max(1e-3))); (0..n).map(|k| { let a = 6.283185307179586 * k as f64 / n as f64; (a.cos(), a.sin(), 0.0) }).collect() }
        2 => { // C: annulus open at +x; child in the metal, sibling in the mouth
            let o = 0.6f64; let ri = 0.5; let b_o = ((6.283185307179586 - 2.0 * o) / 4.0).tan(); let p = |r: f64, a: f64| (r * a.cos(), r * a.sin());
            let (a, d, e, f) = (p(1.0, o), p(1.0, -o), p(ri, -o), p(ri, o));
            inn.push((-0.75, 0.0, 0.2)); inn.push((0.0, 0.75, 0.2)); sib.push((0.0, 0.0, 0.45)); sib.push((0.7, 0.0, 0.2));
            vec![(a.0, a.1, b_o), (d.0, d.1, 0.0), (e.0, e.1, -b_o), (f.0, f.1, 0.0)] }
        3 => { inn.push((0.7, 0.0, 0.25)); inn.push((-0.7, 0.0, 0.25)); inn.push((0.0, 0.0, 0.25)); vec![(-0.6, -0.4, 0.0), (0.6, -0.4, 1.0), (0.6, 0.4, 0.0), (-0.6, 0.4, 1.0)] }
        4 => { // concave sides: siblings under each chord
            inn.push((0.0, 0.0, 0.25)); sib.push((0.62, 0.0, 0.12)); sib.push((-0.62, 0.0, 0.12)); let q = 0.7; let b = -0.4; vec![(-q, -q, b), (q, -q, b), (q, q, b), (-q, q, b)] }
        _ => { // shallow lens with child in the bulge past the chord
            inn.push((0.0, 0.33, 0.12)); inn.push((0.0, -0.33, 0.12)); vec![(-0.95, 0.0, 0.55), (0.95, 0.0, 0.55)] }
    };
    let l: Lp = raw.iter().map(|&(x, y, b)| { let p = at(x, y); (p.0, p.1, b) }).collect();
    let l = if rng.u() < 0.5 { rev(&l) } else { l }; let k = rng.n(l.len());
    out.push(Drawn { l: rot(&l, k), inside: up.to_vec() });
    if depth == 0 { return; }
    let mut under = up.to_vec(); under.push(me);
    for (x, y, s) in inn { if s > 0.05 && rng.u() < 0.75 { let p = at(x, y); let s2 = if s > 0.9 { s } else { s * (0.6 + 0.3 * rng.u()) }; forest(rng, p, s2 * r, &under, depth - 1, gap, out) } }
    for (x, y, s) in sib { if rng.u() < 0.75 { let p = at(x, y); forest(rng, p, s * 0.9 * r, up, depth - 1, gap, out) } }
}
