//! Review probes for PR 11910 (reviewer y5): the rim's envelope on the
//! chart, "on" for a conic, and where a conic crosses a spheroid, each
//! against an oracle of the reviewer's own. A row prints a line per finding
//! and a summary, and asserts nothing.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::too_many_lines,
    clippy::many_single_char_names,
    clippy::cast_precision_loss,
    clippy::similar_names,
    clippy::type_complexity,
    dead_code
)]

use crate::shared::tol::band;
use core::f64::consts::TAU;
use geom::{Curve3, Frame, SpheroidRadii, Surface};
use geom_brep::curve_face::{MeetingKind, Pose, cross};
use geom_brep::curve_pair::Span;
use geom_brep::{PcurveCache, chart_pcurve_over};
use geom_core::test_support::RawEnds as _;
use geom_core::{Point3, Size, Tol, Vec3};

const RADII: [(f64, f64); 8] = [
    (1.0, 1.5),
    (1.5, 1.0),
    (1.0, 100.0),
    (100.0, 1.0),
    (0.01, 1.0),
    (1.0, 0.01),
    (1.0, 10.0),
    (10.0, 1.0),
];

/// A small generator, so that a run repeats.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
                self.range(-1.0, 1.0),
            );
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v / n;
            }
        }
    }
}

fn frame(tilted: bool) -> Frame<f64> {
    if tilted {
        Frame::new(
            Point3::new(0.4, -1.1, 0.7),
            Vec3::new(2.0, -1.0, 2.0) / 3.0,
            Vec3::new(1.0, 2.0, 0.0) / 5.0_f64.sqrt(),
        )
    } else {
        Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
    }
}

fn spheroid(f: Frame<f64>, (a, c): (f64, f64)) -> Surface<f64> {
    Surface::Spheroid {
        frame: f,
        radii: SpheroidRadii::fixture(a, c, Tol::witness()),
    }
}

/// `p` in the spheroid's own axes.
fn local(f: &Frame<f64>, p: Point3<f64>) -> (f64, f64, f64) {
    let d = p - f.origin();
    (d.dot(f.u_ref()), d.dot(f.v_ref()), d.dot(f.axis()))
}

/// `(x² + y²)/a² + z²/c² − 1`.
fn form(f: &Frame<f64>, (a, c): (f64, f64), p: Point3<f64>) -> f64 {
    let (x, y, z) = local(f, p);
    (x * x + y * y) / (a * a) + z * z / (c * c) - 1.0
}

/// The distance of `p` from the spheroid: the nearest point of the
/// meridian ellipse, by bisection on the Lagrange multiplier (Eberly).
/// Signed, negative inside.
fn distance(f: &Frame<f64>, (a, c): (f64, f64), p: Point3<f64>) -> f64 {
    let (x, y, z) = local(f, p);
    let (rho, h) = (x.hypot(y), z.abs());
    // Semi-axes e0 ≥ e1 with their coordinates.
    let (e0, e1, y0, y1) = if a >= c { (a, c, rho, h) } else { (c, a, h, rho) };
    let sign = if (rho / a).powi(2) + (h / c).powi(2) < 1.0 {
        -1.0
    } else {
        1.0
    };
    let d = if y1 > 0.0 {
        if y0 > 0.0 {
            let (z0, z1) = (y0 / e0, y1 / e1);
            let g = z0 * z0 + z1 * z1 - 1.0;
            if g == 0.0 {
                0.0
            } else {
                let r0 = (e0 / e1).powi(2);
                let n0 = r0 * z0;
                let (mut s0, mut s1) = (z1 - 1.0, if g < 0.0 { 0.0 } else { n0.hypot(z1) - 1.0 });
                let mut s = 0.0;
                for _ in 0..200 {
                    s = 0.5 * (s0 + s1);
                    if s == s0 || s == s1 {
                        break;
                    }
                    let (r0s, r1s) = (n0 / (s + r0), z1 / (s + 1.0));
                    let g = r0s * r0s + r1s * r1s - 1.0;
                    if g > 0.0 {
                        s0 = s;
                    } else if g < 0.0 {
                        s1 = s;
                    } else {
                        break;
                    }
                }
                let (x0, x1) = (r0 * y0 / (s + r0), y1 / (s + 1.0));
                (x0 - y0).hypot(x1 - y1)
            }
        } else {
            (y1 - e1).abs()
        }
    } else {
        let (numer, denom) = (e0 * y0, e0 * e0 - e1 * e1);
        if numer < denom {
            let xde0 = numer / denom;
            let (x0, x1) = (e0 * xde0, e1 * (1.0 - xde0 * xde0).sqrt());
            (x0 - y0).hypot(x1)
        } else {
            (y0 - e0).abs()
        }
    };
    sign * d
}

