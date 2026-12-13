#![allow(clippy::all, unused)]
//! Reviewer probe, PR 9157 at 25c48fa6: (1) hunt for a pair `same_locus` reads one
//! whose `pairing_gap` is not (0, 0); (2) the derived centre's height over the
//! stored plane of an arc-held ellipse, exactly.
use geom::{Circle, Conic, Ellipse, Frame};
use geom_core::exact::Expansion;
use geom_core::{Point3, Size, Vec3};
use std::collections::BTreeMap;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn uni(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn sym(&mut self) -> f64 { 2.0 * self.uni() - 1.0 }
    fn pick(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn vec(&mut self) -> Vec3<f64> { Vec3::new(self.sym(), self.sym(), self.sym()) }
}
fn size(x: f64) -> Size<f64> { Size::fixture(x) }
fn e(i: usize, s: f64) -> Vec3<f64> { let mut v = [0.0; 3]; v[i] = s; Vec3::new(v[0], v[1], v[2]) }
fn sgn(r: &mut Rng) -> f64 { if r.pick(2) == 0 { 1.0 } else { -1.0 } }
fn frame(r: &mut Rng, kind: usize, o: Point3<f64>) -> Frame<f64> {
    match kind {
        0 => { let i = r.pick(3); let j = (i + 1 + r.pick(2)) % 3; let k = 3 - i - j; let (a, b) = (sgn(r), sgn(r)); Frame::new(o, e(k, a), e(i, b)) }
        1 => { // in-plane rotation: axis on the grid, seam anywhere in the plane
            let k = r.pick(3); let (i, j) = ((k + 1) % 3, (k + 2) % 3);
            let u = e(i, r.sym()) + e(j, r.sym()); let s = sgn(r); Frame::new(o, e(k, s), u) }
        _ => loop { let (n, u) = (r.vec(), r.vec()); if n.norm() > 0.2 && n.cross(u).norm() > 0.2 { return Frame::new(o, n, u); } },
    }
}
fn semi(r: &mut Rng) -> f64 {
    match r.pick(5) { 0 => 2f64.powi(r.pick(40) as i32 - 10), 1 => 3.7, 2 => 1e9 / 3.0, 3 => 10f64.powf(-3.0 + 15.0 * r.uni()), _ => (1 + r.pick(9)) as f64 * 0.1 }
}
fn main() {
    let n: usize = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(20000);
    let mut r = Rng(0x9E3779B97F4A7C15);
    let mut stats: BTreeMap<(String, bool), usize> = BTreeMap::new();
    let mut worst: BTreeMap<String, (f64, String)> = BTreeMap::new();
    let mut note = |tag: &str, a: &dyn Conic<f64>, b: &dyn Conic<f64>| {
        if a.same_locus(b) != Some(true) { return; }
        let g = (a.pairing_gap(b), b.pairing_gap(a));
        let zero = g == (0.0, 0.0);
        *stats.entry((tag.to_string(), zero)).or_default() += 1;
        if !zero {
            let m = if g.0.is_nan() || g.1.is_nan() { f64::INFINITY } else { g.0.max(g.1) };
            let w = worst.entry(tag.to_string()).or_insert((0.0, String::new()));
            if m >= w.0 { *w = (m, format!("gaps {g:?} speed {:e}\n   a={a:?}\n   b={b:?}", a.speed_hi())); }
        }
    };
    for _ in 0..n {
        let kind = r.pick(3);
        let far = [1.0, 1e3, 1e6, 1e9][r.pick(4)];
        let o = match r.pick(3) { 0 => Point3::new((r.pick(9) as f64 - 4.0) * far, 2.0, -3.0 * far), 1 => Point3::new(r.sym() * far, r.sym() * far, r.sym() * far), _ => Point3::new(0.0, 0.0, 0.0) };
        let f = frame(&mut r, kind, o);
        let (a, b) = (semi(&mut r), semi(&mut r));
        let cen = Ellipse::new(f, size(a), size(b));
        let anc = Ellipse::anchored_on(f, size(a), size(b));
        let k = ["grid", "inplane", "tilt"][kind];
        for (form, x) in [("centre", cen), ("arc", anc)] {
            for (i, y) in x.restatements().iter().enumerate() { note(&format!("{k}/{form}/restatement{i}"), &x, y); }
            let q = x.quarter_turned_where(1.0);
            note(&format!("{k}/{form}/quarter"), &x, &q);
            for (i, y) in q.restatements().iter().enumerate() { note(&format!("{k}/{form}/quarter+restatement{i}"), &x, y); }
            let s1 = x.seamed_near(r.uni() * 6.3); let s2 = x.seamed_near(r.uni() * 6.3);
            note(&format!("{k}/{form}/seamed"), &x, &s1);
            note(&format!("{k}/{form}/seamed-seamed"), &s1, &s2);
            note(&format!("{k}/{form}/seamed-reversed"), &s1, &s2.reversed());
        }
        // centre-held against arc-held: at the arc's derived centre, and anchored at the centre-held's vertices
        for seam in [0.0, 1.6, 3.1, 4.7] {
            let arc = anc.seamed_near(seam);
            let at_derived = Ellipse::new(Conic::frame(&anc), size(a), size(b));
            note(&format!("{k}/centre-at-derived vs arc"), &at_derived, &arc);
            note(&format!("{k}/centre-at-derived(quarter) vs arc"), &at_derived.quarter_turned_where(1.0), &arc);
            for (va, sa, sb, uu) in [(f.u_ref() * a, a, b, f.u_ref()), (f.v_ref() * b, b, a, f.v_ref()), (f.u_ref() * -a, a, b, f.u_ref() * -1.0)] {
                let an2 = Ellipse::anchored_on(Frame::new(f.origin() + va, f.axis(), uu), size(sa), size(sb));
                note(&format!("{k}/centre vs arc-at-vertex"), &cen, &an2);
                note(&format!("{k}/arc vs arc-at-vertex"), &arc, &an2.seamed_near(seam + 1.0));
            }
        }
        // circles
        let c = Circle::new(f, size(a));
        note(&format!("{k}/circle/half"), &c, &Circle::new(f.half_turned(), size(a)));
        note(&format!("{k}/circle/reversed"), &c, &Circle::new(f.reversed(), size(a)));
        note(&format!("{k}/circle/quarter"), &c, &Circle::new(f.quarter_turned(), size(a)));
        note(&format!("{k}/circle/ellipse"), &c, &Ellipse::new(f, size(a), size(a)));
        note(&format!("{k}/circle/ellipse-quarter"), &c, &Ellipse::new(f, size(a), size(a)).quarter_turned_where(1.0));
        note(&format!("{k}/circle/ellipse-arc"), &c, &Ellipse::anchored_on(f.with_origin(f.origin() + f.u_ref() * a), size(a), size(a)).seamed_near(r.uni() * 6.3));
        let g = Frame::new(f.origin(), f.axis(), f.u_ref() * r.sym() + f.v_ref() * r.sym());
        note(&format!("{k}/circle/other-seam"), &c, &Circle::new(g, size(a)));
    }
    drop(note);
    let (mut z, mut nz) = (0, 0);
    for ((tag, zero), c) in &stats { println!("{} {:<50} {}", if *zero { "ZERO   " } else { "NONZERO" }, tag, c); if *zero { z += c } else { nz += c } }
    println!("one-locus pairs: {} zero, {} nonzero", z, nz);
    for (tag, (m, s)) in &worst { println!("WORST {tag}: {m:e}\n   {s}"); }
    // (2) the derived centre against the stored plane
    println!("--- derived centre's exact height over the stored plane (anchor, axis), arc-held, tilted");
    for &a in &[1.0, 1e3, 1e6, 1e9] {
        let (mut off, mut worst, mut tot) = (0, 0.0f64, 0);
        for _ in 0..2000 {
            let o = Point3::new(r.sym() * 10.0, r.sym() * 10.0, r.sym() * 10.0);
            let f = frame(&mut r, 2, o);
            let x = Ellipse::anchored_on(f, size(a), size(a * 0.4)).seamed_near(r.uni() * 6.3);
            let c = x.centre().coordinates();
            let (s, nn) = x.plane();
            let h = Expansion::difference_dot([c.x, c.y, c.z], [s.x, s.y, s.z], [nn.x, nn.y, nn.z]).compressed();
            tot += 1;
            if !h.components().is_empty() { off += 1; worst = worst.max(h.estimate().abs()); }
        }
        println!("a={a:e}: derived centre off the stored plane in {off}/{tot}, worst |height| {worst:e} (the anchor's height is 0 by definition)");
    }
    // (3) one circle under two seams: an exact pair off the grid (the seam's two in-plane
    // components swapped: one |u|^2 in R, so one locus exactly), and a generic other seam
    println!("--- one circle, two seams (same stored centre, axis, radius)");
    for &rad in &[1.0, 3.7, 1e3, 1e6, 1e7, 1e9] {
        let (mut exact_pairs, mut exact_nonzero, mut worst_exact, mut worst_generic) = (0, 0, 0.0f64, 0.0f64);
        for _ in 0..4000 {
            let o = Point3::new(r.sym() * 10.0, r.sym() * 10.0, 3.0);
            let (ux, uy) = (r.sym(), r.sym());
            let f = Frame::new(o, Vec3::unit_z(), Vec3::new(ux, uy, 0.0));
            let u = f.u_ref();
            let g = Frame::new(o, Vec3::unit_z(), Vec3::new(u.y, u.x, 0.0));
            let (c1, c2) = (Circle::new(f, size(rad)), Circle::new(g, size(rad)));
            let gap = c1.pairing_gap(&c2).max(c2.pairing_gap(&c1));
            if c1.same_locus(&c2) == Some(true) && !c1.restates(&c2) {
                exact_pairs += 1;
                if gap != 0.0 { exact_nonzero += 1; }
                worst_exact = worst_exact.max(gap);
            }
            let h = Frame::new(o, Vec3::unit_z(), Vec3::new(r.sym(), r.sym(), 0.0));
            let c3 = Circle::new(h, size(rad));
            worst_generic = worst_generic.max(c1.pairing_gap(&c3).max(c3.pairing_gap(&c1)));
        }
        println!("r={rad:e}: swapped-seam pairs same_locus reads one (no restatement): {exact_pairs}, of them gap nonzero: {exact_nonzero}, worst gap {worst_exact:e}; generic other seam worst gap {worst_generic:e}");
    }
}
