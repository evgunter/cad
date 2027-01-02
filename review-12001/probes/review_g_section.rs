//! Reviewer probe: equally wide walls on meeting axes against the two walls alone.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    missing_docs
)]
use geom::Surface;
use geom_brep::*;
use geom_core::{Band, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::panic::{AssertUnwindSafe, catch_unwind};
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.r(-1.0, 1.0), self.r(-1.0, 1.0), self.r(-1.0, 1.0));
            if (0.1..1.0).contains(&v.norm()) {
                return v.normalize();
            }
        }
    }
    fn pick(&mut self, v: &[f64]) -> f64 {
        v[(self.next() * v.len() as f64) as usize]
    }
}
fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k)
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
#[derive(Clone, Copy, Debug)]
struct W {
    o: Point3<f64>,
    a: Vec3<f64>,
    u: Vec3<f64>,
    s: [f64; 2],
    round: bool,
}
impl W {
    fn v(&self) -> Vec3<f64> {
        self.a.cross(self.u)
    }
    fn surf(&self) -> Surface<f64> {
        let frame = geom::Frame::new(self.o, self.a, self.u);
        if self.round {
            Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(self.s[0], Tol::witness()),
            }
        } else {
            Surface::EllipticCylinder {
                frame,
                section: geom::SectionAxes::fixture(self.s[0], self.s[1], Tol::witness()),
            }
        }
    }
    fn half(&self, n: Vec3<f64>) -> f64 {
        (self.s[0] * n.dot(self.u)).hypot(self.s[1] * n.dot(self.v()))
    }
    fn xy(&self, p: Point3<f64>) -> (f64, f64) {
        let d = p - self.o;
        (d.dot(self.u), d.dot(self.v()))
    }
    fn f(&self, p: Point3<f64>) -> f64 {
        let (x, y) = self.xy(p);
        (x / self.s[0]).powi(2) + (y / self.s[1]).powi(2) - 1.0
    }
    fn grad(&self, p: Point3<f64>) -> Vec3<f64> {
        let (x, y) = self.xy(p);
        self.u * (2.0 * x / self.s[0].powi(2)) + self.v() * (2.0 * y / self.s[1].powi(2))
    }
    /// distance to the section, by the nearest point (bisection on the multiplier)
    fn off(&self, p: Point3<f64>) -> f64 {
        let (x, y) = self.xy(p);
        let (x, y) = (x.abs(), y.abs());
        let (a, b) = (self.s[0], self.s[1]);
        if self.round {
            return (x.hypot(y) - a).abs();
        }
        // t in (-min^2, inf): (a x/(t+a^2))^2 + (b y/(t+b^2))^2 = 1; near the wall t is near 0: Newton from first order
        let g = |t: f64| (a * x / (t + a * a)).powi(2) + (b * y / (t + b * b)).powi(2) - 1.0;
        let dg = |t: f64| {
            -2.0 * (a * x).powi(2) / (t + a * a).powi(3)
                - 2.0 * (b * y).powi(2) / (t + b * b).powi(3)
        };
        let mut t = 0.0;
        for _ in 0..20 {
            let s = g(t) / dg(t);
            t -= s;
            if !t.is_finite() {
                return f64::NAN;
            }
            if s.abs() < 1e-18 {
                break;
            }
        }
        let (px, py) = (a * a * x / (t + a * a), b * b * y / (t + b * b));
        (px - x).hypot(py - y)
    }
    /// params t on p + t d
    fn line(&self, p: Point3<f64>, d: Vec3<f64>) -> Option<[f64; 2]> {
        let (x, y) = self.xy(p);
        let (dx, dy) = (d.dot(self.u), d.dot(self.v()));
        let (a, b) = (self.s[0], self.s[1]);
        let (aa, bb, cc) = (
            (dx / a).powi(2) + (dy / b).powi(2),
            x * dx / (a * a) + y * dy / (b * b),
            (x / a).powi(2) + (y / b).powi(2) - 1.0,
        );
        let q = bb * bb - aa * cc;
        if q < 0.0 || aa < 1e-14 {
            return None;
        }
        let s = q.sqrt();
        Some([(-bb - s) / aa, (-bb + s) / aa])
    }
    fn at(&self, t: f64) -> Point3<f64> {
        self.o + self.u * (self.s[0] * t.cos()) + self.v() * (self.s[1] * t.sin())
    }
}
fn read(a: &W, b: &W, region: ExtentBall<f64>) -> Result<PairSection<f64>, SectionError> {
    match pair_section(
        &a.surf(),
        &b.surf(),
        Some(region),
        None::<geom_core::NoLane>,
        band(),
    )? {
        SectionRead::Built(s) => Ok(s),
        SectionRead::Elsewhere(d) => panic!("elsewhere {d:?}"),
    }
}
/// a pair as wide as each other: kind 0 drawn circles of one plane leaned; 1 general
fn pair(g: &mut Rng) -> (W, W, Vec3<f64>, f64, String) {
    let at = Point3::origin() + g.unit() * g.pick(&[0.0, 0.3, 5.0, 40.0]);
    let size = g.pick(&[0.05, 1.0, 1.0, 7.0]);
    if g.next() < 0.5 {
        // one drawn circle of radius size in plane z, extruded along two directions
        let z = g.unit();
        let x = z.cross(g.unit()).normalize();
        let y = z.cross(x);
        let lean = |g: &mut Rng, up: bool| {
            let m = if up {
                0.0
            } else {
                g.pick(&[0.05, 0.3, 1.0, 3.0, 12.0])
            };
            let t = g.r(0.0, TAU);
            (z + (x * t.cos() + y * t.sin()) * m).normalize()
        };
        let up = g.next() < 0.4;
        let (a1, a2) = (lean(g, up), lean(g, false));
        let wall = |a: Vec3<f64>| {
            let c = a.dot(z);
            let flat = z - a * c;
            if flat.norm() < 1e-12 {
                W {
                    o: at,
                    a,
                    u: x,
                    s: [size, size],
                    round: true,
                }
            } else {
                W {
                    o: at,
                    a,
                    u: flat.normalize(),
                    s: [size * c, size],
                    round: false,
                }
            }
        };
        let (mut w1, mut w2) = (wall(a1), wall(a2));
        let n = a1.cross(a2).normalize();
        let h = w1.half(n);
        w1.o = w1.o + w1.a * g.r(-2.0, 2.0) * size;
        w2.o = w2.o + w2.a * g.r(-2.0, 2.0) * size;
        (w1, w2, n, h, "drawn".into())
    } else {
        let a1 = g.unit();
        let n = a1.cross(g.unit()).normalize();
        let ang = g.pick(&[0.03, 0.08, 0.3, 0.9, 1.5, PI / 2.0, 2.6]);
        let a2 = (a1 * ang.cos() + n.cross(a1) * ang.sin()).normalize();
        let wall = |g: &mut Rng, a: Vec3<f64>, round: bool| {
            let u0 = n;
            let v0 = a.cross(u0);
            let t = if g.next() < 0.3 {
                g.pick(&[0.0, PI / 2.0])
            } else {
                g.r(0.0, TAU)
            };
            let u = (u0 * t.cos() + v0 * t.sin()).normalize();
            let q = if round {
                1.0
            } else {
                g.pick(&[1.05, 1.5, 3.0, 8.0, 20.0])
            };
            let mut w = W {
                o: at + a * g.r(-2.0, 2.0) * size,
                a,
                u,
                s: [1.0, 1.0 / q],
                round,
            };
            let k = size / w.half(n);
            w.s = [k, k / q];
            w
        };
        let r1 = g.next() < 0.3;
        let (w1, w2) = (wall(g, a1, r1), wall(g, a2, false));
        (w1, w2, n, size, format!("angle {ang}"))
    }
}
#[test]
fn oracle() {
    let (n, seed): (usize, u64) = (env("RG_N", 2000), env("RG_SEED", 1));
    let only: i64 = env("RG_ONLY", -1);
    let verbose = only >= 0;
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let mut worst: BTreeMap<&str, (f64, usize)> = BTreeMap::new();
    for i in 0..n {
        if only >= 0 && only != i as i64 {
            continue;
        }
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let (w1, w2, nn, h, kind) = pair(&mut g);
        let (a, b) = if g.next() < 0.5 { (w1, w2) } else { (w2, w1) };
        let c = |w: &W| w.o; // meeting point
        let sin = a.a.cross(b.a).norm();
        if sin < 1e-3 {
            continue;
        }
        let meet = {
            let d = c(&b) - c(&a);
            let s = d.cross(b.a).dot(a.a.cross(b.a)) / (sin * sin);
            a.o + a.a * s
        };
        let scale = a.s[0].max(a.s[1]).max(b.s[0]).max(b.s[1]);
        let big = 3.0 * scale / sin + 10.0 * scale;
        let region = ExtentBall::fixture(meet, big);
        let what = format!("{i} {kind} sin {sin:.3} h {h} {a:?} {b:?}");
        let got = match catch_unwind(AssertUnwindSafe(|| read(&a, &b, region))) {
            Err(_) => {
                *tally.entry("PANIC".into()).or_default() += 1;
                println!("PANIC {what}");
                continue;
            }
            Ok(Err(e)) => {
                let e = format!("{e:?}");
                *tally
                    .entry(format!(
                        "refused {}",
                        e.chars().take(110).collect::<String>()
                    ))
                    .or_default() += 1;
                if verbose || env("RG_SAY", 0) == 1 {
                    println!("REFUSED {what} {e}")
                }
                continue;
            }
            Ok(Ok(s)) => s,
        };
        // conditioning: rounding of the pose grows as the arm over the least curvature etc.
        let coord = (meet - Point3::origin()).norm() + big;
        let mut bad: Vec<String> = vec![];
        let mut note = |k: &'static str, v: f64| {
            let e = worst.entry(k).or_insert((0.0, 0));
            if !(v <= e.0) {
                *e = (v, i)
            }
        };
        let Some(list) = got.counted() else {
            println!("UNCOUNTED {what}");
            continue;
        };
        if list.len() != 4 || got.nodes().len() != 2 {
            bad.push(format!("{} arcs {} nodes", list.len(), got.nodes().len()));
        }
        let mut samples: Vec<Vec<Point3<f64>>> = vec![];
        let mut ends = [[0usize; 4]; 2];
        let mut kinds = String::new();
        for c in list {
            let ClassCarrier::Span { curve, span } = &c.carrier else {
                bad.push("no span".into());
                continue;
            };
            kinds.push(match curve {
                geom::Curve3::Circle(_) => 'c',
                geom::Curve3::Ellipse(_) => 'e',
                _ => '?',
            });
            let pts: Vec<_> = (0..=400)
                .map(|k| curve.eval(span.0 + (span.1 - span.0) * k as f64 / 400.0))
                .collect();
            let off = pts
                .iter()
                .map(|&p| a.off(p).max(b.off(p)))
                .fold(
                    0.0,
                    |x: f64, y| if y.is_nan() { f64::INFINITY } else { x.max(y) },
                );
            note("off/coord", off / coord);
            if off > 1e-13 * coord + 1e-14 {
                bad.push(format!("off a wall {off:e}"));
            }
            if (span.1 - span.0 - PI).abs() > 1e-12 {
                bad.push(format!("span {span:?}"))
            }
            samples.push(pts);
            let ComponentShape::Open { ends: at } = c.shape else {
                bad.push("shape".into());
                continue;
            };
            for (end, t, sg) in [(at.nodes.start, span.0, 1.0), (at.nodes.end, span.1, -1.0)] {
                let Some(end) = end else {
                    bad.push("end at no node".into());
                    continue;
                };
                let node = &got.nodes()[end.node];
                let d = (curve.eval(t) - node.point).norm();
                note("end", d / coord);
                if d > 1e-13 * coord {
                    bad.push(format!("end {d:e}"))
                }
                let l = curve.deriv(t).normalize() * sg;
                let e = (node.ray(end.line, end.sense) - l).norm();
                note("leave", e);
                if e > 1e-8 {
                    bad.push(format!("leaves {e:e}"))
                }
                ends[end.node][SectionNode::<f64>::ray_index(end.line, end.sense)] += 1;
            }
        }
        if ends != [[1; 4]; 2] {
            bad.push(format!("ends {ends:?}"))
        }
        // completeness: every root of a's rulings on b is on an arc
        let mut far = 0.0f64;
        for k in 0..64 {
            let p = a.at(TAU * (k as f64 + 0.37) / 64.0);
            if let Some(ts) = b.line(p, a.a) {
                for t in ts {
                    let q = p + a.a * t;
                    // on wall a, so on conic k where it lies in plane k (a plane cuts a wall in one conic)
                    let PairPose::CylinderCylinder(pose) = got.pose() else {
                        panic!()
                    };
                    let d = pose
                        .node_planes()
                        .unwrap()
                        .planes
                        .iter()
                        .map(|pl| (q - pl.origin).dot(pl.normal).abs())
                        .fold(f64::INFINITY, f64::min);
                    far = far.max(d);
                }
            }
        }
        note("root far", far / coord);
        if far > 3e-7 * coord {
            bad.push(format!("a root {far:e} off the arcs"))
        }
        // nodes
        for node in got.nodes() {
            let p = node.point;
            let d = a.off(p).max(b.off(p));
            note("node off", d / coord);
            if d > 1e-13 * coord {
                bad.push(format!("node off {d:e}"))
            }
            let (na, nb) = (a.grad(p).normalize(), b.grad(p).normalize());
            let e = (na - node.normal).norm().max((nb - node.normal).norm());
            note("normal", e);
            if e > 1e-9 {
                bad.push(format!("normal {e:e}"))
            }
            if (((p - meet).dot(nn)).abs() - h).abs() > 1e-13 * coord {
                bad.push("node height".into())
            }
            let ii = |w: &W, v: Vec3<f64>| {
                ((v.dot(w.u) / w.s[0]).powi(2) + (v.dot(w.v()) / w.s[1]).powi(2)) * 2.0
                    / w.grad(p).norm()
            };
            let form = |v: Vec3<f64>| ii(&a, v) - ii(&b, v);
            let top = {
                let t = (node.normal.cross(a.a)).normalize();
                ii(&a, t).max(ii(&b, node.normal.cross(b.a).normalize()))
            };
            for l in node.lines {
                let e = form(l).abs() / top;
                note("null", e);
                if e > 1e-9 {
                    bad.push(format!("null {e:e}"))
                }
                if l.dot(node.normal).abs() > 1e-12 || (l.norm() - 1.0).abs() > 1e-12 {
                    bad.push("line not unit tangent".into())
                }
            }
            if node.lines[0].cross(node.lines[1]).dot(node.normal) <= 0.0 {
                bad.push("turn".into())
            }
            let rays = node.rays();
            for s in 0..4 {
                let m = (rays[s] + rays[(s + 1) % 4]).normalize();
                // the walls themselves: drop from node + step along the normal
                let step = 1e-3 * a.s[0].min(a.s[1]).min(b.s[0]).min(b.s[1]);
                let q = p + m * step;
                let fall = |w: &W| {
                    let r = w.line(q, node.normal).unwrap_or([f64::NAN; 2]);
                    r[1]
                };
                let (fa, fb) = (fall(&a), fall(&b));
                let side = if fa > fb {
                    PairSide::First
                } else {
                    PairSide::Second
                };
                if (fa - fb).abs() > 1e-14 * coord {
                    if node.above_in(s) != Some(side) {
                        bad.push(format!(
                            "sector {s} says {:?} walls {fa:e} {fb:e}",
                            node.above_in(s)
                        ))
                    }
                } else {
                    *tally.entry("sector too thin to tell".into()).or_default() += 1;
                    if (form(m) < 0.0) != (node.above_in(s) == Some(PairSide::First)) {
                        bad.push(format!("sector {s} by form"))
                    }
                }
            }
        }
        // planes and levers
        if let PairPose::CylinderCylinder(pose) = got.pose() {
            let np = pose.node_planes().unwrap();
            if (np.up - (got.nodes()[1].point - meet).normalize()).norm() > 1e-9 {
                bad.push("up".into())
            }
            for k in 0..4 {
                let pl = np.planes[k / 2];
                let e = samples[k]
                    .iter()
                    .map(|&p| (p - pl.origin).dot(pl.normal).abs())
                    .fold(0.0, f64::max);
                note("plane", e / coord);
                if e > 1e-13 * coord {
                    bad.push(format!("plane {e:e}"))
                }
                for (on, (w, o)) in [(&a, &b), (&b, &a)].into_iter().enumerate() {
                    let most = samples[k]
                        .iter()
                        .map(|&p| {
                            let out = w.grad(p).normalize();
                            let way = pl.normal - out * pl.normal.dot(out);
                            let way = way / way.dot(pl.normal);
                            way.dot(o.grad(p).normalize()).abs()
                        })
                        .filter(|x| x.is_finite())
                        .fold(0.0, f64::max);
                    if most > pl.lever[on] * (1.0 + 1e-6) {
                        bad.push(format!("lever {} under {most}", pl.lever[on]))
                    }
                    note("lever slack", pl.lever[on] / most);
                    let al = pl.along[on].normalize().cross(pl.normal).norm();
                    note("along 1/sine", 1.0 / al);
                }
            }
            // finite steps from each plane, on wall, up to the scale: the distance times lever bounds the distance off the partner?
        }
        if verbose || env("RG_CARRY", 1) == 1 {
            if let Err(e) = got.carry(None::<geom_core::NoLane>, band()) {
                bad.push(format!("carry {e:?}"))
            }
        }
        if bad.is_empty() {
            *tally
                .entry(format!(
                    "ok {} {}",
                    if kind == "drawn" { "drawn" } else { "general" },
                    kinds
                ))
                .or_default() += 1
        } else {
            *tally.entry("BAD".into()).or_default() += 1;
            println!("BAD {what}\n   {bad:?}");
        }
    }
    for (k, v) in &tally {
        println!("  {v:6} {k}")
    }
    for (k, v) in &worst {
        println!("  worst {k}: {:e} at {}", v.0, v.1)
    }
}
/// widths d apart, axes e apart: what is said, and how far the conics stand from the walls
#[test]
fn widths() {
    let eps = Tol::witness().eps();
    let (n, seed): (usize, u64) = (env("RG_N", 40), env("RG_SEED", 1));
    let (dm, em): (Vec<f64>, Vec<f64>) = (
        vec![
            0.0, 0.01, 0.03, 0.05, 0.1, 0.3, 0.6, 0.95, 1.05, 2.0, 5.0, 9.5, 10.5, 30.0, 300.0,
        ],
        vec![0.0, 0.5, 0.95, 1.05, 5.0, 9.5, 10.5, 30.0],
    );
    let mut t: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let mut stand = 0.0f64;
    let mut standk = 0.0f64;
    let mut badrule = 0;
    let mut cut = (0.0f64, 0.0, 0.0f64);
    let mut rel = 0.0f64;
    let mut mism = 0;
    for i in 0..n {
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let (w1, w2, nn, h, _) = pair(&mut g);
        let sin = w1.a.cross(w2.a).norm();
        if sin < 1e-3 || (w1.o - Point3::origin()).norm() > 10.0 {
            continue;
        }
        let k = (w1.s[0].max(w1.s[1]) / h).max(w2.s[0].max(w2.s[1]) / h);
        let scale = k * h;
        let region = ExtentBall::fixture(w1.o, 3.0 * scale / sin + 20.0 * scale);
        for &d in &dm {
            for &e in &em {
                for sg in [1.0, -1.0] {
                    let mut b = w2;
                    let f = 1.0 + sg * d * eps / h;
                    b.s = [b.s[0] * f, b.s[1] * f];
                    b.o = b.o + nn * (e * eps);
                    let mut out = vec![];
                    for (x, y) in [(&w1, &b), (&b, &w1)] {
                        let r = catch_unwind(AssertUnwindSafe(|| read(x, y, region)));
                        let s = match r {
                            Err(_) => "PANIC".into(),
                            Ok(Err(SectionError::Escalated(m))) => {
                                format!("esc {}", format!("{:?}", m.predicate))
                            }
                            Ok(Err(SectionError::Pinched { .. })) => "pinched-refusal".into(),
                            Ok(Err(e)) => format!("{e:?}").chars().take(60).collect(),
                            Ok(Ok(s)) => {
                                let c = s.counted().map(|l| l.len()).unwrap_or(99);
                                if s.nodes().len() == 2 && e == 0.0 && d >= 0.03 && eps > 1e-8 {
                                    if let PairPose::CylinderCylinder(pose) = s.pose() {
                                        for pl in pose.node_planes().unwrap().planes {
                                            for j in 0..200 {
                                                let p = x.at(TAU * j as f64 / 200.0);
                                                let al = x.a.dot(pl.normal);
                                                if al.abs() < 1e-3 {
                                                    continue;
                                                }
                                                let q =
                                                    p + x.a * ((pl.origin - p).dot(pl.normal) / al);
                                                let o = y.off(q) / (d * eps);
                                                if o > cut.0 {
                                                    cut = (o, k, d)
                                                }
                                                rel = rel.max(o / k);
                                            }
                                        }
                                    }
                                }
                                if s.nodes().len() == 2 {
                                    for l in s.counted().unwrap() {
                                        if let ClassCarrier::Span { curve, span } = &l.carrier {
                                            for j in 0..=100 {
                                                let p = curve.eval(
                                                    span.0 + (span.1 - span.0) * j as f64 / 100.0,
                                                );
                                                let o = x.off(p).max(y.off(p));
                                                stand = stand.max(o / eps);
                                                if e == 0.0
                                                    && d >= 0.03
                                                    && eps > 1e-8
                                                    && s.counted().unwrap().iter().all(|l| {
                                                        matches!(
                                                            &l.carrier,
                                                            ClassCarrier::Span {
                                                                curve: geom::Curve3::Ellipse(_),
                                                                ..
                                                            }
                                                        )
                                                    })
                                                {
                                                    standk = standk.max(o / (d * eps))
                                                }
                                            }
                                        }
                                    }
                                }
                                format!("{c} comps {} nodes", s.nodes().len())
                            }
                        };
                        out.push(s);
                    }
                    if out[0] != out[1] {
                        mism += 1;
                        if mism < 10 {
                            println!("ORDER {i} d {d} e {e} k {k:.2} {out:?}")
                        }
                    }
                    // the PR's rule, on meeting axes
                    if e == 0.0 {
                        let want = if k * d < 0.999 {
                            "4 comps 2 nodes"
                        } else if d > 10.001 {
                            "2 comps 0 nodes"
                        } else {
                            "refusal"
                        };
                        let ok = if want == "refusal" {
                            !out[0].contains("comps")
                        } else {
                            out[0] == want
                        };
                        if !ok {
                            badrule += 1;
                            println!("RULE {i} k {k:.2} d {d} want {want} got {}", out[0])
                        }
                    }
                    *t.entry(format!("d {d:>5} e {e:>4}"))
                        .or_default()
                        .entry(if k * d > 1.0 && d < 1.0 {
                            format!("[kd>1] {}", out[0])
                        } else {
                            out[0].clone()
                        })
                        .or_default() += 1;
                }
            }
        }
    }
    if env("RG_SAY", 1) == 1 {
        for (k, v) in &t {
            println!("{k}: {v:?}")
        }
    }
    println!(
        "bad rule {badrule}, order mismatches {mism}, conics stand at most {stand} eps off; over d alone (e = 0) {standk}; a point of one wall in a plane stands off the other at most {} d, at k {} d {}, over k d at most {rel}",
        cut.0, cut.1, cut.2
    );
}