/// The section of the spheroid whose image on the unit ball is the circle
/// of normal `n` at height `h`, as an ellipse on its own axes.
fn section(f: &Frame<f64>, (a, c): (f64, f64), n: Vec3<f64>, h: f64) -> Curve3<f64> {
    let r = (1.0 - h * h).sqrt();
    let e1 = n.cross(if n.x.abs() < 0.9 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    })
    .normalize();
    let e2 = n.cross(e1);
    let stretch = |v: Vec3<f64>| f.u_ref() * (a * v.x) + f.v_ref() * (a * v.y) + f.axis() * (c * v.z);
    let (p, q) = (stretch(e1 * r), stretch(e2 * r));
    let centre = f.origin() + stretch(n * h);
    // Principal axes of the conjugate pair.
    let t0 = 0.5 * (2.0 * p.dot(q)).atan2(p.dot(p) - q.dot(q));
    let (big, small) = (
        p * t0.cos() + q * t0.sin(),
        q * t0.cos() - p * t0.sin(),
    );
    ellipse(centre, big, small)
}

fn ellipse(centre: Point3<f64>, big: Vec3<f64>, small: Vec3<f64>) -> Curve3<f64> {
    let n = big.cross(small).normalize();
    let u = big.normalize();
    if (big.norm() - small.norm()).abs() <= 1e-13 * big.norm() {
        return Curve3::circle(centre, n, Size::fixture(big.norm()), u);
    }
    Curve3::ellipse(
        centre,
        n,
        Size::fixture(big.norm()),
        Size::fixture(small.norm()),
        u,
    )
    .expect("an ellipse")
}

/// The conic's centre and its two semi-axes as vectors.
fn axes(c: &Curve3<f64>) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let conic = c.conic().unwrap();
    let (p, q) = conic.semi_diameters();
    (conic.point_at(0.0) - p, p, q)
}

/// `c` moved off: shifted by `by·way`, scaled so that its major semi-axis
/// is `by` longer, or leaned so that its major end rises `by` off its
/// plane.
fn perturbed(c: &Curve3<f64>, kind: usize, by: f64, way: Vec3<f64>) -> Curve3<f64> {
    let (centre, p, q) = axes(c);
    let n = p.cross(q).normalize();
    match kind {
        0 => ellipse(centre + way * by, p, q),
        1 => ellipse(centre, p * (1.0 + by / p.norm()), q * (1.0 + by / p.norm())),
        2 => ellipse(centre, p + n * by, q),
        _ => ellipse(centre, p, q + n * by),
    }
}

fn max_abs_distance(
    f: &Frame<f64>,
    radii: (f64, f64),
    c: &Curve3<f64>,
    (t0, t1): (f64, f64),
    steps: u32,
) -> f64 {
    (0..=steps)
        .map(|i| {
            let t = t0 + (t1 - t0) * f64::from(i) / f64::from(steps);
            distance(f, radii, c.eval(t)).abs()
        })
        .fold(0.0, f64::max)
}

fn spans(rng: &mut Rng) -> [(f64, f64); 4] {
    let s = rng.range(0.0, TAU);
    [
        (0.0, TAU),
        (s, s + rng.range(0.05, 1.0)),
        (s, s + rng.range(1.0, 5.0)),
        (s, s + 1e-3),
    ]
}

