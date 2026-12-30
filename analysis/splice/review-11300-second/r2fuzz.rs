// Review probe: chained operations beside curved walls, held to chords and to V(A)+V(B).
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use geom_core::{Affine3, Band, Mat3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, prism_at, revolved_about_y};
use topo::{AtRestBody, BooleanResult};
type Solid = AtRestBody<f64>;
type V = Vec3<f64>;
type P = Point3<f64>;
struct Lcg(u64);
impl Lcg {
    fn f(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / (1u64 << 53) as f64
    }
    fn on(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        self.on(a.ln(), b.ln()).exp()
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.f() * n as f64) as usize % n
    }
    fn sign(&mut self) -> f64 {
        if self.f() < 0.5 { 1.0 } else { -1.0 }
    }
}
#[derive(Clone)]
enum Prim {
    Poly(Vec<(V, f64)>),
    Cone { o: P, a: V, r: f64, k: f64, h: f64 },
    Ball(P, f64),
    Torus { r: f64, t: f64 },
    Both(Vec<Prim>),
}
impl Prim {
    fn holds(&self, p: P) -> bool {
        match self {
            Prim::Poly(hs) => hs.iter().all(|(n, c)| n.dot(p - Point3::origin()) <= *c),
            Prim::Cone { o, a, r, k, h } => {
                let q = p - *o;
                let s = q.dot(*a);
                s >= 0.0 && s <= *h && (q - *a * s).norm() <= r - k * s
            }
            Prim::Both(ps) => ps.iter().all(|q| q.holds(p)),
            Prim::Ball(c, r) => (p - *c).norm() <= *r,
            Prim::Torus { r, t } => {
                let q = p - Point3::origin();
                let w = q.x.hypot(q.z) - r;
                w.hypot(q.y) <= *t
            }
        }
    }
    fn cuts(&self, p: P, d: V, out: &mut Vec<f64>) {
        match self {
            Prim::Poly(hs) => {
                for (n, c) in hs {
                    let r = n.dot(d);
                    if r.abs() > 1e-12 {
                        out.push((c - n.dot(p - Point3::origin())) / r);
                    }
                }
            }
            Prim::Cone { o, a, r, k, h } => {
                let q = p - *o;
                let (s, ds) = (q.dot(*a), d.dot(*a));
                if ds.abs() > 1e-12 {
                    out.push(-s / ds);
                    out.push((h - s) / ds);
                }
                let (w, dw) = (q - *a * s, d - *a * ds);
                let (m, dm) = (r - k * s, -k * ds);
                quad(
                    dw.dot(dw) - dm * dm,
                    w.dot(dw) - m * dm,
                    w.dot(w) - m * m,
                    out,
                );
            }
            Prim::Both(ps) => {
                for q in ps {
                    q.cuts(p, d, out);
                }
            }
            Prim::Ball(c, r) => {
                let q = p - *c;
                quad(d.dot(d), q.dot(d), q.dot(q) - r * r, out);
            }
            Prim::Torus { r, t } => {
                // along z: x, y fixed
                let q = p - Point3::origin();
                let m = t * t - q.y * q.y;
                if m > 0.0 {
                    for w in [r + m.sqrt(), r - m.sqrt()] {
                        let z = w * w - q.x * q.x;
                        if z > 0.0 {
                            out.push(z.sqrt() - q.z);
                            out.push(-z.sqrt() - q.z);
                        }
                    }
                }
            }
        }
    }
}
fn quad(a: f64, b: f64, c: f64, out: &mut Vec<f64>) {
    if a.abs() < 1e-14 {
        if b.abs() > 1e-14 {
            out.push(-c / (2.0 * b));
        }
        return;
    }
    let d = b * b - a * c;
    if d > 0.0 {
        let s = d.sqrt();
        out.push((-b - s) / a);
        out.push((-b + s) / a);
    }
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Op {
    Or,
    Not,
    And,
}
/// A CSG: a member, or a pair.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Csg {
    M(usize),
    N(Box<Csg>, Op, Box<Csg>),
}
impl Csg {
    fn name(&self) -> String {
        match self {
            Csg::M(i) => ["W", "B", "C"][*i].into(),
            Csg::N(a, o, b) => format!(
                "({}{}{})",
                a.name(),
                match o {
                    Op::Or => '+',
                    Op::Not => '-',
                    Op::And => '.',
                },
                b.name()
            ),
        }
    }
    fn holds(&self, h: &[bool]) -> bool {
        match self {
            Csg::M(i) => h[*i],
            Csg::N(a, o, b) => {
                let (a, b) = (a.holds(h), b.holds(h));
                match o {
                    Op::Or => a || b,
                    Op::Not => a && !b,
                    Op::And => a && b,
                }
            }
        }
    }
}
/// A solid is prims folded: true adds.
type Shape = Vec<(Prim, bool)>;
/// Volumes of every program at once, by chords along z.
fn volumes(shapes: &[Shape; 3], progs: &[Csg], (lo, hi): ((f64, f64), (f64, f64))) -> Vec<f64> {
    let (hx, hy) = ((hi.0 - lo.0) / 340.0, (hi.1 - lo.1) / 300.0);
    let mut sum = vec![0.0; progs.len()];
    let mut cuts = Vec::new();
    for i in 0..340 {
        for j in 0..300 {
            let p = Point3::new(
                lo.0 + hx * (i as f64 + 0.5),
                lo.1 + hy * (j as f64 + 0.5),
                0.0,
            );
            cuts.clear();
            for s in shapes {
                for (q, _) in s {
                    q.cuts(p, Vec3::unit_z(), &mut cuts);
                }
            }
            cuts.sort_by(f64::total_cmp);
            for w in cuts.windows(2) {
                if w[1] - w[0] < 1e-13 {
                    continue;
                }
                let m = Point3::new(p.x, p.y, 0.5 * (w[0] + w[1]));
                let h: Vec<bool> = shapes
                    .iter()
                    .map(|s| {
                        let mut inside = false;
                        for (q, add) in s {
                            if q.holds(m) {
                                inside = *add;
                            }
                        }
                        inside
                    })
                    .collect();
                if !h.iter().any(|x| *x) {
                    continue;
                }
                for (s, g) in sum.iter_mut().zip(progs) {
                    if g.holds(&h) {
                        *s += w[1] - w[0];
                    }
                }
            }
        }
    }
    sum.into_iter().map(|s| s * hx * hy).collect()
}
fn moved(b: topo::Body<f64>, m: Mat3<f64>, t: V, tol: Tol) -> topo::Body<f64> {
    topo::transform_rigid(
        &b,
        &geom_core::test_support::rigid(
            &Affine3 {
                linear: m,
                translation: t,
            },
            tol,
        ),
    )
    .unwrap()
}
fn v0(p: P) -> V {
    p - Point3::origin()
}
/// A prism over a convex ccw section in (u, v), from `end` along `d` for `len`.
fn prism(sec: &[(f64, f64)], u: V, d: V, end: P, len: f64, tol: Tol) -> (Solid, Shape) {
    let v = d.cross(u);
    let b = moved(
        prism_at(
            sec.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(),
            0.0,
            len,
            tol,
        ),
        Mat3::from_cols(u, v, d),
        v0(end),
        tol,
    );
    let mut hs = vec![(d, d.dot(v0(end)) + len), (-d, -d.dot(v0(end)))];
    for i in 0..sec.len() {
        let (a, b) = (sec[i], sec[(i + 1) % sec.len()]);
        let l = (b.0 - a.0).hypot(b.1 - a.1);
        let n = (u * (b.1 - a.1) - v * (b.0 - a.0)) / l;
        let q = end + u * a.0 + v * a.1;
        hs.push((n, n.dot(v0(q))));
    }
    (finished("prism", b, tol), vec![(Prim::Poly(hs), true)])
}
/// A frustum along `a` from `o`, its seam towards `u`.
fn frustum(o: P, a: V, u: V, r: f64, k: f64, h: f64, tol: Tol) -> (Solid, Shape) {
    let c = [(0.0, 0.0), (r, 0.0), (r - k * h, h), (0.0, h)]
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    let b = moved(
        revolved_about_y(c, Revolution::Full, tol),
        Mat3::from_cols(u, a, u.cross(a)),
        v0(o),
        tol,
    );
    (
        finished("frustum", b, tol),
        vec![(Prim::Cone { o, a, r, k, h }, true)],
    )
}
fn perp(d: V) -> V {
    let t = if d.x.abs() < 0.8 {
        Vec3::unit_x()
    } else {
        Vec3::unit_z()
    };
    (t - d * t.dot(d)).normalize()
}
fn wedge(g: &mut Lcg) -> Vec<(f64, f64)> {
    // The section's first corner is the edge at the origin; its first side lies along +u.
    match g.pick(5) {
        0 => vec![(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.2)],
        1 => vec![(0.0, 0.0), (0.3, 0.0), (0.25, 0.1)],
        2 => {
            let a = g.on(0.4, 2.6);
            vec![(0.0, 0.0), (0.25, 0.0), (0.22 * a.cos(), 0.22 * a.sin())]
        }
        3 => vec![(0.0, 0.0), (0.2, 0.0), (0.1, 0.25), (-0.2, 0.2)],
        _ => vec![(0.0, 0.0), (0.3, 0.0), (0.3, 0.12), (0.0, 0.12)],
    }
}
struct Wall {
    kind: usize,
    lean: f64,
}
impl Wall {
    /// The wall's point at azimuth `a` and height `h`, `over` off it, and its outward normal.
    fn at(&self, a: f64, h: f64, over: f64) -> (P, V) {
        let e = Vec3::new(a.cos(), 0.0, a.sin());
        let y = Vec3::unit_y();
        match self.kind {
            5 => (Point3::new(1.0 + over, h, a), Vec3::unit_x()),
            3 => {
                let t = (h - 0.5) * 1.6;
                let n = e * t.cos() + y * t.sin();
                (Point3::origin() + n * (1.0 + over), n)
            }
            4 => {
                let t = (h - 0.5) * 2.4;
                let n = e * t.cos() + y * t.sin();
                (Point3::origin() + e * 0.7 + n * (0.3 + over), n)
            }
            _ => {
                let (s, c) = self.lean.sin_cos();
                let n = e * c + y * s;
                (
                    Point3::new(0.0, h, 0.0) + e * (1.0 - h * self.lean.tan()) + n * over,
                    n,
                )
            }
        }
    }
}
/// A tool with an edge about the wall.
fn tool(
    g: &mut Lcg,
    w: &Wall,
    (a, h): (f64, f64),
    zero: f64,
    fam: usize,
    arcs: bool,
    tol: Tol,
) -> (Solid, Shape, String) {
    let ruled = w.kind < 3 || w.kind >= 5;
    let (p, n) = w.at(a, h, g.on(-0.95, 0.95) * zero);
    let short = (8.0 * zero * g.on(0.1, 1.5)).sqrt();
    let (q, what) = match fam {
        // A short chord any way, or a ruling's stretch.
        0 => {
            let t = g.on(0.0, core::f64::consts::TAU);
            let l = short * if w.kind == 4 { 0.5 } else { 1.0 };
            (
                w.at(a + l * t.sin(), h + l * t.cos(), g.on(-0.95, 0.95) * zero)
                    .0,
                "short",
            )
        }
        1 if ruled => {
            let l = g.log(30.0 * zero, 0.5) * g.sign();
            (w.at(a, h + l, g.on(-0.95, 0.95) * zero).0, "ruling")
        }
        // From the wall away from it at a shallow angle.
        2 => {
            let t = g.on(0.0, core::f64::consts::TAU);
            let l = g.log(short, 0.3);
            (
                w.at(
                    a + l * t.sin(),
                    if ruled {
                        (h + l * t.cos()).clamp(-0.3, 1.3)
                    } else {
                        h + 0.5 * l * t.cos()
                    },
                    g.log(0.3 * zero, 30.0 * zero) * g.sign(),
                )
                .0,
                "leaves",
            )
        }
        _ => {
            let t = g.on(0.0, core::f64::consts::TAU);
            let l = g.log(short, 0.4);
            (
                w.at(
                    a + l * t.sin(),
                    h + l * t.cos() * 0.5,
                    g.on(-0.95, 0.95) * zero,
                )
                .0,
                "chord",
            )
        }
    };
    let d = (q - p).normalize();
    let len = (q - p).norm();
    let (e0, e1) = if g.pick(2) == 0 {
        (0.0, 0.0)
    } else {
        (
            if g.pick(2) == 0 { 0.0 } else { g.on(0.0, 0.2) },
            g.on(0.02, 0.2),
        )
    };
    let end = p - d * e0;
    let x = (n - d * n.dot(d)).normalize();
    let y = d.cross(x);
    if arcs && g.pick(2) == 0 {
        // A rod's segment, its round face leaving the edge near the tangent plane.
        let (c, bulge) = (g.on(0.1, 0.35), g.on(0.05, 1.0));
        let off = if g.pick(4) == 0 {
            0.0
        } else {
            g.log(zero, 0.1) * g.sign()
        };
        let half = 2.0 * bulge.atan();
        let turn = core::f64::consts::FRAC_PI_2 * g.sign() + off + half;
        let u = x * turn.cos() + y * turn.sin();
        let v = d.cross(u);
        let long = len + e0 + e1;
        let b = moved(
            prism_at(
                vec![(Point2::new(0.0, 0.0), bulge), (Point2::new(c, 0.0), 0.0)],
                0.0,
                long,
                tol,
            ),
            Mat3::from_cols(u, v, d),
            v0(end),
            tol,
        );
        let r = c * (1.0 + bulge * bulge) / (4.0 * bulge);
        let o = end + u * (c / 2.0) + v * (r - bulge * c / 2.0);
        let s = vec![(
            Prim::Both(vec![
                Prim::Cone {
                    o,
                    a: d,
                    r,
                    k: 0.0,
                    h: long,
                },
                Prim::Poly(vec![(v, v.dot(v0(end)))]),
            ]),
            true,
        )];
        return (
            finished("segment", b, tol),
            s,
            format!("SEG {what} len {len:.2e} e {e0:.2} {e1:.2} off {off:.2e} r{r:.2}"),
        );
    }
    // Quarter of the time a side of the section hugs the tangent plane.
    let off = if g.pick(2) == 0 {
        g.log(zero, 0.3) * g.sign()
    } else {
        g.on(-3.1, 3.1)
    };
    let sec = wedge(g);
    let turn = core::f64::consts::FRAC_PI_2 * if g.pick(2) == 0 { 1.0 } else { -1.0 } + off;
    let u = x * turn.cos() + y * turn.sin();
    let (b, s) = prism(&sec, u, d, end, len + e0 + e1, tol);
    (
        b,
        s,
        format!(
            "{what} len {len:.2e} e {e0:.2} {e1:.2} off {off:.2e} n{}",
            sec.len()
        ),
    )
}
fn main() {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    let env = |k: &str, d: usize| {
        std::env::var(k)
            .ok()
            .and_then(|n| n.parse().ok())
            .unwrap_or(d)
    };
    let (count, seed, only, threads) = (
        env("N", 100),
        env("SEED", 1),
        env("ONLY", usize::MAX),
        env("THREADS", 3),
    );
    let (kinds, third, fams, arcs) = (
        env("KIND", 99),
        env("THIRD", 99),
        env("FAM", 99),
        env("ARCS", 0) == 1,
    );
    let split = env("SPLIT", 0) == 1;
    std::panic::set_hook(Box::new(|_| {}));
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(scope, || {
                    loop {
                        let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                        if i >= count {
                            break;
                        }
                        if only != usize::MAX && only != i {
                            continue;
                        }
                        let mut g = Lcg((seed as u64)
                            .wrapping_mul(1_000_003)
                            .wrapping_add(i as u64 * 7919 + 11));
                        for _ in 0..4 {
                            g.f();
                        }
                        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                            // 0 cylinder, 1 cone, 2 bore, 3 ball, 4 torus.
                            let kind = if kinds < 99 {
                                kinds
                            } else {
                                [0, 0, 1, 2, 2, 3, 4][g.pick(7)]
                            };
                            let lean = if kind == 6 {
                                core::f64::consts::FRAC_PI_4
                            } else if kind == 1 {
                                [0.2, 0.6, -0.3][g.pick(3)]
                            } else if kind == 2 && g.pick(3) == 0 {
                                0.2
                            } else {
                                0.0
                            };
                            let w = Wall { kind, lean };
                            let (a, h) = (
                                g.on(-0.3, 0.3),
                                match g.pick(4) {
                                    _ if kind == 6 => {
                                        1.0 - g.log(zero, 0.3)
                                            * if g.pick(4) == 0 { 0.0 } else { 1.0 }
                                    }
                                    0 if kind < 3 || kind == 5 => 0.0,
                                    1 if kind < 3 || kind == 5 => 1.0,
                                    _ => g.on(0.15, 0.85),
                                },
                            );
                            let seam = match g.pick(4) {
                                0 => a,
                                1 => a + g.on(-1.0, 1.0) * zero.sqrt(),
                                _ => g.on(-3.0, 3.0),
                            };
                            let su = Vec3::new(seam.cos(), 0.0, seam.sin());
                            let ow = Point3::origin();
                            let wall: (Solid, Shape) = match kind {
                                3 => (
                                    finished(
                                        "ball",
                                        sweep::test_support::ball_poled_y(1.0, Vec3::zero(), tol),
                                        tol,
                                    ),
                                    vec![(Prim::Ball(ow, 1.0), true)],
                                ),
                                4 => {
                                    let t = moved(
                                        revolved_about_y(
                                            vec![
                                                (Point2::new(0.7, -0.3), 1.0),
                                                (Point2::new(0.7, 0.3), 1.0),
                                            ],
                                            Revolution::Full,
                                            tol,
                                        ),
                                        Mat3::from_cols(
                                            su,
                                            Vec3::unit_y(),
                                            su.cross(Vec3::unit_y()),
                                        ),
                                        Vec3::zero(),
                                        tol,
                                    );
                                    (
                                        finished("torus", t, tol),
                                        vec![(Prim::Torus { r: 0.7, t: 0.3 }, true)],
                                    )
                                }
                                5 => prism(
                                    &[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)],
                                    Vec3::unit_x(),
                                    Vec3::unit_y(),
                                    ow,
                                    1.0,
                                    tol,
                                ),
                                6 => {
                                    let b = moved(
                                        revolved_about_y(
                                            [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]
                                                .iter()
                                                .map(|&(x, y)| (Point2::new(x, y), 0.0))
                                                .collect(),
                                            Revolution::Full,
                                            tol,
                                        ),
                                        Mat3::from_cols(
                                            su,
                                            Vec3::unit_y(),
                                            su.cross(Vec3::unit_y()),
                                        ),
                                        Vec3::zero(),
                                        tol,
                                    );
                                    (
                                        finished("cone", b, tol),
                                        vec![(
                                            Prim::Cone {
                                                o: ow,
                                                a: Vec3::unit_y(),
                                                r: 1.0,
                                                k: 1.0,
                                                h: 1.0,
                                            },
                                            true,
                                        )],
                                    )
                                }
                                _ => {
                                    let f =
                                        frustum(ow, Vec3::unit_y(), su, 1.0, lean.tan(), 1.0, tol);
                                    if kind == 2 {
                                        let (s, mut sh) = prism(
                                            &[(-1.3, -1.3), (1.3, -1.3), (1.3, 1.3), (-1.3, 1.3)],
                                            Vec3::unit_x(),
                                            Vec3::unit_y(),
                                            ow,
                                            1.0,
                                            tol,
                                        );
                                        let Ok(BooleanResult::Body(b)) =
                                            topo::subtract(&s, &f.0, tol)
                                        else {
                                            panic!("bore")
                                        };
                                        sh.push((f.1[0].0.clone(), false));
                                        (b.body, sh)
                                    } else {
                                        f
                                    }
                                }
                            };
                            let fam = if fams < 99 { fams } else { g.pick(4) };
                            let b = tool(&mut g, &w, (a, h), zero, fam, arcs, tol);
                            let third = if third < 99 { third } else { g.pick(6) };
                            let c: (Solid, Shape, String) = match third {
                                // Another tool at the same place, its edge from the same point nearly, or elsewhere near.
                                0 => {
                                    let f = g.pick(4);
                                    let mut t = tool(&mut g, &w, (a, h), zero, f, arcs, tol);
                                    t.2 = format!("same {}", t.2);
                                    t
                                }
                                1 => {
                                    let f = g.pick(4);
                                    let (da, dh) = (g.on(-0.2, 0.2), g.on(-0.1, 0.1));
                                    let mut t =
                                        tool(&mut g, &w, (a + da, h + dh), zero, f, arcs, tol);
                                    t.2 = format!("near {}", t.2);
                                    t
                                }
                                // A block across the wall at the same place.
                                2 => {
                                    let (p, _) = w.at(a, h, 0.0);
                                    let u = perp(
                                        Vec3::new(
                                            g.on(-1.0, 1.0),
                                            g.on(-1.0, 1.0),
                                            g.on(-1.0, 1.0),
                                        )
                                        .normalize(),
                                    );
                                    let d = perp(u);
                                    let (s, sh) = prism(
                                        &[(0.0, 0.0), (0.3, 0.0), (0.3, 0.3), (0.0, 0.3)],
                                        u,
                                        d,
                                        p - u * 0.12 - d.cross(u) * 0.17 - d * 0.2,
                                        0.33,
                                        tol,
                                    );
                                    (s, sh, "across".into())
                                }
                                // A block standing on the wall's end plane, or flush under it.
                                3 => {
                                    let y = if g.pick(2) == 0 { 1.0 } else { 0.0 };
                                    let s = if y == 1.0 { (1.0, 0.25) } else { (-0.25, 0.25) };
                                    let (c, sn) = (a.cos(), a.sin());
                                    let ux = Vec3::new(c, 0.0, sn);
                                    let (b, sh) = prism(
                                        &[(0.0, 0.0), (0.4, 0.0), (0.4, 0.3), (0.0, 0.3)],
                                        ux,
                                        Vec3::unit_y(),
                                        Point3::new(0.75 * c, s.0, 0.75 * sn)
                                            + Vec3::unit_y().cross(ux) * -0.13,
                                        s.1,
                                        tol,
                                    );
                                    (b, sh, "flush".into())
                                }
                                // A rod, its ruling on the wall from outside or in, or across.
                                4 => {
                                    let r = g.on(0.08, 0.2);
                                    let (p, n) = w.at(a, 0.5, 0.0);
                                    let (e, _) = w.at(a, 0.6, 0.0);
                                    let ax = (e - p).normalize();
                                    let side = match g.pick(4) {
                                        0 => r,
                                        1 => -r,
                                        2 => 0.0,
                                        _ => r * 0.6,
                                    };
                                    let (s, sh) = frustum(
                                        p + n * side - ax * 0.35,
                                        ax,
                                        perp(ax),
                                        r,
                                        0.0,
                                        0.7,
                                        tol,
                                    );
                                    (s, sh, format!("rod {side:.2}"))
                                }
                                _ => {
                                    let (p, n) = w.at(a, h, 0.0);
                                    let ax = (n + Vec3::unit_y() * g.on(-0.4, 0.4)).normalize();
                                    let r = g.on(0.05, 0.15);
                                    let (s, sh) = frustum(
                                        p - ax * 0.25 + perp(ax) * g.on(-0.1, 0.1),
                                        ax,
                                        perp(ax),
                                        r,
                                        0.0,
                                        0.5,
                                        tol,
                                    );
                                    (s, sh, "drill".into())
                                }
                            };
                            let what = format!(
                                "k{kind} lean{lean} h{h:.2} seam{:.1e} B[{}] C[{}]",
                                seam - a,
                                b.2,
                                c.2
                            );
                            let (pp, pn) = w.at(a, h, 0.0);
                            let mut planes = Vec::new();
                            if split {
                                let t = perp(pn);
                                for k in 0..4 {
                                    let lean = g.log(zero, 0.3);
                                    let m = (pn
                                        + (t * g.on(-1.0, 1.0) + pn.cross(t) * g.on(-1.0, 1.0))
                                            * lean)
                                        .normalize();
                                    let r = Vec3::new(
                                        g.on(-1.0, 1.0),
                                        g.on(-1.0, 1.0),
                                        g.on(-1.0, 1.0),
                                    )
                                    .normalize();
                                    planes.push(match k {
                                        0 => (pp, r),
                                        1 => (pp, m),
                                        2 => (pp - pn * g.log(zero, 1e-2), pn),
                                        _ => (pp - pn * g.log(zero, 1e-2), m),
                                    });
                                }
                            }
                            ([wall.0, b.0, c.0], [wall.1, b.1, c.1], what, planes)
                        }));
                        let Ok((bodies, shapes, what, planes)) = made else {
                            println!("SKIP {i}");
                            continue;
                        };
                        println!("POSE {i} {what}");
                        let clock = std::time::Instant::now();
                        let ops = [Op::Or, Op::Not, Op::And];
                        let m = |i: usize| Box::new(Csg::M(i));
                        let mut pairs = Vec::new();
                        for (x, y) in [(0, 1), (1, 0), (0, 2), (2, 0), (1, 2), (2, 1)] {
                            for o in ops {
                                pairs.push(Csg::N(m(x), o, m(y)));
                            }
                        }
                        let mut progs = pairs.clone();
                        for p in &pairs {
                            let Csg::N(a, _, b) = p else { continue };
                            let (Csg::M(x), Csg::M(y)) = (&**a, &**b) else {
                                continue;
                            };
                            let z = 3 - x - y;
                            for o in ops {
                                progs.push(Csg::N(Box::new(p.clone()), o, m(z)));
                                if o == Op::Not && x < y {
                                    progs.push(Csg::N(m(z), o, Box::new(p.clone())));
                                }
                            }
                        }
                        // Chained orders alone where the box is asked to be quick.
                        let wants = volumes(&shapes, &progs, ((-1.7, -1.0), (1.7, 2.0)));
                        let mut seen: std::collections::BTreeMap<Csg, Result<Solid, String>> =
                            Default::default();
                        for k in 0..3 {
                            seen.insert(Csg::M(k), Ok(bodies[k].clone()));
                        }
                        for (key, want) in progs.iter().zip(&wants) {
                            let Csg::N(a, o, b) = key else { continue };
                            let (Ok(x), Ok(y)) = (&seen[&**a], &seen[&**b]) else {
                                println!("R {i} {}: before", key.name());
                                seen.insert(key.clone(), Err("before".into()));
                                continue;
                            };
                            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                || match o {
                                    Op::Or => topo::union(x, y, tol),
                                    Op::Not => topo::subtract(x, y, tol),
                                    Op::And => topo::intersect(x, y, tol),
                                },
                            ));
                            let (got, said) = match r {
                                Err(_) => (Err("PANIC".to_owned()), "refused PANIC".to_owned()),
                                Ok(Err(e)) => (
                                    Err("ref".to_owned()),
                                    format!(
                                        "refused {}",
                                        format!("{e:?}").chars().take(230).collect::<String>()
                                    ),
                                ),
                                Ok(Ok(BooleanResult::Empty)) => (
                                    Err("EMPTY".to_owned()),
                                    if *want < 2e-3 {
                                        "right EMPTY".to_owned()
                                    } else {
                                        format!("WRONG EMPTY want {want}")
                                    },
                                ),
                                Ok(Ok(BooleanResult::Body(b))) => {
                                    let t = match std::panic::catch_unwind(
                                        std::panic::AssertUnwindSafe(|| {
                                            topo::validate_pseudomanifold(
                                                &b.body,
                                                b.contacts(),
                                                tol,
                                            )
                                        }),
                                    ) {
                                        Ok(Ok(())) => "ok".to_owned(),
                                        Err(_) => "t3PANIC".into(),
                                        Ok(Err(e)) => format!(
                                            "t3:{}",
                                            e.iter()
                                                .map(|e| format!("{e:?}")
                                                    .chars()
                                                    .take_while(|c| c.is_alphanumeric())
                                                    .collect::<String>())
                                                .collect::<std::collections::BTreeSet<_>>()
                                                .into_iter()
                                                .collect::<Vec<_>>()
                                                .join("/")
                                        ),
                                    };
                                    let v = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
                                        || {
                                            topo::mass_properties(
                                                &b.body,
                                                tol,
                                                topo::test_support::resolution(1e-6),
                                            )
                                            .map(|m| m.met().map(|m| m.volume))
                                        },
                                    ));
                                    let s = match v {
                                        Ok(Ok(Ok(v))) => {
                                            if (v - want).abs() < 2.5e-3 {
                                                format!("right {v:.8} {t}")
                                            } else {
                                                format!("WRONG {v} want {want} {t}")
                                            }
                                        }
                                        other => format!(
                                            "NOVOLUME {} {t}",
                                            format!("{other:?}")
                                                .chars()
                                                .take(200)
                                                .collect::<String>()
                                        ),
                                    };
                                    (Ok(b.body), s)
                                }
                            };
                            println!("R {i} {}: {said}", key.name());
                            seen.insert(key.clone(), got);
                        }
                        println!("TIME {i} {:.1}", clock.elapsed().as_secs_f64());
                        for (n, (at, nn)) in planes.iter().enumerate() {
                            for key in progs.iter().take(18).cloned().chain((0..3).map(Csg::M)) {
                                let Ok(x) = &seen[&key] else { continue };
                                let vol = |b: &Solid| {
                                    topo::mass_properties(
                                        b,
                                        tol,
                                        topo::test_support::resolution(1e-6),
                                    )
                                    .ok()
                                    .and_then(|m| m.met().ok().map(|m| m.volume))
                                };
                                let plane = topo::SplitPlane {
                                    origin: *at,
                                    normal: geom_core::UnitVec3::along(*nn),
                                };
                                let r =
                                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                        topo::split(x, &plane, tol)
                                    }));
                                let said = match r {
                                    Err(_) => "refused PANIC".to_owned(),
                                    Ok(Err(e)) => format!(
                                        "refused {}",
                                        format!("{e:?}").chars().take(230).collect::<String>()
                                    ),
                                    Ok(Ok(r)) => {
                                        let part = |p: &topo::SplitPart<f64>| {
                                            p.body().map_or(Some(0.0), |b| vol(b))
                                        };
                                        match (vol(x), part(&r.above), part(&r.below)) {
                                            (Some(v), Some(a), Some(b)) => {
                                                if (v - a - b).abs() < 1e-5 {
                                                    format!("right {a:.7} ok")
                                                } else {
                                                    format!("WRONG split {v} {a} {b}")
                                                }
                                            }
                                            _ => "NOVOLUME".into(),
                                        }
                                    }
                                };
                                println!("R {i} S{n}{}: {said}", key.name());
                            }
                        }
                    }
                })
                .unwrap();
        }
    });
}
