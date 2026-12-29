//! REVIEW PROBE 12187: two flat walls on a line, read by the gate and by an
//! oracle that shares nothing with it but the carriers' own points.
//! `fuzz SEED COUNT EPS MODE` prints one line per pair; `check` lines flag a miss.
use geom::{Curve3, NurbsCurve3};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};
use std::sync::Arc;
use topo::shell::rv::{PCurve, PEdge, pair, wall};

struct Rng(u64);
impl Rng {
    fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn u(&mut self) -> f64 {
        (self.n() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (self.r(a.ln(), b.ln())).exp()
    }
    fn sign(&mut self) -> f64 {
        if self.n() & 1 == 0 { 1.0 } else { -1.0 }
    }
    fn k(&mut self, n: u64) -> u64 {
        self.n() % n
    }
}
type P2 = (f64, f64);
/// The plane of a wall: a point of the line, the line's direction, and the
/// in-plane direction off it.
#[derive(Clone, Copy)]
struct Pl {
    o: Point3<f64>,
    x: Vec3<f64>,
    y: Vec3<f64>,
}
impl Pl {
    fn up(&self, p: P2) -> Point3<f64> {
        self.o + self.x * p.0 + self.y * p.1
    }
    fn down(&self, p: Point3<f64>) -> P2 {
        ((p - self.o).dot(self.x), (p - self.o).dot(self.y))
    }
}
struct W {
    pl: Pl,
    es: Vec<PEdge>,
    label: String,
}
impl W {
    fn at(&self, e: &PEdge, s: f64) -> P2 {
        match &e.curve {
            PCurve::Line => {
                let (p, q) = (self.pl.down(e.start.1), self.pl.down(e.end.1));
                (p.0 + (q.0 - p.0) * s, p.1 + (q.1 - p.1) * s)
            }
            PCurve::Carrier(c, (a, b), plus) => {
                let s = if *plus { s } else { 1.0 - s };
                self.pl.down(c.eval(a + (b - a) * s))
            }
        }
    }
    /// The stretches of the line in the wall, by parity at dense samples and
    /// bisection; samples crowd both ends, where a corner's slant is.
    fn set(&self) -> Vec<(f64, f64)> {
        let mut xs = Vec::new();
        for e in &self.es {
            let line = matches!(e.curve, PCurve::Line);
            let mut ss: Vec<f64> = vec![0.0];
            if !line {
                for i in 0..200 {
                    ss.push(1e-10 * 1e8f64.powf(f64::from(i) / 200.0));
                }
                for i in 1..1500 {
                    ss.push(0.01 + 0.98 * f64::from(i) / 1500.0);
                }
                for i in (0..200).rev() {
                    ss.push(1.0 - 1e-10 * 1e8f64.powf(f64::from(i) / 200.0));
                }
            }
            ss.push(1.0);
            // half-open sides: y >= 0 is up
            // and a corner is on one side for both its edges
            let mut prev = (0.0, self.pl.down(e.start.1).1);
            for &s in &ss[1..] {
                let y = if s == 1.0 {
                    self.pl.down(e.end.1).1
                } else {
                    self.at(e, s).1
                };
                if (y >= 0.0) != (prev.1 >= 0.0) {
                    let (mut lo, mut hi, up) = (prev.0, s, prev.1 >= 0.0);
                    for _ in 0..70 {
                        let m = 0.5 * (lo + hi);
                        if (self.at(e, m).1 >= 0.0) == up {
                            lo = m
                        } else {
                            hi = m
                        }
                    }
                    let mut x = self.at(e, 0.5 * (lo + hi)).0;
                    if line {
                        let (p, q) = (self.at(e, 0.0), self.at(e, 1.0));
                        x = p.0 + (q.0 - p.0) * p.1 / (p.1 - q.1);
                    }
                    xs.push(x);
                }
                prev = (s, y);
            }
        }
        xs.sort_by(f64::total_cmp);
        xs.chunks_exact(2).map(|c| (c[0], c[1])).collect()
    }
    /// How far `(x, 0)` is from the wall's boundary.
    fn deep(&self, x: f64) -> f64 {
        let mut best = f64::INFINITY;
        for e in &self.es {
            let d = |s: f64| {
                let p = self.at(e, s);
                (p.0 - x).hypot(p.1)
            };
            if matches!(e.curve, PCurve::Line) {
                let (p, q) = (self.at(e, 0.0), self.at(e, 1.0));
                let (vx, vy) = (q.0 - p.0, q.1 - p.1);
                let t = (((x - p.0) * vx - p.1 * vy) / (vx * vx + vy * vy)).clamp(0.0, 1.0);
                best = best.min(d(t));
                continue;
            }
            let n = 300;
            let v: Vec<f64> = (0..=n).map(|i| d(f64::from(i) / f64::from(n))).collect();
            for i in 0..=n as usize {
                if (i == 0 || v[i] <= v[i - 1]) && (i == n as usize || v[i] <= v[i + 1]) {
                    let (mut a, mut b) = (
                        (i as f64 - 1.0).max(0.0) / f64::from(n),
                        (i as f64 + 1.0).min(f64::from(n)) / f64::from(n),
                    );
                    let g = 0.618_033_988_749_894_9;
                    for _ in 0..70 {
                        let (c, e2) = (b - g * (b - a), a + g * (b - a));
                        if d(c) < d(e2) { b = e2 } else { a = c }
                    }
                    best = best.min(d(0.5 * (a + b))).min(v[i]);
                }
            }
        }
        best
    }
}

fn bezier(r: &mut Rng, pl: Pl, pts: &[P2], rational: bool, knot: Option<usize>) -> Curve3<f64> {
    let p = if pts.len() == 3 { 2 } else { 3 };
    let mut k = vec![0.0; p + 1];
    if let Some(mult) = knot {
        k.extend(std::iter::repeat_n(r.r(0.2, 0.8), mult));
    }
    k.extend(vec![1.0; p + 1]);
    let ctl: Vec<_> = pts.iter().map(|&q| pl.up(q)).collect();
    let w = (0..pts.len())
        .map(|_| if rational { r.log(0.2, 5.0) } else { 1.0 })
        .collect();
    Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(KnotVector::clamped(k, p).unwrap(), ctl, w).unwrap(),
    ))
}