/// Claim 2: an image that certifies bounds how far it strays from its
/// edge, in the body's metres, by its envelope. Sections exact and moved
/// off by fractions and multiples of the band.
#[test]
fn y5_the_envelope_bounds_the_sampled_miss() {
    let (eps, k) = (band().zero(), band().escalate());
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut worst = (0.0_f64, String::new());
    let (mut tried, mut certified, mut broke, mut wide) = (0, 0, 0, 0);
    for radii in RADII {
        for tilted in [false, true] {
            let f = frame(tilted);
            let s = spheroid(f, radii);
            for case in 0..40 {
                let n = match case % 4 {
                    // Nearly square to the axis: the rim runs round it.
                    0 => (Vec3::unit_z() + rng.unit() * rng.range(1e-6, 0.3)).normalize(),
                    // Nearly along it: the rim passes beside the poles.
                    1 => (Vec3::unit_x() + rng.unit() * rng.range(1e-3, 0.3)).normalize(),
                    _ => rng.unit(),
                };
                let h = match case % 5 {
                    0 => rng.range(-0.2, 0.2),
                    // Through a pole to within a little.
                    1 => n.z + rng.range(-1e-3, 1e-3),
                    2 => rng.range(0.9, 0.999),
                    _ => rng.range(-0.95, 0.95),
                };
                if h.abs() >= 0.9995 {
                    continue;
                }
                let exact = section(&f, radii, n, h);
                for (kind, mult) in [
                    (0, 0.0),
                    (0, 0.3),
                    (0, 0.9),
                    (0, 3.0),
                    (1, 0.5),
                    (1, 3.0),
                    (2, 0.5),
                    (2, 3.0),
                    (3, 0.9),
                    (0, 9.0),
                    (1, 30.0),
                    (0, 100.0),
                ] {
                    let way = rng.unit();
                    let carrier = perturbed(&exact, kind, mult * eps, way);
                    for span in spans(&mut rng) {
                        tried += 1;
                        let Ok(image) = chart_pcurve_over(&carrier, span.0, span.1, &s, band())
                        else {
                            continue;
                        };
                        let Ok(cache) =
                            PcurveCache::certify(image.clone(), span.0, span.1, &carrier, &s, band())
                        else {
                            continue;
                        };
                        certified += 1;
                        let envelope = cache.certificate().envelope;
                        let steps = 3000;
                        let (mut sup, mut at) = (0.0_f64, 0.0);
                        for i in 0..=steps {
                            let t = span.0 + (span.1 - span.0) * f64::from(i) / f64::from(steps);
                            let q = image.eval(t);
                            let miss = s.eval(q.x, q.y).distance(carrier.eval(t));
                            if miss > sup {
                                (sup, at) = (miss, t);
                            }
                        }
                        let slack = 64.0 * f64::EPSILON * radii.0.max(radii.1).max(2.0);
                        let off = max_abs_distance(&f, radii, &carrier, span, 600);
                        if sup > envelope + slack {
                            broke += 1;
                            println!(
                                "ENVELOPE {radii:?} tilted {tilted} n {n:?} h {h} kind {kind} by {mult}ε span {span:?}: sampled {sup:e} at {at} > envelope {envelope:e}; true off {off:e}"
                            );
                        }
                        if off > k {
                            wide += 1;
                            println!(
                                "CERTIFIED-OFF {radii:?} tilted {tilted} n {n:?} h {h} kind {kind} by {mult}ε span {span:?}: stands {off:e} off (Kε {k:e}), envelope {envelope:e}, sampled {sup:e}"
                            );
                        }
                        if envelope > 0.0 && sup / envelope > worst.0 {
                            worst = (
                                sup / envelope,
                                format!("{radii:?} kind {kind} by {mult}ε span {span:?}: {sup:e}/{envelope:e}"),
                            );
                        }
                    }
                }
            }
        }
    }
    println!(
        "SUMMARY envelope: tried {tried}, certified {certified}, sampled past envelope {broke}, certified more than Kε off {wide}; tightest {worst:?}"
    );
}

