//! Review probe: random coaxial and tilted cuts of balls, dishes and
//! spindles; every surviving analytic point must lie in a sphere/spindle
//! face's cover.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use geom::Surface;
use geom::cover::Site;
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use std::f64::consts::{FRAC_PI_2, TAU};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use topo::{Body, FaceContainment, FaceKey};
fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}
type R = test_utils::fuzz::Rng;
fn rev(p: Vec<((f64, f64), f64)>, t: Option<f64>) -> Option<Body<f64>> {
    let v = p
        .into_iter()
        .map(|((x, y), b)| (Point2::new(x, y), b))
        .collect();
    catch_unwind(AssertUnwindSafe(|| {
        sweep::test_support::try_revolved_about_y_at(
            v,
            t.map_or(Revolution::Full, Revolution::Partial),
            tol(),
        )
        .ok()
    }))
    .ok()
    .flatten()
}
fn rot(axis: Vec3<f64>, a: f64) -> RigidMotion<f64> {
    RigidMotion::rotation(UnitVec3::new(axis, "probe", band()).unwrap(), a).unwrap()
}
fn mv(b: &Body<f64>, m: &RigidMotion<f64>) -> Body<f64> {
    topo::transform_rigid(b, m).unwrap()
}
fn ap(m: &RigidMotion<f64>, p: Point3<f64>) -> Point3<f64> {
    (*m).transform_point(p)
}
/// an analytic tool: body + membership signed "depth" (positive inside)
struct Tool {
    body: Body<f64>,
    inside: Box<dyn Fn(Point3<f64>) -> f64>,
    tag: String,
}
// azimuth about y, matching the revolve's turning sense `sg`
fn az(p: Point3<f64>, sg: f64) -> f64 {
    (sg * p.z).atan2(p.x).rem_euclid(TAU)
}
fn sector(sg: f64, r0: f64, r1: f64, y0: f64, y1: f64, a0: f64, turn: f64) -> Option<Tool> {
    let prof = vec![
        ((r0, y0), 0.0),
        ((r1, y0), 0.0),
        ((r1, y1), 0.0),
        ((r0, y1), 0.0),
    ];
    let b = rev(prof, Some(turn))?;
    let b = mv(&b, &rot(Vec3::unit_y(), -sg * a0)); // rotation by -sg·a0 about y advances az by a0
    Some(Tool {
        body: b,
        tag: format!("sector r {r0:.3}..{r1:.3} y {y0:.4}..{y1:.4} a {a0:.3}+{turn:.3}"),
        inside: Box::new(move |p| {
            let rho = p.x.hypot(p.z);
            let d = (az(p, sg) - a0).rem_euclid(TAU);
            let da = if d < turn {
                d.min(turn - d)
            } else {
                -((d - turn).min(TAU - d))
            } * rho;
            (rho - r0).min(r1 - rho).min(p.y - y0).min(y1 - p.y).min(da)
        }),
    })
}
fn block(rng: &mut R, s: f64) -> Tool {
    let mut span = || {
        let a = rng.range(-1.3, 0.9);
        (a * s, (a + rng.log_uniform(0.05, 2.5)) * s)
    };
    let (x, y, z) = (span(), span(), span());
    let b = sweep::test_support::brick::<f64>(x, y, z, tol());
    let ax = Vec3::new(
        rng.range(-1., 1.),
        rng.range(-1., 1.),
        rng.range(-1., 1.) + 1e-3,
    );
    let ax = ax * (1.0 / ax.norm());
    let ang = match rng.below(3) {
        0 => 0.0,
        1 => rng.log_uniform(1e-3, 0.5),
        _ => rng.range(0.0, TAU),
    };
    let m = rot(ax, ang);
    let inv = rot(ax, -ang);
    Tool {
        body: mv(&b, &m),
        tag: format!("block {x:?} {y:?} {z:?} axis {ax:?} {ang:.4}"),
        inside: Box::new(move |p| {
            let q = ap(&inv, p);
            (q.x - x.0)
                .min(x.1 - q.x)
                .min(q.y - y.0)
                .min(y.1 - q.y)
                .min(q.z - z.0)
                .min(z.1 - q.z)
        }),
    }
}
/// a half space whose wall plane passes through the axis or through one pole
fn pole_block(rng: &mut R, s: f64) -> Tool {
    let b = sweep::test_support::brick::<f64>(
        (0.0, 3.0 * s),
        (-3.0 * s, 3.0 * s),
        (-3.0 * s, 3.0 * s),
        tol(),
    );
    let a = rng.range(0.0, TAU);
    let spin = rot(Vec3::unit_y(), a);
    let pole = if rng.below(2) == 0 { s } else { -s };
    let tilt = match rng.below(3) {
        0 => 0.0,
        1 => rng.log_uniform(1e-3, 0.3),
        _ => rng.range(-1.4, 1.4),
    };
    let miss = match rng.below(4) {
        0 => rng.log_uniform(1e-6, 1e-2) * s,
        1 => -rng.log_uniform(1e-6, 1e-2) * s,
        _ => 0.0,
    };
    let to = RigidMotion::translation(Vec3::new(0.0, pole, 0.0)).unwrap();
    let off = RigidMotion::translation(Vec3::new(miss, 0.0, 0.0)).unwrap();
    let back = RigidMotion::translation(Vec3::new(0.0, -pole, 0.0)).unwrap();
    let m = spin
        .compose(
            to.compose(rot(Vec3::unit_z(), tilt).compose(off).unwrap())
                .unwrap()
                .compose(back)
                .unwrap(),
        )
        .unwrap();
    let n = m.transform_point(Point3::new(1.0, 0.0, 0.0)) - m.transform_point(Point3::origin());
    let o = m.transform_point(Point3::origin());
    Tool {
        body: mv(&b, &m),
        tag: format!("wall spin {a:.4} pole {pole:.3e} tilt {tilt:.5} miss {miss:.3e}"),
        inside: Box::new(move |p| (p - o).dot(n)),
    }
}
fn curved(b: &Body<f64>) -> Vec<FaceKey> {
    b.faces()
        .map(|(k, _)| k)
        .filter(|&k| {
            matches!(
                b.face_surface(k),
                Ok(Surface::Sphere { .. } | Surface::Spindle { .. })
            )
        })
        .collect()
}
#[derive(Default, Debug)]
struct Tally {
    refused: usize,
    panicked: usize,
    bodies: usize,
    faces: usize,
    narrowed: usize,
    pts: usize,
    miss: usize,
    unattrib: usize,
    ringed: usize,
    multi: usize,
}
fn dirs() -> Vec<Vec3<f64>> {
    let mut o = vec![];
    for i in -1..=1 {
        for j in -1..=1 {
            for k in -1..=1 {
                let d = Vec3::new(i as f64, j as f64, k as f64);
                if d.norm() > 0. {
                    o.push(d * (1. / d.norm()))
                }
            }
        }
    }
    o
}
/// `pts`: (point in body frame, survives by margin)
fn check(
    what: &str,
    b: &Body<f64>,
    pts: &[Point3<f64>],
    m: &RigidMotion<f64>,
    scale: f64,
    t: &mut Tally,
) {
    let b = mv(b, m);
    let fs = curved(&b);
    t.bodies += 1;
    t.faces += fs.len();
    let covers: Vec<_> = fs
        .iter()
        .map(|&f| topo::face_cover(&b, f, band()).unwrap())
        .collect();
    for (&f, c) in fs.iter().zip(&covers) {
        let whole = b.face_surface(f).unwrap().cover().unwrap();
        if dirs()
            .iter()
            .any(|&d| whole.support(d) - c.support(d) > 1e-3 * scale)
        {
            t.narrowed += 1;
        }
        let r = b.get_face(f).unwrap().rings.len();
        if r > 0 {
            t.ringed += 1;
            if r > 1 {
                t.multi += 1;
            }
        }
    }
    let round = 1e-12 * scale.max(1.0) * 10.0;
    let out = |i: usize, p: Point3<f64>| {
        let near = covers[i].distance_range(&Site::Point(p)).0;
        let sup = dirs()
            .iter()
            .map(|&d| (p - Point3::origin()).dot(d) - covers[i].support(d))
            .fold(f64::MIN, f64::max);
        near.max(sup)
    };
    for &p in pts {
        let p = ap(m, p);
        t.pts += 1;
        let best = (0..fs.len())
            .map(|i| out(i, p))
            .fold(f64::INFINITY, f64::min);
        if best > round {
            t.miss += 1;
            if t.miss < 20 {
                println!("MISS union {best:e} at {p:?}: {what}");
            }
            continue;
        }
        let mut any = false;
        for (i, &f) in fs.iter().enumerate() {
            if matches!(topo::curved_face_containment(&b, f, p, band()), Ok(Some(a)) if a != FaceContainment::Out)
            {
                any = true;
                let o = out(i, p);
                if o > round {
                    t.miss += 1;
                    if t.miss < 20 {
                        println!("MISS face {o:e} at {p:?}: {what}");
                    }
                }
            }
        }
        if !any {
            t.unattrib += 1;
            if t.unattrib < 4 {
                println!("unattributed {p:?}: {what}");
            }
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let mode = a[1].as_str();
    let n: usize = a[2].parse().unwrap();
    let seed: u64 = a.get(3).map_or(1, |s| s.parse().unwrap());
    std::panic::set_hook(Box::new(|i| {
        if std::env::var("PH").is_ok() {
            eprintln!("{i}")
        }
    }));
    // calibrate turning sense
    let w = rev(
        vec![
            ((0.5, 0.0), 0.0),
            ((1.0, 0.0), 0.0),
            ((1.0, 1.0), 0.0),
            ((0.5, 1.0), 0.0),
        ],
        Some(1.0),
    )
    .unwrap();
    let sg = if w
        .vertices()
        .any(|(_, v)| w.get_point(v.point).unwrap().z > 0.1)
    {
        1.0
    } else {
        -1.0
    };
    let mut t = Tally::default();
    for case in 0..n {
        let mut rng = R::from_seed(seed.wrapping_mul(1_000_003).wrapping_add(case as u64 + 1));
        let s = if mode.contains("scale") {
            rng.log_uniform(1e-3, 1e3)
        } else {
            1.0
        };
        let near = || 0.0;
        let _ = near;
        let lat = |rng: &mut R| match rng.below(4) {
            0 => FRAC_PI_2 - rng.log_uniform(1e-4, 0.3),
            1 => -(FRAC_PI_2 - rng.log_uniform(1e-4, 0.3)),
            _ => rng.range(-1.3, 1.3),
        };
        // operand and parametrisation of its curved face
        let kind = if mode.contains("spindle") {
            1
        } else if mode.contains("dish") {
            2
        } else {
            0
        };
        let (op, eval, v0, v1, turn, tag): (
            Option<Body<f64>>,
            Box<dyn Fn(f64, f64) -> Point3<f64>>,
            f64,
            f64,
            f64,
            String,
        ) = match kind {
            0 => {
                let (mut lo, mut hi) = (
                    if rng.below(2) == 0 {
                        -FRAC_PI_2
                    } else {
                        lat(&mut rng)
                    },
                    if rng.below(2) == 0 {
                        FRAC_PI_2
                    } else {
                        lat(&mut rng)
                    },
                );
                if lo > hi {
                    std::mem::swap(&mut lo, &mut hi);
                }
                let mut p = vec![];
                let bl = ((hi - lo) / 4.0).tan();
                if lo > -FRAC_PI_2 {
                    p.push(((0.0, s * lo.sin()), 0.0));
                    p.push(((s * lo.cos(), s * lo.sin()), bl));
                } else {
                    p.push(((0.0, -s), bl));
                }
                if hi < FRAC_PI_2 {
                    p.push(((s * hi.cos(), s * hi.sin()), 0.0));
                    p.push(((0.0, s * hi.sin()), 0.0));
                } else {
                    p.push(((0.0, s), 0.0));
                }
                let turn = if rng.below(3) == 0 {
                    Some(rng.range(0.2, 6.1))
                } else {
                    None
                };
                (
                    rev(p, turn),
                    Box::new(move |u, v: f64| {
                        Point3::new(
                            s * v.cos() * u.cos(),
                            s * v.sin(),
                            sg * s * v.cos() * u.sin(),
                        )
                    }),
                    lo,
                    hi,
                    turn.unwrap_or(TAU),
                    format!("ball {lo:.6}..{hi:.6} turn {turn:?} s {s:.3e}"),
                )
            }
            _ => {
                // arc of bulge b between two profile points, revolved
                let (b, a0, a1, prof): (f64, (f64, f64), (f64, f64), Vec<((f64, f64), f64)>) =
                    if kind == 1 {
                        let b = rng.range(0.15, 1.9);
                        if (b - 1.0f64).abs() < 0.05 {
                            continue;
                        }
                        (
                            b,
                            (0.0, -1.0),
                            (0.0, 1.0),
                            vec![((0.0, -1.0), b), ((0.0, 1.0), 0.0)],
                        )
                    } else {
                        let b = -match rng.below(3) {
                            0 => (std::f64::consts::PI / 8.0).tan(),
                            1 => rng.range(0.15, 0.35),
                            _ => rng.range(0.5, 0.9),
                        };
                        (
                            b,
                            (0.8, 1.0),
                            (0.0, 0.2),
                            vec![
                                ((0.0, -1.0), 0.0),
                                ((2.0, -1.0), 0.0),
                                ((2.0, 1.0), 0.0),
                                ((0.8, 1.0), b),
                                ((0.0, 0.2), 0.0),
                            ],
                        )
                    };
                let turn = if rng.below(3) == 0 {
                    Some(rng.range(0.2, 6.1))
                } else {
                    None
                };
                // point on the arc at fraction f: centre from bulge
                let (dx, dy) = (a1.0 - a0.0, a1.1 - a0.1);
                let c = (
                    (a0.0 + a1.0) / 2.0 - dy * (1.0 - b * b) / (4.0 * b),
                    (a0.1 + a1.1) / 2.0 + dx * (1.0 - b * b) / (4.0 * b),
                );
                let sweep = 4.0 * b.atan();
                let st = (a0.1 - c.1).atan2(a0.0 - c.0);
                let r = (a0.0 - c.0).hypot(a0.1 - c.1);
                (
                    rev(
                        prof.into_iter()
                            .map(|((x, y), b)| ((x * s, y * s), b))
                            .collect(),
                        turn,
                    ),
                    Box::new(move |u: f64, f: f64| {
                        let th = st + sweep * f;
                        let (x, y) = ((c.0 + r * th.cos()) * s, (c.1 + r * th.sin()) * s);
                        Point3::new(x * u.cos(), y, sg * x * u.sin())
                    }),
                    0.0,
                    1.0,
                    turn.unwrap_or(TAU),
                    format!("arc b {b} turn {turn:?} s {s:.3e}"),
                )
            }
        };
        let Some(op) = op else {
            t.refused += 1;
            continue;
        };
        let k = rng.below(4);
        let mut body = op;
        let mut desc = tag.clone();
        let mut cuts: Vec<(bool, Tool)> = vec![];
        let mut ok = true;
        for _ in 0..k {
            let tool = if mode.contains("pole") && rng.below(4) > 0 {
                pole_block(&mut rng, s)
            } else if mode.contains("tilt") {
                block(&mut rng, s)
            } else {
                let mut y = [rng.range(-1.2, 1.2), rng.range(-1.2, 1.2)];
                if rng.below(3) == 0 {
                    y[0] = lat(&mut rng).sin();
                }
                y.sort_by(f64::total_cmp);
                if y[1] - y[0] < 1e-3 {
                    continue;
                }
                let r0 = if rng.below(2) == 0 {
                    0.0
                } else {
                    rng.range(0.01, 0.5)
                };
                let Some(x) = sector(
                    sg,
                    r0 * s,
                    2.5 * s,
                    y[0] * s,
                    y[1] * s,
                    rng.range(0.0, TAU),
                    rng.range(0.1, 6.1),
                ) else {
                    continue;
                };
                x
            };
            let sub = rng.below(3) > 0;
            desc = format!("{desc} {} {}", if sub { "-" } else { "^" }, tool.tag);
            let r = catch_unwind(AssertUnwindSafe(|| {
                let x = topo::finish(topo::Built::of(body.clone()), tol()).ok()?;
                let y = topo::finish(topo::Built::of(tool.body.clone()), tol()).ok()?;
                let r = if sub {
                    topo::subtract(&x, &y, tol())
                } else {
                    topo::intersect(&x, &y, tol())
                }
                .ok()?;
                Some(r.body()?.body.clone().into_body())
            }));
            match r {
                Ok(Some(b)) => {
                    body = b;
                    cuts.push((sub, tool));
                }
                Ok(None) => {
                    t.refused += 1;
                    ok = false;
                    break;
                }
                Err(_) => {
                    t.panicked += 1;
                    println!("PANIC case {case} {desc}");
                    ok = false;
                    break;
                }
            }
        }
        if !ok || curved(&body).is_empty() {
            continue;
        }
        let pts: Vec<_> = (0..250)
            .filter_map(|i| {
                let u = if turn == TAU {
                    rng.range(0.0, TAU)
                } else {
                    rng.range(1e-6, turn - 1e-6)
                };
                let v = match i % 5 {
                    0 => v1 - rng.log_uniform(1e-9, 1e-1) * (v1 - v0),
                    1 => v0 + rng.log_uniform(1e-9, 1e-1) * (v1 - v0),
                    _ => rng.range(v0, v1),
                };
                let p = eval(u, v);
                cuts.iter()
                    .all(|(sub, c)| {
                        let d = (c.inside)(p);
                        if *sub { d < -1e-7 * s } else { d > 1e-7 * s }
                    })
                    .then_some(p)
            })
            .collect();
        let m = if case % 2 == 0 {
            rot(Vec3::unit_y(), rng.range(0.0, TAU))
        } else {
            let ax = Vec3::new(rng.range(-1., 1.), rng.range(-1., 1.), 0.3);
            RigidMotion::translation(Vec3::new(1.0, -2.0, 0.5) * s)
                .unwrap()
                .compose(rot(ax * (1. / ax.norm()), rng.range(0.0, TAU)))
                .unwrap()
        };
        let r = catch_unwind(AssertUnwindSafe(|| {
            check(&format!("case {case}: {desc}"), &body, &pts, &m, s, &mut t)
        }));
        if r.is_err() {
            t.panicked += 1;
            println!("PANIC check case {case} {desc}");
        }
    }
    println!("{mode} n {n} seed {seed}: {t:?}");
}
