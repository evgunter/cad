//! Probe: `along_faces` against marched intersections, no kernel reading in the oracle.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::many_single_char_names,
    clippy::type_complexity
)]
use super::*;
use geom::{Curve3, Frame, NurbsCurve3, Radius, Surface};
use geom_core::Tol;
use geom_core::spline::KnotVector;
use std::sync::Arc;
use test_utils::fuzz::{self, Rng};
type P = Point3<f64>;
type V = Vec3<f64>;
type S = Surface<f64>;
fn tol() -> Tol {
    Tol::witness()
}
fn unit(r: &mut Rng) -> V {
    loop {
        let w = V::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        let n = w.norm();
        if n > 0.1 && n < 1.0 {
            return w / n;
        }
    }
}
fn perp(r: &mut Rng, n: V) -> V {
    n.cross(unit(r)).normalize()
}
/// A surface through `p` with unit normal ±n there, of a drawn kind and radius scale `s`.
fn surf(r: &mut Rng, p: P, n: V, s: f64) -> (&'static str, S) {
    let u = perp(r, n);
    let w = n.cross(u);
    let sgn = if r.below(2) == 0 { 1.0 } else { -1.0 };
    let n = n * sgn;
    let rad = |x| Radius::fixture(x, tol());
    match r.below(5) {
        0 => (
            "plane",
            Surface::Plane {
                frame: Frame::new(p, n, u),
            },
        ),
        1 => (
            "cyl",
            Surface::Cylinder {
                frame: Frame::new(p - n * s, u, n),
                radius: rad(s),
            },
        ),
        2 => (
            "sph",
            Surface::Sphere {
                frame: Frame::new(p - n * s, w, u),
                radius: rad(s),
            },
        ),
        3 => {
            // cone: half angle a, p at distance d from the apex along the ruling g=u; normal n = cos a * radial - sin a * axis.
            let a: f64 = r.range(0.2, 1.2);
            let axis = u * a.cos() - n * a.sin();
            let radial = u * a.sin() + n * a.cos();
            let d = s / a.sin().min(1.0);
            (
                "cone",
                Surface::Cone {
                    frame: Frame::new(p - u * d, axis, radial),
                    slope: geom::ConeSlope::fixture_half_angle(a),
                },
            )
        }
        _ => {
            // torus tube s, ring R; p at tube angle v.
            let big = s * r.range(1.3, 6.0);
            let v = r.range(-3.0, 3.0);
            let (sv, cv) = (v.sin(), v.cos());
            // n = cv*radial + sv*axis ; u tangent in meridian plane or not: meridian plane spanned by n,u.
            let radial = n * cv - u * sv;
            let axis = n * sv + u * cv;
            let c = p - n * s - radial * big;
            (
                "torus",
                Surface::Torus {
                    frame: Frame::new(c, axis, radial),
                    ring: geom::RingTorus::fixture(big, s, tol()),
                },
            )
        }
    }
}
fn f(s: &S, q: P) -> f64 {
    geom_brep::implicit_residual(s, q)
}
fn g(s: &S, q: P) -> V {
    geom_brep::implicit_gradient(s, q)
}
/// Least-norm Newton onto both.
fn onto(a: &S, b: &S, mut q: P) -> Option<P> {
    for _ in 0..60 {
        let (fa, fb, ga, gb) = (f(a, q), f(b, q), g(a, q), g(b, q));
        let (aa, ab, bb) = (ga.dot(ga), ga.dot(gb), gb.dot(gb));
        let det = aa * bb - ab * ab;
        if !(det.abs() > 1e-22) {
            return None;
        }
        let (x, y) = ((bb * fa - ab * fb) / det, (aa * fb - ab * fa) / det);
        let step = ga * x + gb * y;
        q = q - step;
        if step.norm() < 1e-15 * (1.0 + (q - P::origin()).norm()) {
            break;
        }
    }
    (f(a, q).abs() + f(b, q).abs() < 1e-12 * (1.0 + (q - P::origin()).norm())).then_some(q)
}
fn dir_at(a: &S, b: &S, q: P) -> V {
    g(a, q).cross(g(b, q)).normalize()
}
/// Composite cubic from `start` through marched points of step `h`.
fn carrier(
    a: &S,
    b: &S,
    start: P,
    from: P,
    way: V,
    h: f64,
    n: usize,
    bad: f64,
) -> Option<(Curve3<f64>, Vec<P>)> {
    let mut q = from;
    let mut d = way;
    let mut pts = vec![start];
    let mut tans = vec![way];
    for _ in 0..n {
        q = onto(a, b, q + d * h)?;
        let t = dir_at(a, b, q);
        d = if t.dot(d) < 0.0 { -t } else { t };
        pts.push(q);
        tans.push(d);
    }
    tans[0] = (way + V::new(bad, -bad, bad * 0.3));
    let mut ctl = vec![pts[0]];
    let mut knots = vec![0.0; 4];
    for i in 0..n {
        let len = (pts[i + 1] - pts[i]).norm() / 3.0;
        let l0 = if i == 0 && bad != 0.0 {
            len.min(tol().eps())
        } else {
            len
        };
        ctl.push(pts[i] + tans[i] * l0);
        ctl.push(pts[i + 1] - tans[i + 1] * len);
        ctl.push(pts[i + 1]);
        let k = (i + 1) as f64;
        if i + 1 < n {
            knots.extend([k; 3]);
        } else {
            knots.extend([k; 4]);
        }
    }
    let m = ctl.len();
    let kv = KnotVector::clamped(knots, 3).ok()?;
    Some((
        Curve3::Nurbs(Arc::new(NurbsCurve3::new(kv, ctl, vec![1.0; m]).ok()?)),
        pts,
    ))
}
fn read(a: &S, b: &S, c: &Curve3<f64>, p: P, toward: (f64, f64), l: f64) -> Option<Heading<f64>> {
    let l = geom_core::test_support::fixture_lever(l);
    super::along_faces([a, b], c, p, toward, (l, Band::linear(tol()).unwrap()))
        .ok()
        .flatten()
}

