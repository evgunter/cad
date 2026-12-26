//! Review probe: `cross` on random splines whose span ends beside a knot,
//! against dense sampling. No curve here is a screw's.
#![allow(clippy::unwrap_used, clippy::panic, clippy::expect_used)]
use geom::{Curve3, NurbsCurve3, Surface};
use geom_brep::curve_face::{OnSpan, cross};
use geom_brep::curve_pair::Span;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Vec3};
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn to(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
}
#[test]
#[ignore = "review probe"]
fn ends_beside_knots() {
    let n: u64 = std::env::var("N").map_or(200_000, |x| x.parse().unwrap());
    let seed: u64 = std::env::var("SEED").map_or(1, |x| x.parse().unwrap());
    let z = 1e-9;
    let band = Band::new(z, 10.0 * z).unwrap();
    let mut r = Rng(seed * 7919 + 12345);
    for _ in 0..20 {
        r.f();
    }
    let (mut ok, mut refused, mut bad, mut ends_read) = (0, 0, 0, 0);
    for k in 0..n {
        let deg = 2 + (r.f() * 2.0) as usize;
        let mut knots = vec![0.0; deg + 1];
        let mut inner = vec![];
        for _ in 0..1 + (r.f() * 4.0) as usize {
            inner.push(r.to(0.05, 0.95));
        }
        inner.sort_by(f64::total_cmp);
        // Some interior knots stand very close together.
        if r.f() < 0.3 {
            let t = inner[0];
            inner.push(t + 10f64.powf(r.to(-9.0, -3.0)));
            inner.sort_by(f64::total_cmp);
        }
        for &t in &inner {
            let m = if r.f() < 0.25 { 2.min(deg - 1) } else { 1 };
            knots.extend(std::iter::repeat_n(t, m));
        }
        knots.extend(vec![1.0; deg + 1]);
        let c = knots.len() - deg - 1;
        let mut h = r.to(-1.0, 1.0);
        let slope = 10f64.powf(r.to(-3.0, 0.0));
        let rational = r.f() < 0.3;
        let ctl: Vec<_> = (0..c)
            .map(|i| {
                h += r.to(-0.4, 1.0) * slope;
                Point3::new(i as f64 / c as f64 * 2.0, 0.1 * r.f(), h)
            })
            .collect();
        let w = (0..c).map(|_| if rational { r.to(0.5, 2.0) } else { 1.0 }).collect();
        let kv = KnotVector::clamped(knots, deg).unwrap();
        let curve = Curve3::Nurbs(std::sync::Arc::new(NurbsCurve3::new(kv, ctl, w).unwrap()));
        let pick = |r: &mut Rng| {
            let t = inner[(r.f() * inner.len() as f64) as usize % inner.len()];
            t + 10f64.powf(r.to(-16.0, -4.0)) * if r.f() < 0.5 { 1.0 } else { -1.0 }
        };
        let (mut a, mut b) = (0.0, 1.0);
        match (r.f() * 3.0) as u32 {
            0 => a = pick(&mut r),
            1 => b = pick(&mut r),
            _ => {
                a = pick(&mut r);
                b = pick(&mut r);
            }
        }
        if b < a {
            std::mem::swap(&mut a, &mut b);
        }
        if b - a < 1e-3 {
            continue;
        }
        let at = if r.f() < 0.5 { a } else { b };
        let off = [0.0, 0.3, 0.9, 3.0, 12.0, 100.0][(r.f() * 6.0) as usize]
            * z
            * if r.f() < 0.5 { 1.0 } else { -1.0 };
        let p = curve.eval(at);
        // A plane, a cylinder and a sphere through a point `off` from the end.
        let kind = (r.f() * 3.0) as u32;
        let rad = r.to(0.8, 5.0);
        let tilt = Vec3::new(r.to(-0.3, 0.3), r.to(-0.3, 0.3), 1.0);
        let nrm = tilt * (1.0 / tilt.dot(tilt).sqrt());
        let side = nrm.cross(Vec3::new(0.0, 1.0, 0.0));
        let side = side * (1.0 / side.dot(side).sqrt());
        let foot = p + nrm * off;
        let (surface, f): (Surface<f64>, Box<dyn Fn(Point3<f64>) -> f64>) = match kind {
            0 => (
                Surface::Plane { frame: geom::Frame::new(foot, nrm, side) },
                Box::new(move |q| (q - foot).dot(nrm)),
            ),
            1 => {
                let o = foot + nrm * (-rad);
                (
                    Surface::Cylinder { frame: geom::Frame::new(o, side, nrm), radius: geom::Radius::fixture(rad, geom_core::Tol::witness()) },
                    Box::new(move |q| {
                        let d = q - o;
                        let d = d - side * d.dot(side);
                        d.dot(d).sqrt() - rad
                    }),
                )
            }
            _ => {
                let o = foot + nrm * (-rad);
                (
                    Surface::Sphere { frame: geom::Frame::new(o, side, nrm), radius: geom::Radius::fixture(rad, geom_core::Tol::witness()) },
                    Box::new(move |q| (q - o).dot(q - o).sqrt() - rad),
                )
            }
        };
        let Ok(found) = cross(&Span::new(&curve, (a, b)), &surface, band) else {
            refused += 1;
            continue;
        };
        ok += 1;
        let inside: Vec<f64> = (found.meetings.iter())
            .filter(|m| matches!(m.on_span, OnSpan::Inside))
            .map(|m| m.place.value())
            .collect();
        let ends = found.meetings.len() - inside.len();
        ends_read += usize::from(ends > 0);
        // Sides past the band, in order: every change is a crossing.
        const M: usize = 3000;
        let mut last: Option<(f64, bool)> = None;
        let mut changes = vec![];
        for i in 0..=M {
            let t = a + (b - a) * i as f64 / M as f64;
            let v = f(curve.eval(t));
            if v.abs() > 10.0 * z {
                if let Some((t0, s)) = last
                    && s != (v > 0.0)
                {
                    changes.push((t0, t));
                }
                last = Some((t, v > 0.0));
            }
        }
        // Each change holds an inside meeting, and each inside meeting is on
        // the surface; more than one change per sample is not looked for.
        let missed = changes.iter().any(|&(x, y)| !inside.iter().any(|t| *t >= x - 1e-9 && *t <= y + 1e-9));
        let stray = inside.iter().any(|&t| f(curve.eval(t)).abs() > z);
        let extra = inside.len() > changes.len()
            && inside.iter().any(|t| {
                !changes.iter().any(|&(x, y)| *t >= x - 1e-9 && *t <= y + 1e-9) && (*t - a).min(b - *t) > 2.0 / M as f64
            });
        // An end off the surface by more than the band's escalation is no meeting,
        // and one within its zero is one.
        let end_off = [f(curve.eval(a)), f(curve.eval(b))];
        let (must, may) = (
            end_off.iter().filter(|v| v.abs() < 0.99 * z).count(),
            end_off.iter().filter(|v| v.abs() <= 10.0 * z).count(),
        );
        if missed || stray || extra || ends > may || (ends + inside.len()) < must {
            bad += 1;
            if bad < 12 {
                println!("BAD {k} kind {kind} deg {deg} ({a:e},{b:e}) knots {inner:?} off {off:e}: missed {missed} stray {stray} extra {extra} ends {ends} [{must},{may}] inside {inside:?} changes {changes:?}");
            }
        }
    }
    println!("ok {ok} refused {refused} bad {bad} with an end met {ends_read}");
}
