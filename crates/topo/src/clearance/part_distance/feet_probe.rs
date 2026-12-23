//! Reviewer probe: random parts beside faces whose distance has a closed
//! form, read whole (`distance_to_face`) and, on this head, by their feet
//! alone. Prints one line a case; a silent clear inside the band or a
//! refusal past it is collected and fails the test.

use geom::Curve3;
use geom_core::{Band, Interval, Point3, RigidMotion, Tol, Vec3};

use super::rows::on_body;
use super::{PartAt, Read, distance_to_face};
use crate::test_support_fixtures as fixtures;
use crate::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick(&mut self, xs: &[f64]) -> f64 {
        xs[(self.next() % xs.len() as u64) as usize]
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
}

#[derive(Clone, Debug)]
enum Part {
    Point(Point3<f64>),
    Line(Point3<f64>, Point3<f64>),
    Arc(Point3<f64>, Vec3<f64>, Vec3<f64>, f64, (f64, f64)),
    Cubic([Point3<f64>; 4]),
}

impl Part {
    fn eval(&self, s: f64) -> Point3<f64> {
        match self {
            Self::Point(q) => *q,
            Self::Line(a, b) => *a + (*b - *a) * s,
            Self::Arc(c, axis, start, r, (t0, t1)) => {
                let t = t0 + (t1 - t0) * s;
                let x = start.normalize();
                let y = axis.normalize().cross(x);
                *c + x * (r * t.cos()) + y * (r * t.sin())
            }
            Self::Cubic(k) => {
                let u = 1.0 - s;
                let w = [u * u * u, 3.0 * u * u * s, 3.0 * u * s * s, s * s * s];
                Point3::new(
                    (0..4).map(|i| w[i] * k[i].x).sum(),
                    (0..4).map(|i| w[i] * k[i].y).sum(),
                    (0..4).map(|i| w[i] * k[i].z).sum(),
                )
            }
        }
    }
}

enum Posed {
    Point(Point3<Interval>),
    Edge(Box<Curve3<Interval>>, (Interval, Interval)),
}

fn posed(part: &Part, pose: &RigidMotion<f64>) -> Posed {
    let iv = |x: f64| Interval::from_bounds(x, x);
    let p = |q: &Point3<f64>| pose.transform_point(*q);
    let over = |curve: Curve3<f64>, (a, b): (f64, f64)| {
        Posed::Edge(
            Box::new(geom_core::scalar_map::Reads::read_brackets(&curve)),
            (iv(a), iv(b)),
        )
    };
    match part {
        Part::Point(q) => Posed::Point(p(q).map(iv)),
        Part::Line(a, b) => {
            let (dir, length) = geom_core::UnitVec3::chord(p(b) - p(a));
            over(Curve3::line(p(a), dir), (0.0, length))
        }
        Part::Arc(centre, axis, start, r, span) => over(
            Curve3::circle(
                p(centre),
                pose.transform_vec(*axis),
                geom_core::Size::fixture(*r),
                pose.transform_vec(*start),
            ),
            *span,
        ),
        Part::Cubic(control) => {
            let knots =
                geom_core::KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3)
                    .unwrap();
            let net = geom::NurbsCurve3::new(knots, control.iter().map(p).collect(), vec![1.0; 4])
                .unwrap();
            over(Curve3::Nurbs(std::sync::Arc::new(net)), (0.0, 1.0))
        }
    }
}

/// The least of `f` over the part: a coarse scan, then each local least
/// refined by golden section.
fn least(part: &Part, f: &dyn Fn(Point3<f64>) -> f64) -> f64 {
    if let Part::Point(q) = part {
        return f(*q);
    }
    let n = 6000usize;
    let g = |s: f64| f(part.eval(s));
    let vals: Vec<f64> = (0..=n).map(|i| g(i as f64 / n as f64)).collect();
    let mut best = vals[0].min(vals[n]);
    for i in 0..=n {
        let left = i == 0 || vals[i] <= vals[i - 1];
        let right = i == n || vals[i] <= vals[i + 1];
        if left && right {
            let (mut a, mut b) = (
                i.saturating_sub(1) as f64 / n as f64,
                (i + 1).min(n) as f64 / n as f64,
            );
            for _ in 0..160 {
                let (m1, m2) = (a + (b - a) * 0.382, a + (b - a) * 0.618);
                if g(m1) < g(m2) {
                    b = m2;
                } else {
                    a = m1;
                }
            }
            best = best.min(g(0.5 * (a + b)));
        }
    }
    best
}

