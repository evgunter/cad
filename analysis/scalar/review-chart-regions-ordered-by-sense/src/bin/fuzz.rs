//! Thin and plain outlines at random against partners, by the public door,
//! under both senses, against the exact shared area of their rectangles.
use geom::Surface;
use geom_core::{Band, Point3, Tol};
use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use topo::test_support::{FaceGeometry, prism_ops};
use topo::*;
fn tol() -> Tol { Tol::witness() }
#[derive(Clone, Copy, Debug)]
struct R(f64, f64, f64, f64);
type Shape = (Vec<(f64, f64)>, Vec<R>);
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 11) as f64 / (1u64 << 53) as f64 }
    fn n(&mut self, k: usize) -> usize { (self.f() * k as f64) as usize % k }
}
fn rect(r: R) -> Shape { (vec![(r.0, r.2), (r.1, r.2), (r.1, r.3), (r.0, r.3)], vec![r]) }
fn bell(x: f64, y: f64, len: f64, w: f64, h: f64, n: f64) -> Shape {
    let p = [(0.0, -h), (w, -h), (w, 0.0), (len - w, 0.0), (len - w, -h), (len, -h), (len, h), (len - w, h), (len - w, n), (w, n), (w, h), (0.0, h)];
    (p.iter().map(|&(a, b)| (x + a, y + b)).collect(),
     vec![R(x, x + w, y - h, y + h), R(x + w, x + len - w, y, y + n), R(x + len - w, x + len, y - h, y + h)])
}
fn ell(x: f64, y: f64, l: f64, m: f64, t: f64) -> Shape {
    (vec![(x, y), (x + l, y), (x + l, y + t), (x + t, y + t), (x + t, y + m), (x, y + m)], vec![R(x, x + l, y, y + t), R(x, x + t, y + t, y + m)])
}
fn shared(a: &Shape, b: &Shape) -> f64 {
    a.1.iter().flat_map(|r| b.1.iter().map(move |s| (r.1.min(s.1) - r.0.max(s.0)).max(0.0) * (r.3.min(s.3) - r.2.max(s.2)).max(0.0))).sum()
}
fn face(b: &Body<f64>, up: bool) -> FaceKey {
    b.faces().find(|&(f, s)| matches!(b.face_surface(f), Ok(Surface::Plane { frame, .. }) if { let z = s.sense.signed(frame.axis().z); if up { z > 0.5 } else { z < -0.5 } })).unwrap().0
}
fn word(r: &Result<ChartOverlap, ChartRegionError>) -> String {
    match r { Ok(o) => format!("{o:?}"), Err(ChartRegionError::Escalated(d)) => format!("Esc({})", d.predicate.map_or("-", |p| p.name())), Err(e) => { let s = format!("{e:?}"); s.chars().take_while(|c| c.is_alphanumeric()).collect() } }
}
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let band = Band::linear(tol()).unwrap();
    let e = band.zero();
    let n: usize = std::env::args().nth(1).map_or(4000, |s| s.parse().unwrap());
    let mut rng = Rng(std::env::args().nth(2).map_or(88172645463325252, |s| s.parse().unwrap()));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = 0;
    for _ in 0..n {
        let thin = |g: &mut Rng, x: f64, y: f64| -> Shape {
            let w = e * [0.6, 1.2, 1.9, 2.5, 6.0, 13.0, 40.0][g.n(7)];
            match g.n(4) {
                0 => { let l = 0.2 + g.f(); rect(R(x, x + l, y, y + w)) }
                1 => ell(x, y, 0.2 + g.f(), 0.2 + g.f(), w),
                _ => { let (len, lw, h) = (0.3 + g.f(), (20.0 + 400.0 * g.f()) * e, (12.0 + 300.0 * g.f()) * e); bell(x, y, len, lw, h, w) }
            }
        };
        let a = thin(&mut rng, 0.0, 0.0);
        // The partner, put to a vertex or side of the thin one as often as not.
        let (px, py) = a.0[rng.n(a.0.len())];
        let nudge = |g: &mut Rng| [0.0, 0.0, 0.5 * e, -0.5 * e, 5.0 * e, -5.0 * e, 30.0 * e, -30.0 * e, 0.1, -0.1, 0.4, -0.7][g.n(12)];
        let (x, y) = (px + nudge(&mut rng), py + nudge(&mut rng));
        let (sx, sy) = (0.02 + rng.f(), 0.02 + rng.f());
        let b = match rng.n(6) {
            0 => rect(R(x, x + sx, y, y + sy)),
            1 => rect(R(x - sx, x, y, y + sy)),
            2 => rect(R(x, x + sx, y - sy, y)),
            3 => rect(R(x - sx, x, y - sy, y)),
            4 => ell(x, y, sx + 0.1, sy + 0.1, 0.05),
            _ => thin(&mut rng, x, y),
        };
        let truth = shared(&a, &b);
        let th = [0.0, 0.0, 0.3, 1.1, 2.7][rng.n(5)] ;
        let (s, c) = f64::sin_cos(th);
        let turn = |p: &Shape, k: usize| -> Vec<(f64, f64)> { let mut v: Vec<_> = p.0.iter().map(|&(x, y)| (c * x - s * y, s * x + c * y)).collect(); let m = v.len(); v.rotate_left(k % m); v };
        let (ka, kb) = (rng.n(12), rng.n(12));
        let rest = rng.n(2) == 0;
        let got = catch_unwind(AssertUnwindSafe(|| {
            let mk = |p: &[(f64, f64)], z| { let mut b = Body::<f64>::new(); let _ = prism_ops(&mut b, p, z, Point3::new, FaceGeometry::Certified, tol()); b };
            let ba = mk(&turn(&a, ka), (0.0, 1.0));
            let bb = mk(&turn(&b, kb), if rest { (1.0, 2.0) } else { (0.5, 1.0) });
            let (fa, fb) = (face(&ba, true), face(&bb, !rest));
            let flip = |b: &Body<f64>, f| b.flipped_face_sense_for_tests(f, tol()).unwrap();
            let (ta, tb) = (flip(&ba, fa), flip(&bb, fb));
            let ask = |a: &Body<f64>, b: &Body<f64>, same: bool| {
                let p = CarrierPremise::Decided(if same { Facing::Same } else { Facing::Opposite });
                [glued_pair_overlap(a, fa, b, fb, p, band), glued_pair_overlap(b, fb, a, fa, p, band)]
            };
            [ask(&ba, &bb, !rest), ask(&ta, &bb, rest), ask(&ba, &tb, rest), ask(&ta, &tb, !rest)]
        }));
        let Ok(got) = got else { *tally.entry("unbuilt".into()).or_default() += 1; continue };
        let width = |s: &Shape| { let mut p = 0.0; let mut ar = 0.0; let m = s.0.len(); for i in 0..m { let (q, r) = (s.0[i], s.0[(i + 1) % m]); p += (q.0 - r.0).hypot(q.1 - r.1); } for r in &s.1 { ar += 2.0 * (r.1 - r.0) * (r.3 - r.2); } ar / p / e };
        let thin_a = width(&a) <= 2.0; let thin_b = width(&b) <= 2.0;
        for (i, pair) in got.iter().enumerate() {
            for r in pair {
                let wrong = match r { Ok(ChartOverlap::Empty) => truth > e * e, Ok(ChartOverlap::PositiveArea) => truth <= 0.0, _ => false };
                // A sound pair read as inside-out.
                let wrong = wrong || (i == 0 && matches!(r, Err(ChartRegionError::SenseInverted { .. })));
                if wrong { bad += 1; if bad < 12 { println!("BAD senses {i} truth {truth:e} (thin {thin_a} {thin_b}) got {} a {:?} b {:?} th {th} rest {rest}", word(r), a.0, b.0); } }
                *tally.entry(format!("{} | thin {} | {:8} | {}", ["sound", "a turned", "b turned", "both turned"][i], u8::from(thin_a) + u8::from(thin_b), if truth > e * e { "shares" } else { "apart" }, word(r))).or_default() += 1;
            }
        }
    }
    println!("eps {e:e}, {n} pairs, BAD {bad}");
    for (k, v) in tally { println!("{v:7} {k}"); }
}