/// An edge from `p` to `q`, leaving `p` along `dir` where it is an arc.
fn edge(
    r: &mut Rng,
    pl: Pl,
    id: u64,
    (vp, p): (u64, P2),
    (vq, q): (u64, P2),
    dir: Option<f64>,
    lab: &mut String,
) -> PEdge {
    let kind = r.k(5);
    let mk = |c| PEdge {
        edge: id,
        start: (vp, pl.up(p)),
        end: (vq, pl.up(q)),
        curve: c,
    };
    if kind == 0 && vp != vq {
        lab.push('l');
        return mk(PCurve::Line);
    }
    let a = dir.unwrap_or_else(|| r.r(0.0, 6.283));
    let h = r.log(0.02, 1.5);
    let c1 = (p.0 + h * a.cos(), p.1 + h * a.sin());
    let rnd = |r: &mut Rng| {
        (
            r.r(-1.5, 1.5),
            r.r(-1.0, 1.0) * if r.k(3) == 0 { 0.05 } else { 1.0 },
        )
    };
    let (mut pts, knot): (Vec<P2>, _) = match kind {
        1 => (vec![p, c1, q], None),
        2 | 0 => (vec![p, c1, rnd(r), q], None),
        3 => (vec![p, c1, rnd(r), rnd(r), q], Some(1)),
        _ => (vec![p, c1, rnd(r), rnd(r), rnd(r), rnd(r), q], Some(3)),
    };
    let rational = r.k(2) == 0;
    lab.push_str(&format!(
        "{}{}",
        ["b", "q", "c", "k", "x"][kind as usize],
        if rational { "r" } else { "" }
    ));
    let plus = r.k(2) == 0;
    if !plus {
        pts.reverse();
    }
    let c = bezier(r, pl, &pts, rational, knot);
    mk(PCurve::Carrier(c, (0.0, 1.0), plus))
}