fn seg2(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

/// A point's distance to the polygon `poly` in the plane `z = 1`.
fn to_polygon(poly: &[(f64, f64)], q: Point3<f64>) -> f64 {
    let n = poly.len();
    let mut inside = false;
    let mut edge = f64::INFINITY;
    for i in 0..n {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        edge = edge.min(seg2((q.x, q.y), a, b));
        if (a.1 > q.y) != (b.1 > q.y) && q.x < a.0 + (q.y - a.1) / (b.1 - a.1) * (b.0 - a.0) {
            inside = !inside;
        }
    }
    if inside {
        (q.z - 1.0).abs()
    } else {
        edge.hypot(q.z - 1.0)
    }
}

const SQUARE: [(f64, f64); 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

fn lateral(rng: &mut Rng, b: f64) -> f64 {
    let m = rng.pick(&[0.3 * b, 0.95 * b, 1.05 * b, 1.5 * b, 3.0 * b, 30.0 * b, 1e-4, 0.01, 0.1, 0.3]);
    if rng.next() % 2 == 0 { m } else { -m }
}

fn height(rng: &mut Rng, b: f64) -> f64 {
    let m = rng.pick(&[
        0.0,
        0.2 * b,
        0.5 * b,
        0.95 * b,
        1.05 * b,
        1.5 * b,
        3.0 * b,
        30.0 * b,
        1e-4,
        0.01,
        0.3,
    ]);
    if rng.next() % 5 == 0 { -m } else { m }
}

/// Random parts from a point maker `at(lateral, along, height)`.
fn parts_from(
    rng: &mut Rng,
    b: f64,
    n: usize,
    at: &dyn Fn(f64, f64, f64) -> Point3<f64>,
    along: (f64, f64),
) -> Vec<Part> {
    let mut out = Vec::new();
    let mut pt = |rng: &mut Rng| {
        let l = lateral(rng, b);
        let a = rng.range(along.0, along.1);
        let h = height(rng, b);
        at(l, a, h)
    };
    for k in 0..n {
        out.push(match k % 6 {
            0 => Part::Point(pt(rng)),
            1 | 2 | 3 => Part::Line(pt(rng), pt(rng)),
            _ => Part::Cubic([pt(rng), pt(rng), pt(rng), pt(rng)]),
        });
    }
    out
}

fn poses() -> [(&'static str, RigidMotion<f64>); 2] {
    let out = 1e11 * band().zero();
    let turned = RigidMotion::rotation_about_normalized_axis(
        Point3::origin(),
        Vec3::new(2.0, 3.0, 6.0).normalize(),
        0.9,
    )
    .and_then(|m| m.translated(Vec3::new(out, -out, out)))
    .unwrap();
    [("rest", RigidMotion::identity()), ("turned", turned)]
}

fn tag(r: &Option<Read>) -> &'static str {
    match r {
        Some(Read::Clear) => "clear",
        Some(Read::InBand(_)) => "inband",
        Some(Read::Undecided(_)) => "undecided",
        Some(Read::AtBand(_)) => "atband",
        None => "none",
    }
}

fn run(
    name: &str,
    body: &Body<f64>,
    face: FaceKey,
    parts: &[Part],
    truth: &dyn Fn(Point3<f64>) -> f64,
    wrong: &mut Vec<String>,
) {
    let b = band().escalate();
    for (pose, motion) in &poses() {
        let moved = crate::transform_rigid(body, motion).unwrap();
        let started = std::time::Instant::now();
        let mut tally = std::collections::BTreeMap::<String, u32>::new();
        let only: Option<Vec<usize>> = std::env::var("PROBE_ONLY")
            .ok()
            .map(|s| s.split(',').filter_map(|x| x.parse().ok()).collect());
        for (k, part) in parts.iter().enumerate() {
            if only.as_ref().is_some_and(|o| !o.contains(&k)) {
                continue;
            }
            if only.is_some() {
                println!("PART {name} {k}: {part:?}");
            }
            let d = least(part, truth);
            let placed = posed(part, motion);
            let at = match &placed {
                Posed::Point(p) => PartAt::Point(*p),
                Posed::Edge(c, span) => PartAt::Edge(c, *span),
            };
            let t0 = std::time::Instant::now();
            let feet_only = std::env::var("FEET_ONLY").is_ok();
            let whole = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                if feet_only {
                    return Read::Undecided(super::RunStop::Floor);
                }
                on_body(&moved, face, None, band(), |w, keyed, regions| {
                    distance_to_face(&at, w, keyed, regions, band())
                })
            }));
            let ms = t0.elapsed().as_secs_f64() * 1e3;
            let panicked = whole.is_err();
            let whole = whole.ok();
            if panicked {
                println!("PANIC {name} {pose} {k}: {part:?}");
            }
            // HEAD-ONLY-BEGIN
            super::PIECES.with(|c| c.set(0));
            let t1 = std::time::Instant::now();
            let feet = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| on_body(&moved, face, None, band(), |w, keyed, regions| {
                use geom_brep::{NearRun, RunFrom};
                let from = match &placed {
                    Posed::Point(p) => RunFrom::Point(*p),
                    Posed::Edge(c, span) => RunFrom::Span(c, *span),
                };
                let (trim, _) = keyed.trim_parts();
                let mut run = NearRun::of(from, &trim).unwrap();
                while run.cuts() < 1024
                    && !super::past_the_band(super::lo(run.low()), band())
                    && run.step()
                {}
                super::by_feet(&at, w, super::lo(run.low()), regions, band())
            })));
            if feet.is_err() {
                println!("FEETPANIC {name} {pose} {k}: {part:?}");
            }
            let feet = feet.unwrap_or(None);
            println!("FEET {name} {pose} {k} pieces={} feet_ms={:.1}", super::PIECES.with(|c| c.get()), t1.elapsed().as_secs_f64() * 1e3);
            // HEAD-ONLY-END
            println!(
                "CASE {name} {pose} {k} truth={:.4} whole={} feet={} ms={ms:.1}",
                d / b,
                tag(&whole),
                tag(&feet)
            );
            *tally
                .entry(format!("{}/{}", tag(&whole), tag(&feet)))
                .or_default() += 1;
            for (how, got) in [("whole", &whole), ("feet", &feet)] {
                let bad = match got {
                    Some(Read::Clear) => d < 0.999 * b,
                    Some(Read::InBand(_)) => d > 1.02 * b,
                    _ => false,
                };
                if bad {
                    wrong.push(format!(
                        "{name} {pose} #{k} {how}: {} at {:.5} bands: {part:?}",
                        tag(got),
                        d / b
                    ));
                }
            }
        }
        println!(
            "TALLY {name} {pose}: {tally:?} in {:.1}s",
            started.elapsed().as_secs_f64()
        );
    }
}