#[derive(Debug, PartialEq)]
enum Read {
    On,
    Touch,
    At(Vec<(f64, f64)>),
    Apart,
    Refused(String),
}

fn read(carrier: &Curve3<f64>, (t0, t1): (f64, f64), s: &Surface<f64>) -> Read {
    let span = Span::new(carrier, (t0, t1));
    let found = match cross(&span, s, band()) {
        Ok(found) => found,
        Err(e) => return Read::Refused(format!("{e:?}").chars().take(160).collect()),
    };
    match found.pose {
        Pose::Lies(_) => Read::On,
        Pose::Tangent(_) => Read::Touch,
        Pose::Apart => Read::Apart,
        _ => Read::At(
            found
                .meetings
                .iter()
                .map(|m| {
                    let t = m.place.value().lo();
                    let tag = if matches!(m.kind, MeetingKind::Cross) {
                        0.0
                    } else {
                        1.0
                    };
                    (t, tag)
                })
                .collect(),
        ),
    }
}

/// Claim 3: a conic that stands past `Kε` off the spheroid somewhere on
/// its span never reads on it; one within a small share of ε is not read
/// off or crossing.
#[test]
fn y5_on_is_read_only_within_the_band() {
    let (eps, k) = (band().zero(), band().escalate());
    let mut rng = Rng(0x1234_5678_9abc_def1);
    let (mut tried, mut wrong_on, mut wrong_off, mut on, mut refused_exact) = (0, 0, 0, 0, 0);
    let mut exact_reads = std::collections::BTreeMap::<String, usize>::new();
    let (mut farthest_on, mut on_past_two) = (0.0_f64, 0);
    for radii in RADII {
        for tilted in [false, true] {
            let f = frame(tilted);
            let s = spheroid(f, radii);
            for case in 0..10 {
                let n = match case % 3 {
                    0 => (Vec3::unit_z() + rng.unit() * rng.range(1e-6, 0.3)).normalize(),
                    1 => (Vec3::unit_x() + rng.unit() * rng.range(1e-3, 0.3)).normalize(),
                    _ => rng.unit(),
                };
                let h = if case % 4 == 0 {
                    rng.range(0.9, 0.999)
                } else {
                    rng.range(-0.95, 0.95)
                };
                let exact = section(&f, radii, n, h);
                for (kind, mult) in [
                    (0, 0.0),
                    (0, 0.2),
                    (1, 0.2),
                    (2, 0.2),
                    (0, 2.0),
                    (1, 2.0),
                    (2, 2.0),
                    (3, 2.0),
                    (0, 12.0),
                    (1, 12.0),
                    (2, 12.0),
                    (3, 12.0),
                    (0, 30.0),
                    (1, 30.0),
                    (2, 50.0),
                    (3, 50.0),
                    (0, 100.0),
                    (1, 100.0),
                    (2, 100.0),
                    (0, 300.0),
                    (0, 1000.0),
                    (1, 1000.0),
                    (2, 3000.0),
                ] {
                    let way = rng.unit();
                    let carrier = perturbed(&exact, kind, mult * eps, way);
                    for span in spans(&mut rng) {
                        tried += 1;
                        let off = max_abs_distance(&f, radii, &carrier, span, 300);
                        let got = read(&carrier, span, &s);
                        if got == Read::On {
                            on += 1;
                            farthest_on = farthest_on.max(off / eps);
                            if off > 2.0 * eps {
                                on_past_two += 1;
                            }
                            if off > k {
                                wrong_on += 1;
                                println!(
                                    "ON-BUT-OFF {radii:?} tilted {tilted} n {n:?} h {h} kind {kind} by {mult}ε span {span:?}: stands {:.2}ε off",
                                    off / eps
                                );
                            }
                        } else if mult == 0.0 {
                            let key = match &got {
                                Read::Refused(why) => format!(
                                    "{radii:?} refused: {}",
                                    why.chars().take(70).collect::<String>()
                                ),
                                other => {
                                    wrong_off += 1;
                                    println!(
                                        "EXACT-NOT-ON {radii:?} tilted {tilted} n {n:?} h {h} span {span:?}: {other:?} (stands {off:e} off)"
                                    );
                                    format!("{radii:?} read off")
                                }
                            };
                            refused_exact += 1;
                            *exact_reads.entry(key).or_default() += 1;
                        } else if off < 0.5 * eps && !matches!(got, Read::Refused(_)) {
                            wrong_off += 1;
                            println!(
                                "IN-BAND-READ-OFF {radii:?} tilted {tilted} kind {kind} by {mult}ε span {span:?}: {got:?} (stands {:.3}ε off)",
                                off / eps
                            );
                        }
                    }
                }
            }
        }
    }
    println!(
        "SUMMARY on: tried {tried}, read on {on}, on past Kε {wrong_on}, in band or exact read off {wrong_off}, exact not on {refused_exact}"
    );
    println!("SUMMARY on: the farthest carrier read on stands {farthest_on:.3}ε off; read on past 2ε: {on_past_two}");
    for (key, count) in exact_reads {
        println!("  exact not on: {count} × {key}");
    }
}