fn angle(r: &mut Rng) -> f64 {
    let small = r.log(1e-6, 1.0) * r.sign();
    if r.k(2) == 0 {
        small
    } else {
        std::f64::consts::PI + small
    }
}

/// A wall with a corner at `(x, δ)` and random others.
fn random_wall(r: &mut Rng, pl: Pl, base: u64, corner: (u64, P2)) -> W {
    let mut label = String::new();
    let n = 1 + r.k(4);
    let mut vs = vec![corner];
    for i in 1..n {
        // Some other corners stand on the line, too.
        let y = if r.k(4) == 0 {
            0.0
        } else {
            r.r(0.05, 1.0) * r.sign()
        };
        vs.push((base + i, (r.r(-1.5, 1.5), y)));
    }
    let mut es = Vec::new();
    for i in 0..n as usize {
        let (p, q) = (vs[i], vs[(i + 1) % n as usize]);
        let dir = (p.1.1.abs() < 0.01).then(|| angle(r));
        // an arc into the corner at a slant: build it from there, and turn it
        if i + 1 == n as usize && r.k(2) == 0 && p.0 != q.0 {
            let d = Some(angle(r));
            let e = edge(r, pl, base + 50 + i as u64, q, p, d, &mut label);
            let c = match e.curve {
                PCurve::Carrier(c, s, plus) => PCurve::Carrier(c, s, !plus),
                l => l,
            };
            es.push(PEdge {
                edge: e.edge,
                start: e.end,
                end: e.start,
                curve: c,
            });
        } else {
            es.push(edge(r, pl, base + 50 + i as u64, p, q, dir, &mut label));
        }
        label.push('.');
    }
    // A hole.
    if r.k(4) == 0 {
        label.push('H');
        let (cx, cy, s) = (
            r.r(-1.0, 1.0),
            if r.k(2) == 0 { 0.0 } else { r.r(-0.3, 0.3) },
            r.log(0.01, 0.5),
        );
        let h = [
            (cx, cy),
            (cx + s, cy + s * r.r(-1.0, 1.0)),
            (cx + s * 0.3, cy + s),
        ];
        for i in 0..3usize {
            let dir = (h[i].1 == 0.0).then(|| angle(r));
            es.push(edge(
                r,
                pl,
                base + 80 + i as u64,
                (base + 90 + i as u64, h[i]),
                (base + 90 + (i as u64 + 1) % 3, h[(i + 1) % 3]),
                dir,
                &mut label,
            ));
        }
    }
    W { pl, es, label }
}