/// Claim 1 and 3, crossing arm.
#[test]
fn review_a_crossing_arm() {
    let (seed, eps) = (fuzz::seed(), tol().eps());
    let mut r = Rng::from_seed(seed);
    let n = 40_000 * fuzz::effort() as usize;
    let (mut got_n, mut across, mut within, mut worst, mut worst_lean) =
        (0, 0, 0, 0.0_f64, 0.0_f64);
    let mut bad = Vec::new();
    let mut astray = 0;
    let (mut bare, mut past) = (0, (0.0_f64, String::new()));
    for i in 0..n {
        let scale = if r.below(4) == 0 { 1e3 } else { 1.0 };
        let p0 = P::origin() + unit(&mut r) * scale;
        let n1 = unit(&mut r);
        let theta = r.log_uniform(1e-7, 1.57);
        let t = perp(&mut r, n1);
        let n2 = n1 * theta.cos() + t.cross(n1) * theta.sin();
        let s1 = r.log_uniform(1e-3, 10.0);
        let s2 = r.log_uniform(1e-3, 10.0);
        let (ka, a) = surf(&mut r, p0, n1, s1);
        let (kb, b) = surf(&mut r, p0, n2, s2);
        let (oa, ob) = (r.range(-1.0, 1.0) * eps, r.range(-1.0, 1.0) * eps);
        let off = if r.below(3) == 0 {
            r.log_uniform(1e-4, 1.0)
        } else {
            1.0
        };
        let across_dir = t.cross(n1);
        let p =
            p0 + n1 * (oa * off) + across_dir * ((ob * off - oa * off * theta.cos()) / theta.sin());
        let Some(q0) = onto(&a, &b, p) else { continue };
        let way = if r.below(2) == 0 { 1.0 } else { -1.0 };
        let d0 = dir_at(&a, &b, q0);
        let d0 = d0 * way;
        let rmin = s1.min(s2);
        let h =
            r.log_uniform(1e-3, 0.05) * rmin * if r.below(3) == 0 { 1.0 } else { theta.min(1.0) };
        let slope = if r.below(2) == 0 {
            0.0
        } else {
            r.range(-3.0, 3.0)
        };
        let steps = 1 + r.below(12);
        let Some((c, _)) = carrier(&a, &b, p, q0, d0, h, steps, slope) else {
            continue;
        };
        // What tier 3 certifies: the spline within the tolerance of both faces.
        let strays = (0..=40 * steps).any(|k| {
            let q = c.eval(k as f64 / 40.0);
            let e = |s: &S| f(s, q).abs() / g(s, q).norm();
            e(&a).max(e(&b)) > 1.5 * eps
        });
        if strays {
            astray += 1;
            continue;
        }
        let Some(got) = read(&a, &b, &c, p, (0.0, steps as f64), h * steps as f64) else {
            continue;
        };
        got_n += 1;
        match got.error.unwrap() {
            DirError::Across { turn, lean } => {
                across += 1;
                let e = (got.dir.get() - d0).norm();
                let round = 1e-15 * (1.0 + scale) / rmin / theta + 1e-14;
                worst = worst.max(e / (turn + round));
                if e > turn + 1e-15 {
                    bare += 1;
                    if e - turn > past.0 {
                        past = (
                            e - turn,
                            format!(
                                "{ka}/{kb} θ {theta:e} scale {scale} r {s1:e},{s2:e} err {e:e} turn {turn:e} edge {:e}",
                                h * steps as f64
                            ),
                        );
                    }
                }
                let l = [n1, n2].iter().map(|_| 0.0).fold(0.0, f64::max).max(
                    d0.dot(g(&a, p).normalize())
                        .abs()
                        .max(d0.dot(g(&b, p).normalize()).abs()),
                );
                worst_lean = worst_lean.max(l / (lean + round));
                if e > turn + round || l > lean + round {
                    bad.push(format!("#{i} {ka}/{kb} θ {theta:e} r {s1:e},{s2:e} scale {scale} err {e:e} turn {turn:e} lean {l:e}/{lean:e} round {round:e}"));
                }
            }
            DirError::Within { .. } => {
                within += 1;
            }
        }
    }
    println!("splines off their faces, left out: {astray}");
    println!("past the bound by rounding alone: {bare}, worst {past:?}");
    println!(
        "seed {seed:#x} eps {eps:e}: read {got_n}/{n}, across {across}, within {within}, worst/bound {worst:.3}, lean {worst_lean:.3}, bad {}",
        bad.len()
    );
    for b in bad.iter().take(12) {
        println!("  {b}");
    }
    assert!(bad.is_empty());
}