/// Where the distance changes sign along `curve` over the span, each
/// refined by bisection, and the least `|distance|` at an extreme between.
fn changes(
    f: &Frame<f64>,
    radii: (f64, f64),
    curve: &Curve3<f64>,
    (t0, t1): (f64, f64),
    steps: u32,
) -> (Vec<f64>, f64) {
    let g = |t: f64| form(f, radii, curve.eval(t));
    let t = |i: u32| t0 + (t1 - t0) * f64::from(i) / f64::from(steps);
    let mut roots = Vec::new();
    let mut graze = f64::INFINITY;
    let mut prev = g(t(0));
    let mut prev2 = prev;
    for i in 1..=steps {
        let now = g(t(i));
        if (prev > 0.0) != (now > 0.0) {
            let (mut lo, mut hi) = (t(i - 1), t(i));
            for _ in 0..60 {
                let mid = 0.5 * (lo + hi);
                if (g(mid) > 0.0) == (prev > 0.0) {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            roots.push(0.5 * (lo + hi));
        }
        // A local extreme of |g| that does not change sign.
        if i >= 2 && prev.abs() <= prev2.abs() && prev.abs() <= now.abs() && (prev2 > 0.0) == (now > 0.0) {
            let d = distance(f, radii, curve.eval(t(i - 1))).abs();
            graze = graze.min(d);
        }
        prev2 = prev;
        prev = now;
    }
    (roots, graze)
}

/// Claim 4: the crossings of a conic with a spheroid, their number and
/// places, over whole turns and parts, with ends beside a crossing.
#[test]
fn y5_crossings_against_the_distance() {
    let (eps, k) = (band().zero(), band().escalate());
    let mut rng = Rng(0xfeed_beef_cafe_0001);
    let (mut tried, mut read_n, mut wrong, mut refused) = (0, 0, 0, 0);
    let mut by_count = [0_usize; 5];
    for radii in RADII {
        let (a, c) = radii;
        if eps < 1e-10 && f64::max(a / c, c / a) > 10.0 {
            continue;
        }
        for tilted in [false, true] {
            let f = frame(tilted);
            let s = spheroid(f, radii);
            let small = a.min(c);
            let big = a.max(c);
            for case in 0..150 {
                let at = |x: f64, y: f64, z: f64| {
                    f.origin() + (f.u_ref() * x + f.v_ref() * y) * a + f.axis() * (z * c)
                };
                // A centre in or near the body, and semi-axes at the body's
                // scales.
                let u = rng.unit() * rng.range(0.0, 1.4);
                let centre = at(u.x, u.y, u.z);
                let n = rng.unit();
                let p = n.cross(rng.unit()).normalize();
                let q = n.cross(p);
                let scale = |rng: &mut Rng| match case % 4 {
                    0 => rng.range(0.1, 1.5) * small,
                    1 => rng.range(0.1, 1.5) * big,
                    2 => rng.range(0.3, 3.0) * (small * big).sqrt(),
                    _ => rng.range(0.02, 0.3) * small,
                };
                let (r0, r1) = (scale(&mut rng), scale(&mut rng));
                let (r0, r1) = (r0.max(r1), r0.min(r1));
                let curve = ellipse(centre, p * r0, q * r1);
                let (whole, graze) = changes(&f, radii, &curve, (0.0, TAU), 40_000);
                // Away from any touch: by a share of the body's least size.
                if graze < 1e-3 * small {
                    continue;
                }
                let mut asks = vec![(0.05, 0.05 + TAU)];
                // A span from beside each crossing: a little before, a
                // little after, and on it.
                for &r in &whole {
                    for back in [1e-2, 1e-5, 30.0 * eps / r0, 3.0 * eps / r0] {
                        asks.push((r - back, r + 1.0));
                        asks.push((r + back, r + 1.0));
                        asks.push((r - 1.0, r - back));
                        asks.push((r - 1.0, r + back));
                    }
                }
                for span in asks {
                    tried += 1;
                    let (want, _) = changes(&f, radii, &curve, span, 20_000);
                    // An end within the band of the surface is the caller's
                    // nick: only what is read is checked there.
                    let end_off = |t: f64| distance(&f, radii, curve.eval(t)).abs();
                    let near_end = end_off(span.0).min(end_off(span.1));
                    let got = read(&curve, span, &s);
                    match &got {
                        Read::Refused(_) => refused += 1,
                        Read::On | Read::Touch => {
                            wrong += 1;
                            println!(
                                "CROSS {radii:?} tilted {tilted} {curve:?} span {span:?}: {got:?}, the distance changes sign at {want:?}"
                            );
                        }
                        Read::Apart | Read::At(_) => {
                            read_n += 1;
                            let found: Vec<f64> = match &got {
                                Read::At(v) => v.iter().map(|m| m.0).collect(),
                                _ => Vec::new(),
                            };
                            by_count[found.len().min(4)] += 1;
                            // Each crossing well inside the span is found,
                            // and each found is a crossing.
                            let step = (span.1 - span.0) / 20_000.0;
                            let slack = 2.0 * step + 4.0 * k / r1.min(r0);
                            let missing: Vec<f64> = want
                                .iter()
                                .copied()
                                .filter(|w| !found.iter().any(|g| (g - w).abs() <= slack))
                                .filter(|w| (w - span.0).min(span.1 - w) > slack)
                                .collect();
                            let extra: Vec<f64> = found
                                .iter()
                                .copied()
                                .filter(|g| !want.iter().any(|w| (g - w).abs() <= slack))
                                .filter(|g| end_off(*g) > 4.0 * k)
                                .collect();
                            let apart_wrong = got == Read::Apart
                                && max_abs_distance(&f, radii, &curve, span, 4000) >= 0.0
                                && (0..=4000).any(|i| {
                                    let t = span.0 + (span.1 - span.0) * f64::from(i) / 4000.0;
                                    end_off(t) < 0.5 * eps
                                });
                            if !missing.is_empty() || !extra.is_empty() || apart_wrong {
                                wrong += 1;
                                println!(
                                    "CROSS {radii:?} tilted {tilted} {curve:?} span {span:?}: read {got:?}; want {want:?}; missing {missing:?} extra {extra:?} apart_wrong {apart_wrong} nearest end {:.2}ε",
                                    near_end / eps
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    println!(
        "SUMMARY cross: tried {tried}, read {read_n} ({by_count:?} by crossings), refused {refused}, wrong {wrong}"
    );
}