/// A wall bounded by one whole oval of a torus's section, one corner on it.
fn spiric_wall(r: &mut Rng, base: u64, delta: f64) -> W {
    let (maj, min) = (r.r(0.8, 1.5), r.r(0.1, 0.5));
    let c = Curve3::Spiric {
        frame: geom::Frame::new(
            Point3::new(0.1, 0.2, -0.1),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        ring: geom::RingTorus::fixture(maj, min, Tol::witness()),
        offset: r.r(-0.95, 0.95) * (maj - min),
    };
    let v0 = r.r(0.0, 6.0);
    let p = c.eval(v0);
    let t = c.deriv(v0).normalize();
    let n = Vec3::new(1.0, 0.0, 0.0);
    let a = angle(r);
    let x = t * a.cos() + n.cross(t) * a.sin();
    let y = n.cross(x);
    let pl = Pl {
        o: p - y * delta,
        x,
        y,
    };
    let two = r.k(2) == 0;
    let tau = std::f64::consts::TAU;
    let es = if two {
        let m = v0 + r.r(0.5, 5.5);
        let line = r.k(2) == 0;
        let e1 = PEdge {
            edge: base,
            start: (base, p),
            end: (base + 1, c.eval(m)),
            curve: PCurve::Carrier(c.clone(), (v0, m), true),
        };
        let e2 = PEdge {
            edge: base + 1,
            start: (base + 1, c.eval(m)),
            end: (base, p),
            curve: if line {
                PCurve::Line
            } else {
                PCurve::Carrier(c.clone(), (m, v0 + tau), true)
            },
        };
        vec![e1, e2]
    } else {
        vec![PEdge {
            edge: base,
            start: (base, p),
            end: (base, p),
            curve: PCurve::Carrier(c, (v0, v0 + tau), true),
        }]
    };
    W {
        pl,
        es,
        label: format!("spiric{two}"),
    }
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (seed, count, eps): (u64, u64, f64) = (
        a[1].parse().unwrap(),
        a[2].parse().unwrap(),
        a[3].parse().unwrap(),
    );
    let quiet = a.get(4).is_some_and(|m| m == "q");
    let band = Band::linear_at(Tol::witness(), eps).unwrap();
    let w = 2.0 * band.escalate();
    let (mut miss, mut clear, mut cross, mut err, mut falser) = (0, 0, 0, 0, 0);
    let t0 = std::time::Instant::now();
    let mut gate = std::time::Duration::ZERO;
    for i in 0..count {
        if a.get(5).is_some_and(|j| i != j.parse::<u64>().unwrap()) {
            continue;
        }
        let mut r = Rng(seed.wrapping_mul(1_000_003).wrapping_add(i));
        let delta = |r: &mut Rng| {
            if r.k(2) == 0 {
                0.0
            } else {
                r.r(-0.98, 0.98) * eps
            }
        };
        let da = delta(&mut r);
        let sp = r.k(5) == 0;
        let shared = r.k(3) == 0;
        let wa = if sp {
            spiric_wall(&mut r, 100, da)
        } else {
            let z = Vec3::new(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)).normalize();
            let x = z.cross(Vec3::new(0.3, 0.2, 0.9)).normalize();
            let pl = Pl {
                o: Point3::new(r.r(-1.0, 1.0), 0.3, 0.2),
                x,
                y: z.cross(x),
            };
            random_wall(&mut r, pl, 100, (1, (0.0, if shared { 0.0 } else { da })))
        };
        let phi = if r.k(3) == 0 {
            std::f64::consts::FRAC_PI_2
        } else {
            r.r(0.2, 2.9)
        };
        let na = wa.pl.x.cross(wa.pl.y);
        let plb = Pl {
            o: wa.pl.o,
            x: wa.pl.x,
            y: wa.pl.y * phi.cos() + na * phi.sin(),
        };
        let sa = wa.set();
        // B: a rectangle over a stretch set beside an end of A's, or a random wall.
        let wb = if r.k(2) == 0 || sa.is_empty() {
            let vb = if shared && !sp {
                (1, (0.0, 0.0))
            } else {
                let near = if sa.is_empty() || r.k(2) == 0 {
                    0.0
                } else {
                    let s = sa[r.k(sa.len() as u64) as usize];
                    if r.k(2) == 0 { s.0 } else { s.1 }
                };
                (299, (near + r.log(1e-9, 1.0) * r.sign(), delta(&mut r)))
            };
            random_wall(&mut r, plb, 200, vb)
        } else {
            let s = sa[r.k(sa.len() as u64) as usize];
            let e = if r.k(2) == 0 { s.0 } else { s.1 };
            let e = if r.k(4) == 0 { 0.0 } else { e };
            let e = e + r.log(eps, 0.3) * r.sign();
            let f = e + r.log(1e-3, 2.0) * r.sign();
            let c = [(e, -0.5), (f, -0.7), (f, 0.6), (e, 0.8)];
            let mut l = "rect".to_string();
            l.push(' ');
            W {
                pl: plb,
                es: (0..4usize)
                    .map(|i| PEdge {
                        edge: 300 + i as u64,
                        start: (300 + i as u64, plb.up(c[i])),
                        end: (300 + (i as u64 + 1) % 4, plb.up(c[(i + 1) % 4])),
                        curve: PCurve::Line,
                    })
                    .collect(),
                label: l,
            }
        };
        let (ga, gb) = (
            wall(wa.pl.o, na, &wa.es),
            wall(wb.pl.o, plb.x.cross(plb.y), &wb.es),
        );
        let t = std::time::Instant::now();
        let got = pair(&ga, &gb, band);
        gate += t.elapsed();
        if let Some(j) = a.get(5) {
            if i != j.parse::<u64>().unwrap() {
                continue;
            }
            let show = |w: &W, g| {
                println!("sets true {:?}", w.set());
                println!(
                    "sets read {:?}",
                    topo::shell::rv::cut(g, w.pl.o, w.pl.x, band)
                );
                for e in &w.es {
                    println!(
                        "  edge {}->{} from {:?} to {:?} mid {:?} {}",
                        e.start.0,
                        e.end.0,
                        w.at(e, 0.0),
                        w.at(e, 1.0),
                        w.at(e, 0.5),
                        matches!(e.curve, PCurve::Line)
                    );
                }
            };
            show(&wa, &ga);
            show(&wb, &gb);
        }
        let sb = wb.set();
        let share: Vec<f64> = wa
            .es
            .iter()
            .filter(|e| wb.es.iter().any(|f| f.start.0 == e.start.0))
            .map(|e| wa.pl.down(e.start.1).0)
            .collect();
        let mut over = Vec::new();
        for &(a0, a1) in &sa {
            for &(b0, b1) in &sb {
                let (lo, hi) = (a0.max(b0), a1.min(b1));
                if hi > lo {
                    over.push((lo, hi));
                }
            }
        }
        // the deepest overlap away from the joints
        let mut deep = 0.0f64;
        let mut at = 0.0;
        let need = matches!(got, Ok(None));
        if need {
            for &(lo, hi) in &over {
                for j in 1..40 {
                    let x = lo + (hi - lo) * f64::from(j) / 40.0;
                    if share.iter().any(|s| (s - x).abs() <= w) {
                        continue;
                    }
                    let d = wa.deep(x).min(wb.deep(x));
                    if d > deep {
                        deep = d;
                        at = x;
                    }
                }
            }
        }
        let verdict = match &got {
            Ok(None) => {
                clear += 1;
                "clear".into()
            }
            Ok(Some(o)) => {
                cross += 1;
                format!("cross {o:.3e}")
            }
            Err(_) => {
                err += 1;
                "band".into()
            }
        };
        // refused, though the two sets stand well apart but for the joints
        let far = sa.iter().all(|a| {
            sb.iter().all(|b| {
                let g = (b.0 - a.1).max(a.0 - b.1);
                g > w
                    || (g > -w
                        && share.iter().any(|s| {
                            (s - a.0.max(b.0)).abs() <= w && (s - a.1.min(b.1)).abs() <= w
                        }))
            })
        });
        let refused_far = far && matches!(got, Ok(Some(_)));
        if refused_far {
            falser += 1;
        }
        let bad = deep > 3.0 * eps;
        if bad {
            miss += 1;
        }
        if !quiet || bad {
            println!(
                "{i} {verdict} | {} | {} | sh {shared} da/eps {:.2} deep/eps {:.2} at {at:.4e} overlap {:.3e}{}{}",
                wa.label,
                wb.label,
                da / eps,
                deep / eps,
                over.iter().map(|o| o.1 - o.0).fold(0.0, f64::max),
                if bad { " MISS" } else { "" },
                if refused_far { " FALSE" } else { "" }
            );
        }
    }
    eprintln!(
        "seed {seed} n {count} eps {eps:e}: clear {clear} cross {cross} band {err} MISS {miss} refused-though-apart {falser}; gate {gate:?} of {:?}",
        t0.elapsed()
    );
}