fn count() -> usize {
    std::env::var("PROBE_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(240)
}

#[test]
fn probe_square() {
    let b = band().escalate();
    let mut rng = Rng(0x9E3779B97F4A7C15);
    let cube = fixtures::prism::<f64>(&SQUARE, 1.0, tol());
    // Beside the edge y = 0, and beside the corner at the origin.
    let mut parts = parts_from(
        &mut rng,
        b,
        count(),
        &|l, a, h| Point3::new(a, l, 1.0 + h),
        (0.2, 0.8),
    );
    parts.extend(parts_from(
        &mut rng,
        b,
        count() / 2,
        &|l, a, h| Point3::new(a, l, 1.0 + h),
        (-3.0 * b, 3.0 * b),
    ));
    let mut wrong = Vec::new();
    run(
        "square",
        &cube.body,
        cube.top_face,
        &parts,
        &|q| to_polygon(&SQUARE, q),
        &mut wrong,
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn probe_slot() {
    let b = band().escalate();
    let mut rng = Rng(0xD1B54A32D192ED03);
    let mut wrong = Vec::new();
    for (name, s) in [("slot4", 2.0 * b), ("slot1.2", 0.6 * b)] {
        let poly = [
            (-1.0, -1.0),
            (3.0, -1.0),
            (3.0, -s),
            (0.5, -s),
            (0.5, s),
            (3.0, s),
            (3.0, 1.0),
            (-1.0, 1.0),
        ];
        let tongue = [
            (-1.0, -1.0),
            (0.5, -1.0),
            (0.5, -s),
            (3.0, -s),
            (3.0, s),
            (0.5, s),
            (0.5, 1.0),
            (-1.0, 1.0),
        ];
        for (kind, poly) in [("slot", poly), ("tongue", tongue)] {
            let prism = fixtures::prism::<f64>(&poly, 1.0, tol());
            // Along the slot, and about its end at x = 1/2.
            let mut parts = parts_from(
                &mut rng,
                b,
                count() / 2,
                &|l, a, h| Point3::new(a, l, 1.0 + h),
                (0.6, 2.9),
            );
            parts.extend(parts_from(
                &mut rng,
                b,
                count() / 4,
                &|l, a, h| Point3::new(0.5 + a, l, 1.0 + h),
                (-3.0 * b, 3.0 * b),
            ));
            run(
                &format!("{name}-{kind}"),
                &prism.body,
                prism.top_face,
                &parts,
                &|q| to_polygon(&poly, q),
                &mut wrong,
            );
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn probe_drum() {
    use core::f64::consts::TAU;
    let b = band().escalate();
    let mut rng = Rng(0xA0761D6478BD642F);
    let drum = fixtures::seamed_drum::<f64>(1.0, 1.0, tol());
    let wall = drum
        .faces()
        .map(|(k, _)| k)
        .find(|&k| {
            matches!(
                drum.face(k).unwrap().surface().unwrap(),
                geom::Surface::Cylinder { .. }
            )
        })
        .unwrap();
    // Lateral: past the top rim (positive is off the wall); along: azimuth.
    let at = |l: f64, a: f64, h: f64| Point3::new((1.0 + h) * a.cos(), (1.0 + h) * a.sin(), 1.0 + l);
    let mut parts = parts_from(&mut rng, b, count(), &at, (-0.4, 0.4));
    parts.extend(parts_from(&mut rng, b, count() / 2, &at, (0.0, TAU)));
    for _ in 0..count() / 2 {
        let (l, h) = (lateral(&mut rng, b), height(&mut rng, b));
        let t0 = rng.range(-3.0, 3.0);
        let t1 = t0 + rng.pick(&[1e-3, 0.05, 0.7, 3.0, TAU]);
        parts.push(Part::Arc(
            Point3::new(0.0, 0.0, 1.0 + l),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
            1.0 + h,
            (t0, t1),
        ));
    }
    let mut wrong = Vec::new();
    let truth = |q: Point3<f64>| {
        let rho = q.x.hypot(q.y);
        let dz = (q.z - 1.0).max(-q.z).max(0.0);
        (rho - 1.0).hypot(dz)
    };
    run("drum", &drum, wall, &parts, &truth, &mut wrong);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn probe_cone() {
    use core::f64::consts::TAU;
    let b = band().escalate();
    let mut wrong = Vec::new();
    for (name, deg) in [("cone20", 20.0_f64), ("cone80", 80.0), ("cone45", 45.0)] {
        let mut rng = Rng(0xE7037ED1A0B428DB ^ deg.to_bits());
        let alpha = deg.to_radians();
        let (cone, cap) = fixtures::cone_cap(alpha, 1.0, tol());
        let slant = 1.0 / alpha.cos();
        let on = |t: f64, a: f64, h: f64| {
            let (r, z) = (
                t * alpha.sin() + h * alpha.cos(),
                t * alpha.cos() - h * alpha.sin(),
            );
            Point3::new(r * a.cos(), r * a.sin(), z)
        };
        // Past the rim (positive off the face), and about the apex.
        let rim = |l: f64, a: f64, h: f64| on(slant + l, a, h);
        let apex = |l: f64, a: f64, h: f64| on(l.abs(), a, h);
        let mut parts = parts_from(&mut rng, b, count(), &rim, (-0.4, 0.4));
        parts.extend(parts_from(&mut rng, b, count() / 2, &apex, (0.0, TAU)));
        // Near the axis and across it.
        for _ in 0..count() / 3 {
            let mut p = |rng: &mut Rng| {
                Point3::new(
                    lateral(rng, b) * 0.5,
                    lateral(rng, b) * 0.5,
                    rng.pick(&[1.2 * b, 2.5 * b, 5.0 * b, 40.0 * b, 1e-3, 0.3, -2.0 * b, -0.2]),
                )
            };
            parts.push(Part::Line(p(&mut rng), p(&mut rng)));
        }
        for _ in 0..count() / 3 {
            let (l, h) = (lateral(&mut rng, b), height(&mut rng, b));
            let t0 = rng.range(-3.0, 3.0);
            let t1 = t0 + rng.pick(&[1e-3, 0.05, 0.7, 3.0, TAU]);
            let q = on(slant + l, 0.0, h);
            parts.push(Part::Arc(
                Point3::new(0.0, 0.0, q.z),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                q.x.abs().max(1e-6),
                (t0, t1),
            ));
        }
        let end = (alpha.tan(), 1.0);
        let truth = |q: Point3<f64>| seg2((q.x.hypot(q.y), q.z), (0.0, 0.0), end);
        run(name, &cone, cap, &parts, &truth, &mut wrong);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn probe_sphere() {
    use core::f64::consts::{PI, TAU};
    let b = band().escalate();
    let mut rng = Rng(0x589965CC75374CC3);
    let (ball, south) = fixtures::sphere_cap(-0.5, tol());
    let rim = 2.0 * PI / 3.0;
    // Lateral: short of the rim (positive is off the cap); along: azimuth.
    let at = |l: f64, a: f64, h: f64| {
        let (phi, r) = (rim - l, 1.0 + h);
        Point3::new(r * phi.sin() * a.cos(), r * phi.sin() * a.sin(), r * phi.cos())
    };
    let pole = |l: f64, a: f64, h: f64| {
        let (phi, r) = (PI - l.abs(), 1.0 + h);
        Point3::new(r * phi.sin() * a.cos(), r * phi.sin() * a.sin(), r * phi.cos())
    };
    let mut parts = parts_from(&mut rng, b, count(), &at, (-0.4, 0.4));
    parts.extend(parts_from(&mut rng, b, count() / 3, &pole, (0.0, TAU)));
    for _ in 0..count() / 2 {
        let (l, h) = (lateral(&mut rng, b), height(&mut rng, b));
        let t0 = rng.range(-3.0, 3.0);
        let t1 = t0 + rng.pick(&[1e-3, 0.05, 0.7, 3.0, TAU]);
        let q = at(l, 0.0, h);
        parts.push(Part::Arc(
            Point3::new(0.0, 0.0, q.z),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
            q.x.abs(),
            (t0, t1),
        ));
        // A meridian arc across the rim or the pole.
        let m0 = rim - lateral(&mut rng, b);
        let alt = rim - lateral(&mut rng, b);
        let m1 = rng.pick(&[alt, PI + 0.3, PI - 3.0 * b, 0.2]);
        parts.push(Part::Arc(
            Point3::origin(),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            1.0 + h,
            (m0.min(m1), m0.max(m1) + 1e-6),
        ));
    }
    let mut wrong = Vec::new();
    let truth = |q: Point3<f64>| {
        let r = (q.x * q.x + q.y * q.y + q.z * q.z).sqrt();
        if q.z <= -0.5 * r {
            (r - 1.0).abs()
        } else {
            (q.x.hypot(q.y) - 0.75_f64.sqrt()).hypot(q.z + 0.5)
        }
    };
    run("sphere", &ball, south, &parts, &truth, &mut wrong);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

fn arc_dist(
    q: Point3<f64>,
    c: Point3<f64>,
    e1: Vec3<f64>,
    e2: Vec3<f64>,
    r: f64,
    (a0, a1): (f64, f64),
) -> f64 {
    use core::f64::consts::{PI, TAU};
    let v = q - c;
    let (x, y) = (v.dot(e1), v.dot(e2));
    let n = v.dot(e1.cross(e2));
    let mid = 0.5 * (a0 + a1);
    let mut th = y.atan2(x);
    while th < mid - PI {
        th += TAU;
    }
    while th > mid + PI {
        th -= TAU;
    }
    if th >= a0 && th <= a1 {
        return (x.hypot(y) - r).hypot(n);
    }
    let end = |a: f64| {
        let p = c + e1 * (r * a.cos()) + e2 * (r * a.sin());
        let d = q - p;
        (d.x * d.x + d.y * d.y + d.z * d.z).sqrt()
    };
    end(a0).min(end(a1))
}

#[test]
fn probe_torus() {
    use core::f64::consts::{PI, TAU};
    let b = band().escalate();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let x = Vec3::new(1.0, 0.0, 0.0);
    let (major, minor) = (2.0, 0.5);
    let mut wrong = Vec::new();
    for (name, us, vs) in [
        ("torus-outer", (0.3, 1.8), (-1.0, 1.0)),
        ("torus-inner", (0.3, 1.8), (PI - 1.0, PI + 1.0)),
    ] {
        let mut rng = Rng(0x2545F4914F6CDD1D ^ name.len() as u64);
        let (body, face) =
            crate::boxes::tests::torus_wall(Point3::origin(), z, x, major, minor, us, vs);
        let on = |u: f64, v: f64, h: f64| {
            let rho = major + (minor + h) * v.cos();
            Point3::new(rho * u.cos(), rho * u.sin(), (minor + h) * v.sin())
        };
        // Past the parallel v1 (positive off the patch), and past the side u1.
        let top = |l: f64, a: f64, h: f64| on(a, vs.1 + l / minor, h);
        let side = |l: f64, a: f64, h: f64| {
            on(us.1 + l / (major + minor * a.cos()), a, h)
        };
        let mut parts = parts_from(&mut rng, b, count(), &top, (us.0 + 0.2, us.1 - 0.2));
        parts.extend(parts_from(
            &mut rng,
            b,
            count(),
            &side,
            (vs.0 + 0.2, vs.1 - 0.2),
        ));
        for _ in 0..count() / 2 {
            // A tube circle beside the side, and a parallel beside the top.
            let (l, h) = (lateral(&mut rng, b), height(&mut rng, b));
            let u = us.1 + l / (major + minor);
            let out = Vec3::new(u.cos(), u.sin(), 0.0);
            let t0 = rng.range(-3.0, 3.0);
            let t1 = t0 + rng.pick(&[1e-3, 0.05, 0.7, 3.0, TAU]);
            parts.push(Part::Arc(
                Point3::origin() + out * major,
                out.cross(z),
                out,
                minor + h,
                (t0, t1),
            ));
            let v = vs.1 + lateral(&mut rng, b) / minor;
            parts.push(Part::Arc(
                Point3::new(0.0, 0.0, (minor + h) * v.sin()),
                z,
                x,
                major + (minor + h) * v.cos(),
                (t0, t1),
            ));
        }
        let truth = |q: Point3<f64>| {
            let mut u = q.y.atan2(q.x);
            let (um, vm) = (0.5 * (us.0 + us.1), 0.5 * (vs.0 + vs.1));
            while u < um - PI {
                u += TAU;
            }
            let rho = q.x.hypot(q.y);
            let mut v = q.z.atan2(rho - major);
            while v < vm - PI {
                v += TAU;
            }
            while v > vm + PI {
                v -= TAU;
            }
            if u >= us.0 && u <= us.1 && v >= vs.0 && v <= vs.1 {
                return ((rho - major).hypot(q.z) - minor).abs();
            }
            let mut d = f64::INFINITY;
            for vk in [vs.0, vs.1] {
                d = d.min(arc_dist(
                    q,
                    Point3::new(0.0, 0.0, minor * vk.sin()),
                    x,
                    z.cross(x),
                    major + minor * vk.cos(),
                    us,
                ));
            }
            for uk in [us.0, us.1] {
                let out = Vec3::new(uk.cos(), uk.sin(), 0.0);
                d = d.min(arc_dist(q, Point3::origin() + out * major, out, z, minor, vs));
            }
            d
        };
        run(name, &body, face, &parts, &truth, &mut wrong);
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
