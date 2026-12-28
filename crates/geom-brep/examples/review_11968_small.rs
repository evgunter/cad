//! Review of PR 11968's merged head: conics too small, or too narrow, to be
//! shown to turn about an elliptic wall's axis, against a sum over their own
//! points. `review_11968_small <seed> <count>`, or `boxes`.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::panic,
    missing_docs
)]
use core::f64::consts::{PI, TAU};
use geom::{Curve3, Frame, SectionAxes, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{LoopEdge, curved_face_loops};
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Decide, Interval, Point3, Real, Size, Tol, Vec3};
use std::collections::BTreeMap;
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    fn l(&mut self, a: f64, b: f64) -> f64 {
        self.r(a.ln(), b.ln()).exp()
    }
}
fn v3<T: Real>(v: Vec3<f64>) -> Vec3<T> {
    Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z))
}
fn frame<T: Real>() -> Frame<T> {
    let v = |x: f64, y: f64, z: f64| {
        let t = |k: f64| T::from_f64(k) / T::from_f64(3.0);
        Vec3::new(t(x), t(y), t(z))
    };
    let o = Point3::new(T::from_f64(-0.5), T::from_f64(4.0), T::from_f64(1.25));
    // `AXIS=1`: along the axes, where a boxed height stays out of the radial parts.
    if std::env::var("AXIS").is_ok() {
        return Frame::new(o, v(0.0, 0.0, 3.0), v(3.0, 0.0, 0.0));
    }
    Frame::new(o, v(2.0, 2.0, 1.0), v(1.0, -2.0, 2.0))
}
const LEFT: f64 = -0.3;
/// The face under `conic` over `t0..t1`, down to the level 0 and from `LEFT`.
fn measure<T: Decide>(
    (a, b): (f64, f64),
    u: f64,
    conic: Curve3<T>,
    (t0, t1): (f64, f64),
    ((u0, v0), (u1, v1)): ((f64, f64), (f64, f64)),
) -> Result<(T, T), String> {
    let (f, l) = (frame::<T>(), T::from_f64);
    let up = |u: f64, (v0, v1): (f64, f64)| {
        let foot = f.origin() + f.u_ref() * l(a * u.cos()) + f.v_ref() * l(b * u.sin());
        LoopEdge::hand_built(
            Curve3::line(foot, f.axis_unit()),
            l(v0.min(v1)),
            l(v0.max(v1)),
            v0 < v1,
            0,
            1,
        )
    };
    let along = |v: f64, (u0, u1): (f64, f64)| {
        let rim = Curve3::Ellipse(geom::Ellipse::new(
            Frame::new(f.origin() + f.axis() * l(v), f.axis(), f.u_ref()),
            Size::fixture(l(a)),
            Size::fixture(l(b)),
        ));
        LoopEdge::hand_built(rim, l(u0.min(u1)), l(u0.max(u1)), u0 < u1, 0, 1)
    };
    let left = u + LEFT;
    let edges = [
        along(0.0, (left, u1)),
        up(u1, (0.0, v1)),
        LoopEdge::hand_built(conic, l(t0), l(t1), false, 0, 1),
        along(v0, (u0, left)),
        up(left, (v0, 0.0)),
    ];
    let wall = Surface::EllipticCylinder {
        frame: f,
        section: SectionAxes::fixture_at(a, b, Tol::witness()),
    };
    curved_face_loops(
        &wall,
        &[&edges],
        FaceSense::ALONG,
        Band::linear(Tol::witness()).unwrap(),
    )
    .map(|m| (m.area, m.flux))
    .map_err(|e| {
        format!("{e:?}")
            .chars()
            .take(std::env::var("LONG").map_or(20, |n| n.parse().unwrap()))
            .collect()
    })
}
fn gauss(n: usize, (u0, u1): (f64, f64), f: impl Fn(f64) -> f64) -> f64 {
    let q = 0.6f64.sqrt();
    let w = (u1 - u0) / n as f64;
    (0..n)
        .flat_map(|i| {
            [(-q, 5.0 / 18.0), (0.0, 8.0 / 18.0), (q, 5.0 / 18.0)]
                .map(|(z, g)| (u0 + w * (i as f64 + 0.5 + 0.5 * z), g * w))
        })
        .map(|(u, g)| g * f(u))
        .sum()
}
/// Boxes of tall narrow ellipses whose height is undecided.
fn boxes() {
    let eps = Tol::witness().eps();
    let (a, b) = (2.0, 1.25);
    let f = frame::<Interval>();
    let g = frame::<f64>();
    for wide in [0.1, 0.5] {
        let x = wide * eps.sqrt();
        for (lo, hi) in [
            (0.2, 0.5),
            (0.5 * eps, 0.5),
            (5.0 * eps, 0.5),
            (5.0 * eps, 40.0 * eps),
        ] {
            let end = PI;
            let touch = f.origin() + f.u_ref() * Interval::from_f64(a) + f.axis();
            let boxed = Curve3::Ellipse(geom::Ellipse::new(
                Frame::new(touch, f.u_ref(), f.v_ref()),
                Size::fixture(Interval::from_f64(x)),
                Size::fixture(Interval::from_bounds(lo, hi)),
            ));
            // The two ends are level whatever the height, so every other edge is still.
            let u = |t: f64| (x * t.cos() / b).atan2(1.0);
            let ends = ((u(0.0), 1.0), (u(end), 1.0));
            let wide_got = measure::<Interval>((a, b), 0.0, boxed, (0.0, end), ends);
            for y in [lo, hi] {
                let touch = g.origin() + g.u_ref() * a + g.axis();
                let _ = touch;
                let truth = gauss(2000, (LEFT, ends.1.0), |u| (a * u.sin()).hypot(b * u.cos()))
                    + {
                        // From the right end up over the ellipse to the left end is `t` backward.
                        gauss(2000, (0.0, end), |t| {
                            let p = x * t.cos() / b;
                            let du = -x * t.sin() / b / (1.0 + p * p);
                            let w = p.atan();
                            -(1.0 + y * t.sin()) * du * (a * w.sin()).hypot(b * w.cos())
                        }) * -1.0
                    }
                    + gauss(2000, (ends.0.0, LEFT), |u| (a * u.sin()).hypot(b * u.cos())) * -1.0
                    + 0.0;
                // What the loop encodes: the low edge at height 0 gives nothing; the conic
                // run back and the level edge give the area over it.
                let area = truth
                    - gauss(2000, (LEFT, ends.1.0), |u| (a * u.sin()).hypot(b * u.cos()))
                    + 0.0;
                let _ = area;
                let level = gauss(2000, (LEFT, ends.0.0), |u| (a * u.sin()).hypot(b * u.cos()));
                let over = gauss(2000, (0.0, end), |t| {
                    let p = x * t.cos() / b;
                    let du = -x * t.sin() / b / (1.0 + p * p);
                    let w = p.atan();
                    (1.0 + y * t.sin()) * du * (a * w.sin()).hypot(b * w.cos())
                });
                let want = level + over;
                match &wide_got {
                    Ok((m, _)) => println!(
                        "{x:.1e} m wide, height boxed {lo:e} to {hi:e}: [{:.12}, {:.12}], the member {y:e} is {want:.12}: {}",
                        m.lo(),
                        m.hi(),
                        if m.lo() - 40.0 * eps <= want && want <= m.hi() + 40.0 * eps {
                            "held".into()
                        } else {
                            format!(
                                "NOT HELD, by {:.1e}, {:.0} eps",
                                (want - m.hi()).max(m.lo() - want),
                                (want - m.hi()).max(m.lo() - want) / eps
                            )
                        }
                    ),
                    Err(e) => {
                        println!("{x:.1e} m wide, height boxed {lo:e} to {hi:e}: refused {e}")
                    }
                }
            }
        }
    }
}
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let eps = Tol::witness().eps();
    println!("eps {eps:e}");
    if args[0] == "boxes" {
        return boxes();
    }
    let mut r = Rng(args[0]
        .parse::<u64>()
        .unwrap()
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        | 1);
    let f = frame::<f64>();
    let mut tally = BTreeMap::<String, usize>::new();
    let mut worst: Vec<(f64, f64, String)> = vec![];
    for i in 0..args[1].parse::<usize>().unwrap() {
        let (a, b) =
            [(2.0, 1.25), (0.75, 2.0), (3.0, 0.25), (1.0, 1.00001)][(r.u() * 4.0) as usize];
        let u = r.r(-1.4, 1.4);
        let (cu, su) = (u.cos(), u.sin());
        let p = f.origin() + f.u_ref() * (a * cu) + f.v_ref() * (b * su) + f.axis();
        let out = (f.u_ref() * (cu / a) + f.v_ref() * (su / b)).normalize();
        let across = f.axis().cross(out);
        // The conic's plane, turned about the normal and leaned to it.
        let roll = [0.0, PI / 2.0, r.r(0.0, PI)][(r.u() * 3.0) as usize];
        let lean =
            [0.0, PI / 2.0, r.r(-PI, PI), eps.sqrt() * r.r(-1.0, 1.0)][(r.u() * 4.0) as usize];
        let x = across * roll.cos() + f.axis() * roll.sin();
        let y0 = across * -roll.sin() + f.axis() * roll.cos();
        let y = y0 * lean.cos() + out * lean.sin();
        let (sx, sy) = (r.l(2.0 * eps, 1.0), r.l(2.0 * eps, 1.0));
        // On the wall at its start.
        let t0 = r.r(0.0, TAU);
        let centre = p - x * (sx * t0.cos()) - y * (sy * t0.sin());
        let n = x.cross(y);
        let conic = Curve3::Ellipse(geom::Ellipse::new(
            Frame::new(centre, n, x),
            Size::fixture(sx),
            Size::fixture(sy),
        ));
        let point = |t: f64| conic.eval(t) - f.origin();
        let off = |t: f64| {
            let w = point(t);
            ((w.dot(f.u_ref()) / a).hypot(w.dot(f.v_ref()) / b) - 1.0).abs() * a.min(b)
        };
        let mut span = [TAU, r.r(PI, TAU), r.r(0.1, PI)][(r.u() * 3.0) as usize];
        while (0..=300).any(|j| off(t0 + span * f64::from(j) / 300.0) > 0.5 * eps) {
            span *= 0.8;
        }
        if span * sx.max(sy) < 12.0 * eps {
            continue;
        }
        let at = |t: f64| {
            let w = point(t);
            (
                (w.dot(f.v_ref()) / b).atan2(w.dot(f.u_ref()) / a),
                w.dot(f.axis()),
            )
        };
        let steps = 4000;
        let o = f.origin() - Point3::origin();
        let (ou, ov) = (o.dot(f.u_ref()), o.dot(f.v_ref()));
        let speed = |u: f64| (a * u.sin()).hypot(b * u.cos());
        let flow = |u: f64| a * b + ou * b * u.cos() + ov * a * u.sin();
        let (mut area, mut flux) = (0.0, 0.0);
        let (first, last) = (at(t0), at(t0 + span));
        let mut from = first;
        for j in 1..=steps {
            let to = at(t0 + span * f64::from(j) / f64::from(steps));
            let (h, m) = (
                0.5 * (from.1 + to.1) * (to.0 - from.0),
                0.5 * (from.0 + to.0),
            );
            area += h * speed(m);
            flux += h * flow(m);
            from = to;
        }
        area += first.1 * gauss(200, (u + LEFT, first.0), speed);
        flux += first.1 * gauss(200, (u + LEFT, first.0), flow);
        let long = if span > PI {
            "over half its turn"
        } else {
            "under"
        };
        let what = format!(
            "#{i} ({a},{b}) at {u:.2}, {sx:.2e} by {sy:.2e}, roll {roll:.2} lean {lean:.2e}, from {t0:.2} over {span:.2e}"
        );
        let lifted = Curve3::Ellipse(geom::Ellipse::new(
            Frame::new(
                Point3::origin() + v3::<Interval>(centre - Point3::origin()),
                v3(n),
                v3(x),
            ),
            Size::fixture(Interval::from_f64(sx)),
            Size::fixture(Interval::from_f64(sy)),
        ));
        match measure::<f64>((a, b), u, conic.clone(), (t0, t0 + span), (first, last)) {
            Ok((g, h)) => {
                *tally.entry(format!("{long}: measured")).or_default() += 1;
                worst.push(((g - area).abs() / eps, (h - flux).abs() / eps, what));
            }
            Err(e) => *tally.entry(format!("{long}: {e}")).or_default() += 1,
        }
        if let Ok((g, _)) = measure::<Interval>((a, b), u, lifted, (t0, t0 + span), (first, last)) {
            let miss = (area - g.hi()).max(g.lo() - area) / eps;
            *tally
                .entry(format!(
                    "interval measured, truth out by over 20 eps: {}",
                    miss > 20.0
                ))
                .or_default() += 1;
        }
    }
    for (k, n) in tally {
        println!("{n:6} {k}");
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!(
        "  over 20 eps: {}",
        worst.iter().filter(|w| w.0 > 20.0).count()
    );
    for w in worst.iter().take(3) {
        println!("  area off {:.2} eps, flux {:.2}: {}", w.0, w.1, w.2);
    }
}
