//! Confirmation probes for the bars (review of PR 10816, second fix pass).
use super::*;
use crate::test_support_fixtures as fx;
use geom_core::{Tol, Vec3};
type V = Vec3<f64>;
struct R(u64);
impl R {
    fn f(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64)
    }
    fn sign(&mut self) -> f64 {
        if self.f(0.0, 1.0) < 0.5 { 1.0 } else { -1.0 }
    }
}
fn hull(planes: &[(V, f64)]) -> f64 {
    let mut volume = 0.0;
    for (i, &(n, c)) in planes.iter().enumerate() {
        let aside = if n.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let u = n.cross(aside).normalize();
        let v = n.cross(u);
        let o = n * c;
        let mut face = vec![
            o + u * 9. + v * 9.,
            o - u * 9. + v * 9.,
            o - u * 9. - v * 9.,
            o + u * 9. - v * 9.,
        ];
        for (_, &(m, e)) in planes.iter().enumerate().filter(|&(j, _)| j != i) {
            let by = |q: V| e - m.dot(q);
            let mut kept = vec![];
            for k in 0..face.len() {
                let (q, r) = (face[k], face[(k + 1) % face.len()]);
                let (a, b) = (by(q), by(r));
                if a >= 0.0 {
                    kept.push(q);
                }
                if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
                    kept.push(q + (r - q) * (a / (a - b)));
                }
            }
            face = kept;
        }
        let mut twice = Vec3::new(0.0, 0.0, 0.0);
        for k in 1..face.len().max(1) - usize::from(!face.is_empty()) {
            twice = twice + (face[k] - face[0]).cross(face[k + 1] - face[0]);
        }
        volume += twice.dot(n).abs() / 2.0 * c / 3.0;
    }
    volume
}
fn wall(q: [V; 3], inside: V) -> (V, f64) {
    let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize();
    let c = n.dot(q[0]);
    if n.dot(inside) > c { (-n, -c) } else { (n, c) }
}
/// The upright prism's half-spaces over a convex profile, z in ±0.5.
fn upright(p: &[(f64, f64)]) -> Vec<(V, f64)> {
    let m = p.iter().fold((0.0, 0.0), |a, q| {
        (a.0 + q.0 / p.len() as f64, a.1 + q.1 / p.len() as f64)
    });
    let at = |q: (f64, f64), z| Vec3::new(q.0, q.1, z);
    let mut out: Vec<_> = (0..p.len())
        .map(|k| {
            let (a, b) = (p[k], p[(k + 1) % p.len()]);
            wall([at(a, -0.5), at(b, -0.5), at(a, 0.5)], at(m, 0.0))
        })
        .collect();
    let up = Vec3::new(0.0, 0.0, 1.0);
    out.extend([(up, 0.5), (-up, 0.5)]);
    out
}
#[test]
fn bars() {
    let var = |n: &str, or: f64| std::env::var(n).map_or(or, |s| s.parse::<f64>().unwrap());
    let (n, fam) = (var("RV_N", 1000.0) as usize, var("RV_FAM", 1.0) as usize);
    let mut r = R(var("RV_SEED", 1.0) as u64 * 7919 + fam as u64);
    let cubic = std::env::var("RV_CUBIC").is_ok();
    let poses: Vec<[f64; 16]> = (0..n)
        .map(|_| core::array::from_fn(|_| r.f(0.0, 1.0)))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                    && let Some(p) = poses.get(i)
                {
                    if std::env::var("RV_ONLY")
                        .is_ok_and(|o| o.split(',').all(|o| o.parse::<usize>() != Ok(i)))
                    {
                        continue;
                    }
                    if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        one(fam, i, p, cubic)
                    }))
                    .is_err()
                    {
                        println!("BAT f{fam}p{i} - - - - all: PANIC");
                    }
                }
            });
        }
    });
}
fn one(fam: usize, i: usize, p: &[f64; 16], cubic: bool) {
    let tol = Tol::witness();
    let z = Band::linear(tol).unwrap().zero();
    let l = |k: usize, a: f64, b: f64| a + (b - a) * p[k];
    let s = |k: usize| if p[k] < 0.5 { 1.0 } else { -1.0 };
    let at = |t: f64, r: f64| (r * t.cos(), r * t.sin());
    // The ridge: heading, root distance, height, which end is in band.
    let (mut th, root, high, flip) = (
        l(0, -3.1, 3.1),
        l(1, 25., 400.),
        l(2, 0.15, 0.97) * s(3),
        p[4] < 0.5,
    );
    let (sec, wid) = (l(5, -3.1, 3.1), l(6, 0.3, 2.7));
    // How far along itself the ridge passes the origin, and how far off.
    let (mut pass, mut off) = (l(7, 0.05, 1.5) * root, l(8, -60., 60.));
    let mut hole: Option<Vec<(f64, f64)>> = None;
    let (outline, convex): (Vec<(f64, f64)>, Vec<Vec<(f64, f64)>>) = match fam {
        // 1: a wedge's corner, as the lane's, with other heights and either end in band.
        1 => {
            let (a, w) = (l(9, -3.1, 3.1), l(10, 0.25, 2.9));
            let q = vec![(0.0, 0.0), at(a, 0.6), at(a + w, 0.6)];
            (q.clone(), vec![q])
        }
        // 2: a thin wall, crossed at any angle.
        2 => {
            let (a, w) = (l(9, -3.1, 3.1), l(10, 8., 120.) * z);
            let (u, v) = (at(a, 1.0), at(a + std::f64::consts::FRAC_PI_2, 1.0));
            let g = |x: f64, y: f64| (u.0 * x + v.0 * y, u.1 * x + v.1 * y);
            off *= 0.2;
            let q = vec![g(-0.5, 0.0), g(0.5, 0.0), g(0.5, w), g(-0.5, w)];
            (q.clone(), vec![q])
        }
        // 3: a notch, its two sides across the ridge's run. 4: a slot inside the face.
        // 5: a comb of two notches.
        _ => {
            th = s(9) * std::f64::consts::FRAC_PI_2 + l(10, -1.1, 1.1);
            pass = l(7, -0.1, 1.1) * root;
            off = 0.0;
            let w = l(11, 6., 160.) * z;
            // The side the notch opens on: far, or beside the ridge.
            let x = if p[12] < 0.5 {
                0.4
            } else {
                l(13, 2., 200.) * z
            };
            let gap = l(14, 6., 150.) * z;
            let (y0, y1) = (-0.5, 0.5);
            let slot = |a: f64, b: f64| vec![(-0.3, a), (x, a), (x, b), (-0.3, b)];
            match fam {
                3 => (
                    vec![
                        (-0.5, y0),
                        (x, y0),
                        (x, 0.0),
                        (-0.3, 0.0),
                        (-0.3, w),
                        (x, w),
                        (x, y1),
                        (-0.5, y1),
                    ],
                    vec![vec![(-0.5, y0), (x, y0), (x, y1), (-0.5, y1)], slot(0.0, w)],
                ),
                5 => (
                    vec![
                        (-0.5, y0),
                        (x, y0),
                        (x, 0.0),
                        (-0.3, 0.0),
                        (-0.3, w),
                        (x, w),
                        (x, w + gap),
                        (-0.3, w + gap),
                        (-0.3, 2. * w + gap),
                        (x, 2. * w + gap),
                        (x, y1),
                        (-0.5, y1),
                    ],
                    vec![
                        vec![(-0.5, y0), (x, y0), (x, y1), (-0.5, y1)],
                        slot(0.0, w),
                        slot(w + gap, 2. * w + gap),
                    ],
                ),
                _ => {
                    let q = vec![(-0.3, 0.0), (0.3, 0.0), (0.3, w), (-0.3, w)];
                    hole = Some(q.clone());
                    let o = vec![(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
                    (o.clone(), vec![o, q])
                }
            }
        }
    };
    let ahead = Vec3::new(th.cos(), th.sin(), 0.0);
    let left = Vec3::new(-th.sin(), th.cos(), 0.0);
    let up = Vec3::new(0.0, 0.0, 1.0);
    let e = (ahead - up * (high / root)).normalize();
    let aside = e.cross(left);
    let start = ahead * (-pass * z) - left * (off * z) + up * (0.5 + high * z);
    let bar = [(0.0, 0.0), at(sec, 0.2), at(sec + wid, 0.2)];
    // `flip`: the same solid built from its far end, mirrored in its section.
    let on = |(u, v): (f64, f64), t: f64| {
        if flip {
            start + left * v + aside * u + e * (0.31 - t)
        } else {
            start + left * u + aside * v + e * t
        }
    };
    let mut body = Body::<f64>::new();
    fx::prism_ops(
        &mut body,
        &bar,
        (0.0, 0.31),
        |u, v, t| Point3::origin() + on((u, v), t),
        fx::FaceGeometry::Certified,
        tol,
    );
    fx::describe_as_intersections(&mut body, tol);
    if cubic {
        state_as_cubics_of(&mut body, e, tol, 3);
    }
    let finish = |b| crate::finish(crate::Built::of(b), tol);
    let id = format!("f{fam}p{i} d{root:.0} s{pass:.0} o{off:.0} h{high:.2}");
    let Ok(x) = finish(body) else {
        println!("BAT {id} all: badbar");
        return;
    };
    let Ok(mut y) = finish(fx::prism_z::<f64>(&outline, -0.5, 0.5, tol).body) else {
        println!("BAT {id} all: badwedge");
        return;
    };
    if let Some(q) = hole {
        let c = finish(fx::prism_z::<f64>(&q, -0.7, 0.7, tol).body).unwrap();
        match crate::subtract(&y, &c, tol) {
            Ok(crate::BooleanResult::Body(g)) => y = g.body,
            o => {
                println!("BAT {id} all: badhole {:?}", o.err());
                return;
            }
        }
    }
    let m = |f: fn(&(f64, f64)) -> f64| bar.iter().map(f).sum::<f64>() / 3.0;
    let mid = (m(|q| q.0), m(|q| q.1));
    let mut ours: Vec<_> = (0..3)
        .map(|k| {
            let (a, b) = (bar[k], bar[(k + 1) % 3]);
            wall([on(a, 0.0), on(b, 0.0), on(a, 0.31)], on(mid, 0.15))
        })
        .collect();
    ours.extend([(-e, -e.dot(start)), (e, e.dot(start) + 0.31)]);
    let (mut vy, mut common) = (0.0, 0.0);
    for (k, c) in convex.iter().enumerate() {
        let sign = if k == 0 { 1.0 } else { -1.0 };
        let h = upright(c);
        vy += sign * hull(&h);
        common += sign * hull(&ours.iter().chain(&h).copied().collect::<Vec<_>>());
    }
    let vx = hull(&ours);
    if std::env::var("RV_ONLY").is_ok() {
        println!("OWED {id} {vx} {vy} {common}");
    }
    for (op, owed) in [
        ("A+B", vx + vy - common),
        ("A-B", vx - common),
        ("B-A", vy - common),
        ("A.B", common),
    ] {
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
            "A+B" => crate::union(&x, &y, tol),
            "A-B" => crate::subtract(&x, &y, tol),
            "B-A" => crate::subtract(&y, &x, tol),
            _ => crate::intersect(&x, &y, tol),
        }));
        let said = match got {
            Err(_) => "PANIC".to_owned(),
            Ok(Ok(got)) => {
                let v = got.body().map_or(0.0, |g| {
                    crate::mass_properties(&g.body, tol, crate::test_support::resolution(1e-6))
                        .ok()
                        .and_then(|m| m.met().ok().map(|m| m.volume))
                        .unwrap_or(f64::NAN)
                });
                if (v - owed).abs() < 4.0 * z + 1e-12 {
                    "right".into()
                } else {
                    format!("WRONG {v}, owed {owed}")
                }
            }
            Ok(Err(e)) => format!(
                "refused {}",
                format!("{e:?}").chars().take(300).collect::<String>()
            ),
        };
        println!("BAT {id} {op}: {said}");
    }
}
pub(super) fn state_as_cubics_of(a: &mut Body<f64>, e: Vec3<f64>, tol: Tol, many: usize) {
    let long: Vec<_> = a
        .edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let c = a.proven_edge(k).certified().unwrap();
            let (t0, t1) = c.params();
            let ch = c.carrier().eval(t1) - c.carrier().eval(t0);
            ch.norm() > 0.2 && ch.normalize().dot(e).abs() > 0.99999
        })
        .collect();
    assert_eq!(long.len(), many);
    for k in long {
        let c = a.proven_edge(k).certified().unwrap();
        let (t0, t1) = c.params();
        let (q0, q1) = (c.carrier().eval(t0), c.carrier().eval(t1));
        let (s1, s2) = crate::readback::edge_sides(a, k).unwrap().surfaces();
        let knots = geom_core::spline::KnotVector::clamped(vec![0., 0., 0., 0., 1., 1., 1., 1.], 3)
            .unwrap();
        let net = [0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0].map(|t| q0 + (q1 - q0) * t);
        let net = geom::NurbsCurve3::new(knots, net.to_vec(), vec![1.0; 4]).unwrap();
        a.set_edge_curve(
            k,
            geom_brep::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Intersection {
                    pair: geom_brep::SurfacePair::new(s1, s2),
                    selector: geom_brep::CurveSelector::Witness(q0 + (q1 - q0) * 0.5),
                },
                carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(net))),
                param_start: 0.0,
                param_end: 1.0,
            },
            tol,
        )
        .unwrap();
    }
}