/// Claims 1–3, tangent arm: faces of one tangent plane, the point off by up to ε and the planes tilted by a drawn τ.
#[test]
fn review_a_tangent_arm() {
    let (seed, eps) = (fuzz::seed(), tol().eps());
    let mut r = Rng::from_seed(seed ^ 0x55);
    let n = 40_000 * fuzz::effort() as usize;
    let (mut asked, mut within, mut across, mut wrong, mut worst) = (0, 0, 0, 0, 0.0_f64);
    let mut bad = Vec::new();
    for i in 0..n {
        let scale = if r.below(4) == 0 { 100.0 } else { 1.0 };
        let p0 = P::origin() + unit(&mut r) * scale;
        let n1 = unit(&mut r);
        let (s1, s2) = (r.log_uniform(0.05, 20.0), r.log_uniform(0.05, 20.0));
        let tau = if r.below(2) == 0 {
            0.0
        } else {
            r.log_uniform(1e-3, 30.0) * eps
        };
        let t = perp(&mut r, n1);
        let n2 = (n1 + t.cross(n1) * tau).normalize();
        let lift = if r.below(2) == 0 {
            0.0
        } else {
            r.range(-1.0, 1.0) * eps
        };
        let (ka, a) = surf(&mut r, p0, n1, s1);
        let (kb, b) = surf(&mut r, p0 + n1 * lift, n2, s2);
        // second forms by finite use of the hessian
        let form = |s: &S, w: V| {
            let gr = g(s, p0);
            -w.dot(geom_brep::implicit_hessian(s, p0) * w) / gr.dot(n1)
        };
        let (e1, e2) = (t, n1.cross(t));
        let d = |w: V| form(&b, w) - form(&a, w);
        // null directions
        let mut nulls = Vec::new();
        let m = 720;
        for k in 0..m {
            let at = |k: f64| {
                let x = core::f64::consts::TAU * (k + 0.123) / m as f64;
                e1 * x.cos() + e2 * x.sin()
            };
            let (mut lo, mut hi) = (k as f64, k as f64 + 1.0);
            if d(at(lo)) * d(at(hi)) < 0.0 {
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if d(at(mid)) * d(at(lo)) <= 0.0 {
                        hi = mid
                    } else {
                        lo = mid
                    }
                }
                nulls.push(at(lo));
            }
        }
        if nulls.len() != 4 {
            continue;
        }
        let u = nulls[r.below(4)];
        let rmin = s1.min(s2);
        let h = r.log_uniform(3e-3, 0.05) * rmin;
        let lam = (0..180)
            .map(|k| {
                let x = k as f64 * 0.0349;
                d(e1 * x.cos() + e2 * x.sin())
            })
            .fold((0.0_f64, 0.0_f64), |(a, b), x| (a.max(x), b.max(-x)));
        let lam = lam.0.min(lam.1);
        if lam * h * h * 0.5 < 5.0 * eps {
            continue;
        }
        let Some(q1) = onto(&a, &b, p0 + u * h) else {
            continue;
        };
        if (q1 - p0).normalize().dot(u) < 0.9 {
            continue;
        }
        let steps = 1 + r.below(60);
        let d1 = {
            let x = dir_at(&a, &b, q1);
            if x.dot(u) < 0.0 { -x } else { x }
        };
        let Some((_, pts)) = carrier(&a, &b, q1, q1, d1, h, steps, 0.0) else {
            continue;
        };
        // polyline start p0 then the marched points; a cubic with a drawn bad slope at p0
        let mut all = vec![p0];
        all.extend(pts.iter().copied());
        let slope = if r.below(2) == 0 {
            0.0
        } else {
            r.range(-3.0, 3.0)
        };
        let nn = all.len();
        let tan = |k: usize| {
            if k == 0 {
                (u + e1 * slope).normalize()
            } else if k + 1 == nn {
                (all[k] - all[k - 1]).normalize()
            } else {
                let x = dir_at(&a, &b, all[k]);
                if x.dot(all[k] - all[k - 1]) < 0.0 {
                    -x
                } else {
                    x
                }
            }
        };
        let mut ctl = vec![all[0]];
        let mut knots = vec![0.0; 4];
        for k in 0..nn - 1 {
            let len = (all[k + 1] - all[k]).norm() / 3.0;
            // a bad first slope is held by a short first handle
            let l0 = if k == 0 && slope != 0.0 {
                len.min(eps)
            } else {
                len
            };
            ctl.push(all[k] + tan(k) * l0);
            ctl.push(all[k + 1] - tan(k + 1) * len);
            ctl.push(all[k + 1]);
            let kk = (k + 1) as f64;
            if k + 2 < nn {
                knots.extend([kk; 3])
            } else {
                knots.extend([kk; 4])
            }
        }
        let cnt = ctl.len();
        let c = Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(KnotVector::clamped(knots, 3).unwrap(), ctl, vec![1.0; cnt]).unwrap(),
        ));
        asked += 1;
        let long = geom_brep::edge_extent_inf(&c, 0.0, (nn - 1) as f64).length();
        let Some(got) = read(&a, &b, &c, p0, (0.0, (nn - 1) as f64), long) else {
            continue;
        };
        match got.error.unwrap() {
            DirError::Within { area, length } => {
                within += 1;
                let gd = got.dir.get();
                let off = (gd - u).norm();
                if off > 0.3 {
                    wrong += 1;
                    bad.push(format!("#{i} WRONG WAY {ka}/{kb} off {off:e} tau {tau:e} lift {lift:e} s {s1:e},{s2:e} h {h:e} steps {steps}"));
                    continue;
                }
                // the direction of the form itself
                if off > 1e-6 {
                    bad.push(format!(
                        "#{i} direction {off:e} {ka}/{kb} tau {tau:e} s {s1:e} {s2:e}"
                    ));
                }
                worst = worst.max(off);
                let _ = (area, length);
            }
            DirError::Across { turn, .. } => {
                across += 1;
                let td = dir_at(&a, &b, p0);
                let off = (got.dir.get() - td).norm().min((got.dir.get() + td).norm());
                if off > turn + 1e-9 {
                    bad.push(format!("#{i} ACROSS in near-tangent {ka}/{kb} tau {tau:e} off {off:e} turn {turn:e}"));
                }
            }
        }
    }
    println!(
        "seed {seed:#x} eps {eps:e}: asked {asked}, within {within}, across {across}, wrong way {wrong}, worst dir {worst:e}, bad {}",
        bad.len()
    );
    for b in bad.iter().take(12) {
        println!("  {b}");
    }
    assert!(bad.is_empty());
}

