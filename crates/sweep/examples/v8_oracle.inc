/// Closed-form volume of the unit ball inside an intersection of half-spaces
/// `n·x <= h` (unit `n`): `(Σ h_i A_i + S)/3`, `A_i` the face's area in the
/// ball and `S` the sphere's area inside by Gauss-Bonnet, whose `2πk` is
/// settled by a coarse count.
#[derive(Clone, Copy, Debug)]
pub struct Hs {
    pub n: Vec3<f64>,
    pub h: f64,
}

fn basis(n: Vec3<f64>) -> (Vec3<f64>, Vec3<f64>) {
    let e = if n.x.abs() < 0.6 { Vec3::unit_x() } else { Vec3::unit_y() };
    let u = (e - n * n.dot(e)).normalize();
    (u, n.cross(u))
}

/// Intersect a list of parameter intervals on [0, 2π) with the arc on which
/// `A cos t + B sin t <= C`.
fn clip_arc(arcs: &mut Vec<(f64, f64, usize, usize)>, a: f64, b: f64, c: f64, who: usize) {
    use core::f64::consts::TAU;
    let r = a.hypot(b);
    if r <= c {
        return;
    }
    if -r >= c {
        arcs.clear();
        return;
    }
    let phi = b.atan2(a);
    let w = (c / r).acos();
    // allowed: t in [phi + w, phi + 2π − w]
    let (lo, hi) = (phi + w, phi + TAU - w);
    let mut out = Vec::new();
    for &(s, e, ws, we) in arcs.iter() {
        for k in -2..=2 {
            let (l, m) = (lo + TAU * f64::from(k), hi + TAU * f64::from(k));
            let (s2, w1) = if l > s { (l, who) } else { (s, ws) };
            let (e2, w2) = if m < e { (m, who) } else { (e, we) };
            if e2 > s2 {
                out.push((s2, e2, w1, w2));
            }
        }
    }
    *arcs = out;
}

const NONE: usize = usize::MAX;

pub fn ball_volume(hs: &[Hs]) -> f64 {
    use core::f64::consts::{PI, TAU};
    // S coarse
    let n = 20_000_u32;
    let ga = PI * (3.0 - 5.0_f64.sqrt());
    let mut cnt = 0u32;
    for i in 0..n {
        let z = 1.0 - 2.0 * (f64::from(i) + 0.5) / f64::from(n);
        let r = (1.0 - z * z).sqrt();
        let t = ga * f64::from(i);
        let p = Vec3::new(r * t.cos(), r * t.sin(), z);
        if hs.iter().all(|q| q.n.dot(p) <= q.h) {
            cnt += 1;
        }
    }
    let coarse = 4.0 * PI * f64::from(cnt) / f64::from(n);
    let mut s = 0.0; // modulo 2π
    let mut flux = 0.0;
    for (i, p) in hs.iter().enumerate() {
        if p.h <= -1.0 {
            return 0.0;
        }
        if p.h >= 1.0 {
            continue;
        }
        let r = (1.0 - p.h * p.h).sqrt();
        let (u, v) = basis(p.n);
        let mut arcs = vec![(0.0, TAU, NONE, NONE)];
        for (j, q) in hs.iter().enumerate() {
            if i != j {
                clip_arc(&mut arcs, r * q.n.dot(u), r * q.n.dot(v), q.h - p.h * q.n.dot(p.n), j);
            }
        }
        let mut area = 0.0;
        for &(a, b, wa, wb) in &arcs {
            area += 0.5 * r * r * (b - a);
            s += p.h * (b - a);
            for (t, who, _end) in [(a, wa, false), (b, wb, true)] {
                if who == NONE {
                    continue;
                }
                // half of the corner's exterior angle: each corner is met by two arcs
                let q = hs[who];
                let x = p.n * p.h + (u * t.cos() + v * t.sin()) * r;
                // conormal directions out of each cap, tangent to the sphere
                let ni = (p.n - x * p.n.dot(x)).normalize();
                let nj = (q.n - x * q.n.dot(x)).normalize();
                s -= 0.5 * ni.dot(nj).clamp(-1.0, 1.0).acos();
            }
        }
        // segments
        for (j, q) in hs.iter().enumerate() {
            if i == j {
                continue;
            }
            let (qa, qb) = (q.n.dot(u), q.n.dot(v));
            let l = qa.hypot(qb);
            if l < 1e-14 {
                if q.h - p.h * q.n.dot(p.n) < 0.0 {
                    area = 0.0;
                }
                continue;
            }
            let d = (q.h - p.h * q.n.dot(p.n)) / l; // line at distance d along (qa,qb)/l
            if d.abs() >= r {
                continue;
            }
            let (nx, ny) = (qa / l, qb / l);
            let half = (r * r - d * d).sqrt();
            let (mut lo, mut hi) = (-half, half);
            for (k, w) in hs.iter().enumerate() {
                if k == i || k == j {
                    continue;
                }
                let (wa, wb) = (w.n.dot(u), w.n.dot(v));
                let c = w.h - p.h * w.n.dot(p.n) - d * (wa * nx + wb * ny);
                let g = -wa * ny + wb * nx;
                if g.abs() < 1e-14 {
                    if c < 0.0 {
                        hi = lo;
                    }
                } else if g > 0.0 {
                    hi = hi.min(c / g);
                } else {
                    lo = lo.max(c / g);
                }
            }
            if hi > lo {
                area += 0.5 * d * (hi - lo);
            }
        }
        flux += p.h * area;
    }
    let k = ((coarse - s) / TAU).round();
    let s = s + TAU * k;
    (flux + s) / 3.0
}

/// SplitMix64.
pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn r(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.u()
    }
    pub fn dir(&mut self) -> Vec3<f64> {
        let z = self.r(-1.0, 1.0);
        let t = self.r(0.0, core::f64::consts::TAU);
        let r = (1.0 - z * z).sqrt();
        Vec3::new(r * t.cos(), r * t.sin(), z)
    }
    pub fn pick(&mut self, n: usize) -> usize {
        ((self.u() * n as f64) as usize).min(n - 1)
    }
}
