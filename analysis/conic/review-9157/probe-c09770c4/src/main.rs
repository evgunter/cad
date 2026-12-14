#![allow(clippy::all, unused)]
//! Reviewer probe, PR 9157 at c09770c4: two circles' pairing gap (`circle_gap`) against a sampled
//! locus distance, and against the ellipse arm on the ellipses of the radii twice.
use geom::{Circle, Conic, Ellipse, Frame};
use geom_core::{Point3, Size, Vec3};
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn uni(&mut self) -> f64 { (self.next() >> 11) as f64 / (1u64 << 53) as f64 }
    fn sym(&mut self) -> f64 { 2.0 * self.uni() - 1.0 }
    fn pick(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
    fn vec(&mut self) -> Vec3<f64> { loop { let v = Vec3::new(self.sym(), self.sym(), self.sym()); if v.norm() > 0.3 { return v * (1.0 / v.norm()); } } }
}
fn size(x: f64) -> Size<f64> { Size::fixture(x) }
/// distance from p to the circle (centre c, unit normal n, radius r)
fn dist(p: Point3<f64>, c: Point3<f64>, n: Vec3<f64>, r: f64) -> f64 {
    let d = p - c; let h = d.dot(n) / n.norm(); let rho = (d.dot(d) - h * h).max(0.0).sqrt();
    (h * h + (rho - r) * (rho - r)).sqrt()
}
/// a lower bound on the locus distance: the largest sampled distance, both ways
fn hausdorff(a: &Circle<f64>, b: &Circle<f64>, ra: f64, rb: f64, fa: &Frame<f64>, fb: &Frame<f64>) -> f64 {
    let n = 1440; let mut m = 0.0f64;
    for k in 0..n {
        let t = k as f64 * core::f64::consts::TAU / n as f64;
        m = m.max(dist(Conic::point_at(a, t), fb.origin(), fb.axis(), rb)).max(dist(Conic::point_at(b, t), fa.origin(), fa.axis(), ra));
    }
    m
}
fn main() {
    let n: usize = std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(20000);
    let mut r = Rng(0x2545F4914F6CDD1D);
    let u = f64::EPSILON * 0.5;
    let (mut bad, mut worst_under, mut worst_over, mut asym) = (0usize, 0.0f64, 0.0f64, 0usize);
    let (mut e_lt, mut e_gt, mut worst_e_lt, mut worst_e_gt, mut mixed_lt, mut worst_mixed_lt) = (0usize, 0usize, 0.0f64, 0.0f64, 0usize, 0.0f64);
    let (mut nan, mut tot) = (0usize, 0usize);
    let tilts = [0.0, 1e-16, 1e-12, 1e-9, 1e-6, 1e-3, 0.1, 0.7, 1.2, core::f64::consts::FRAC_PI_2];
    let dels = [0.0, 1e-15, -1e-15, 1e-12, 1e-9, 1e-6, 1e-3, 0.5, 9.0];
    let offs = [0.0, 1e-15, 1e-12, 1e-9, 1e-6, 1e-3, 1.0, 10.0];
    for it in 0..n {
        let r1 = 10f64.powf(-3.0 + 12.0 * r.uni());
        let r2 = r1 * (1.0 + dels[r.pick(dels.len())]);
        let far = [0.0, 1.0, 1e3, 1e6, 1e9][r.pick(5)];
        let c1 = Point3::new(r.sym() * far, r.sym() * far, r.sym() * far);
        let (n1, u1) = if r.pick(3) == 0 { (Vec3::unit_z(), Vec3::new(r.sym(), r.sym(), 0.0)) } else { (r.vec(), r.vec()) };
        if n1.cross(u1).norm() < 0.1 { continue; }
        let f1 = Frame::new(c1, n1, u1);
        let th = tilts[r.pick(tilts.len())] * if r.pick(2) == 0 { 1.0 } else { r.uni() };
        let about = f1.u_ref() * r.sym() + f1.v_ref() * r.sym();
        let about = about * (1.0 / about.norm());
        let side = f1.axis().cross(about);
        let mut n2 = f1.axis() * th.cos() + side * th.sin();
        if r.pick(3) == 0 { n2 = n2 * -1.0; }
        let off = offs[r.pick(offs.len())] * r1 * r.uni();
        let c2 = c1 + r.vec() * off;
        let u2 = r.vec();
        if n2.cross(u2).norm() < 0.1 { continue; }
        let f2 = Frame::new(c2, n2, u2);
        let (a, b) = (Circle::new(f1, size(r1)), Circle::new(f2, size(r2)));
        let (g, g2) = (a.pairing_gap(&b), b.pairing_gap(&a));
        tot += 1;
        if g.to_bits() != g2.to_bits() { asym += 1; }
        if g.is_nan() { nan += 1; continue; }
        let h = hausdorff(&a, &b, r1, r2, &f1, &f2);
        let scale = r1 + r2 + c1.x.abs().max(c1.y.abs()).max(c1.z.abs()) + g;
        let charge = geom_core::rounding_charge(Conic::speed_hi(&a) + Conic::speed_hi(&b) + g);
        // unsound where even the charged gap is under the sampled distance by more than the oracle's own f64 noise
        let under = (h - (g + charge)) / (u * scale);
        if under > 16.0 { bad += 1; if bad <= 5 { println!("UNDER by {under:.1} u*scale: gap {g:e} charge {charge:e} sampled {h:e} r1 {r1:e} r2 {r2:e} tilt {th:e} off {off:e} far {far:e}"); } }
        worst_under = worst_under.max(under);
        if h > 1e-9 * scale { worst_over = worst_over.max(g / h); }
        // the ellipse arm on the same loci
        let (ea, eb) = (Ellipse::new(f1, size(r1), size(r1)), Ellipse::new(f2, size(r2), size(r2)));
        let ge = ea.pairing_gap(&eb).max(eb.pairing_gap(&ea));
        let gm = Conic::pairing_gap(&a, &eb as &dyn Conic<f64>).max(Conic::pairing_gap(&eb, &a as &dyn Conic<f64>));
        if !ge.is_nan() {
            let d = (ge - g) / (u * scale);
            if d > 0.0 { e_gt += 1; worst_e_gt = worst_e_gt.max(d); } else if d < 0.0 { e_lt += 1; worst_e_lt = worst_e_lt.max(-d); }
            // is the ellipse arm itself under the sampled distance (charged)?
            let under_e = (h - (ge + charge)) / (u * scale);
            if under_e > 16.0 { mixed_lt += 1; worst_mixed_lt = worst_mixed_lt.max(under_e); }
        }
        if it < 0 { println!("{g:e} {ge:e} {gm:e}"); }
    }
    println!("pairs {tot}, NaN {nan}, order-asymmetric bits {asym}");
    println!("circle arm: charged gap under the sampled locus distance by > 16 u*scale: {bad}; worst (sampled - charged)/(u*scale) = {worst_under:.2}; worst gap/sampled = {worst_over:.4}");
    println!("ellipse arm on the ellipses of the radii twice: larger than circle arm in {e_gt} (worst {worst_e_gt:.1} u*scale), smaller in {e_lt} (worst {worst_e_lt:.1} u*scale); ellipse arm charged under the sampled distance by > 16 u*scale in {mixed_lt} (worst {worst_mixed_lt:.1})");
    // near-circular: circle r against ellipse (r, r(1+d)) on the same frame, and tilted, vs the circle arm on (r, r)
    println!("--- circle against a near-circular ellipse (general arm) beside circle against circle (circle arm), same frames");
    for &d in &[0.0, 1e-15, 1e-12, 1e-9, 1e-6] {
        let (mut lt, mut worst) = (0, 0.0f64);
        for _ in 0..3000 {
            let rr = 10f64.powf(-3.0 + 12.0 * r.uni());
            let f1 = Frame::new(Point3::new(r.sym(), r.sym(), r.sym()), r.vec(), r.vec());
            let th = tilts[r.pick(tilts.len())];
            let n2 = f1.axis() * th.cos() + f1.u_ref() * th.sin();
            let f2 = Frame::new(f1.origin() + r.vec() * (rr * offs[r.pick(4)]), n2, r.vec());
            let c = Circle::new(f1, size(rr));
            let gc = Conic::pairing_gap(&c, &Circle::new(f2, size(rr)) as &dyn Conic<f64>);
            let e = Ellipse::new(f2, size(rr), size(rr * (1.0 + d)));
            let ge = Conic::pairing_gap(&c, &e as &dyn Conic<f64>).max(Conic::pairing_gap(&e, &c as &dyn Conic<f64>));
            if ge.is_nan() { continue; }
            // the ellipse differs from the circle by at most rr*d: the ellipse arm should not read under circle arm - rr*d by more than rounding
            let short = (gc - rr * d - ge) / (u * (rr + gc));
            if short > 16.0 { lt += 1; }
            worst = worst.max(short);
        }
        println!("d={d:e}: ellipse arm under (circle arm - r*d) by > 16 u*(r+g) in {lt}/3000, worst {worst:.1}");
    }
    // axes an ulp apart: what a rounding-apart twin reads
    println!("--- one circle, the twin's axis re-squared (a rounding apart), same centre and radius");
    for &rr in &[1.0, 1e3, 1e6, 1e7, 1e8, 1e9] {
        let (mut worst, mut nz) = (0.0f64, 0);
        for _ in 0..2000 {
            let f1 = Frame::new(Point3::new(1.0, 2.0, 3.0), r.vec(), r.vec());
            let f2 = Frame::new(f1.origin(), f1.axis() * 3.0, f1.u_ref() * 0.7 + f1.v_ref() * 0.2);
            let g = Conic::pairing_gap(&Circle::new(f1, size(rr)), &Circle::new(f2, size(rr)) as &dyn Conic<f64>);
            if g != 0.0 { nz += 1; }
            worst = worst.max(g);
        }
        println!("r={rr:e}: gap nonzero in {nz}/2000, worst {worst:e}");
    }
}