/// Recheck: two faces that cross at a small angle, or whose gap takes both signs, over a short edge.
#[test]
fn ra_short_edges_take_which_direction() {
    let eps = tol().eps();
    let (n1, p) = (V::unit_x(), P::new(1.0, 0.0, 0.0));
    let a = Surface::Cylinder {
        frame: Frame::new(P::origin(), V::unit_z(), V::unit_x()),
        radius: Radius::fixture(1.0, tol()),
    };
    let t = V::new(0.0, 0.6, 0.8);
    for (name, len, theta, r2) in [
        (
            "crossing planes",
            0.5e-1 * eps.sqrt(),
            1e-1 * eps.sqrt(),
            0.0,
        ),
        ("crossing planes", 1.0, 0.5 * eps, 0.0),
        ("saddle gap", 0.3 * eps.sqrt(), 0.0, 1.0),
        ("saddle gap", 100.0 * eps.sqrt(), 0.0, 1.0),
    ] {
        let n2 = n1 * theta.cos() + t.cross(n1) * theta.sin();
        let b = if r2 == 0.0 {
            Surface::Plane {
                frame: Frame::new(p, n2, t),
            }
        } else {
            Surface::Cylinder {
                frame: Frame::new(P::new(-1.0, 0.0, 0.0), V::unit_y(), V::unit_x()),
                radius: Radius::fixture(2.0, tol()),
            }
        };
        let d = t * len;
        let c = Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                vec![p, p + d],
                vec![1.0; 2],
            )
            .unwrap(),
        ));
        let l = geom_core::test_support::fixture_lever(len);
        let got = super::along_faces(
            [&a, &b],
            &c,
            p,
            (0.0, 1.0),
            (l, Band::linear(tol()).unwrap()),
        );
        println!(
            "[ra-short] {name} theta {theta:e} length {len:e}: {}",
            match got {
                Ok(None) => "Ok(None): the fitted slope stands, no error".to_string(),
                Ok(Some(h)) => format!("{:?} err {:?}", h.dir, h.error),
                Err(e) => format!("{e:?}"),
            }
        );
    }
}
