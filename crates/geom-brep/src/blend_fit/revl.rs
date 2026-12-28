//! probes
use super::*;
use crate::old_fit;
use geom_core::Real;
use std::collections::BTreeMap;
use std::time::Instant;

fn head(e: &str) -> String {
    e.split(|c: char| c == '{')
        .take(2)
        .map(|x| x.split(':').next().unwrap())
        .collect::<Vec<_>>()
        .join("/")
}

/// old kinds only
fn old_case(rng: &mut Rng, wild: bool, long: bool) -> Case {
    let z = Vec3::unit_z();
    let (s, c) = rng.range(0.0, 2.0 * PI).sin_cos();
    let out0 = Vec3::new(c, s, 0.0);
    let (body, at) = match rng.below(3) {
        0 => (Body::Plane(O, z), O),
        1 => (Body::Sphere(O, 1.0), O + out0),
        _ => (Body::Cylinder(O, z, 1.0), O + out0),
    };
    let (at, n) = body.foot(at);
    let b = rng.range(0.1, if wild { 0.95 } else { 0.6 });
    let side = any_square_to(n);
    let t = rng.range(0.0, 2.0 * PI);
    let side = side * t.cos() + n.cross(side) * t.sin();
    let tilt = rng.range(0.0, if wild { 0.42 } else { 0.25 } * PI);
    let along = n * tilt.cos() + side * tilt.sin();
    let out = any_square_to(along);
    let other = if rng.unit() < 0.7 {
        Body::Cylinder(at, along, b)
    } else {
        Body::Sphere(at + n * (b * rng.range(-0.5, 0.5)), b)
    };
    Case {
        form: [Ball, Chamfer][usize::from(long).max(rng.below(2))],
        bodies: [body, other],
        sides: [(); 2].map(|()| [Along, Against][rng.below(2)]),
        length: b * if long {
            rng.range(1.0, 2.0)
        } else {
            rng.range(0.03, if wild { 1.4 } else { 0.3 })
        },
        near: at + out * -b,
    }
}

#[test]
fn old_kinds_old_and_new() {
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let (mut to, mut tn) = (0.0, 0.0);
    let mut secs = (0usize, 0usize);
    for (label, wild, long, n) in [
        ("ord", false, false, 250),
        ("wild", true, false, 250),
        ("long", false, true, 120),
    ] {
        let mut rng = Rng::from_seed(0xC0DE + n as u64);
        for i in 0..n {
            let case = old_case(&mut rng, wild, long);
            let there = Oracle::residuals(&case, Oracle::settle(&case, case.near));
            if !there.iter().all(|f| f.abs() < 1e-9) {
                continue;
            }
            let (d, s) = case.described();
            let so = old_fit::SpineStretch {
                start: s.start,
                along: s.along,
                end: old_fit::StretchEnd::Closes,
            };
            let eps = case.length * 10f64.powf(rng.range(-6.0, -3.0));
            let t = Instant::now();
            let o = old_fit::fit_to(&d, &so, eps);
            let a = t.elapsed().as_secs_f64();
            let t = Instant::now();
            let w = fit_to(&d, &s, eps);
            let b = t.elapsed().as_secs_f64();
            let nm = |x: &str| x.to_string();
            let ks = match (&o, &w) {
                (Ok(f), Ok(g)) => {
                    to += a;
                    tn += b;
                    secs.0 += f.control().len();
                    secs.1 += g.control().len();
                    let same = f.control().len() == g.control().len()
                        && f.control()
                            .iter()
                            .zip(g.control())
                            .all(|(p, q)| p.same_bits(*q));
                    if b > 2.0 * a + 0.2 {
                        println!("SLOW {label} {i} {a:.2} {b:.2} {case:?}");
                    }
                    format!("{label} {:?} ok ok same={same}", case.form)
                }
                (Ok(_), Err(e)) => {
                    println!(
                        "REGRESS {label} {i} {case:?} {eps:e} -> {e:?} advance {}",
                        Oracle::of(case).least_advance()
                    );
                    format!("{label} {:?} ok -> {}", case.form, head(&format!("{e:?}")))
                }
                (Err(e), Ok(_)) => {
                    format!("{label} {:?} {} -> ok", case.form, head(&format!("{e:?}")))
                }
                (Err(e), Err(g)) => {
                    if b > 5.0 {
                        println!("SLOWREF {label} {i} {a:.1} {b:.1} {g:?} {case:?}");
                    }
                    format!(
                        "{label} {:?} {} -> {}",
                        case.form,
                        head(&format!("{e:?}")),
                        head(&format!("{g:?}"))
                    )
                }
            };
            *tally.entry(ks).or_default() += 1;
            if let Ok(g) = &w {
                let held = certifies(&d, g, eps).unwrap();
                let (worst, _) = Oracle::of(case).off(g, 3);
                if worst > held.hull_sup + 1e-13 {
                    println!("UNSOUND {case:?} {worst:e} {held:?}");
                }
            }
        }
    }
    for (k, v) in tally {
        println!("{v:5} {k}");
    }
    println!("time old {to:.2} new {tn:.2} points {secs:?}");
}

/// one foot each side, brute, by implicit forms of my own.
fn implicit(b: Body, x: Point3<f64>) -> f64 {
    match b {
        Body::Plane(o, n) => (x - o).dot(n),
        Body::Sphere(o, r) => (x - o).norm_squared() - r * r,
        Body::Cylinder(o, a, r) => {
            let q = x - o;
            q.norm_squared() - q.dot(a).powi(2) - r * r
        }
        Body::Cone(o, a, h, _) => {
            let q = x - o;
            let u = q.dot(a);
            if u < 0.0 {
                return 1.0;
            }
            (q.norm_squared() - u * u) - (u * h.tan()).powi(2)
        }
        Body::Ring(o, a, big, r) => {
            let q = x - o;
            let u = q.dot(a);
            let s = q.norm_squared() + big * big - r * r;
            s * s - 4.0 * big * big * (q.norm_squared() - u * u)
        }
    }
}
#[test]
fn one_foot_brute() {
    let mut rng = Rng::from_seed(77);
    let (mut told, mut near, mut not_told_but_one) = (0, 0, 0);
    for i in 0..60000 {
        let z = Vec3::unit_z();
        let (body, s) = if i % 3 == 0 {
            any_body(&mut rng)
        } else if i % 3 == 1 {
            // fat rings
            let major = 1.0 + rng.log_uniform(1e-5, 0.3);
            let (sn, c) = (PI + rng.range(-0.9, 0.9) * [1.0, 0.05][rng.below(2)]).sin_cos();
            (
                Body::Ring(O, z, major, 1.0),
                O + Vec3::unit_x() * (major + c) + z * sn,
            )
        } else {
            let half = rng.range(0.005, 1.56);
            (
                Body::Cone(O, z, half, 0.0),
                O + Vec3::unit_x() + z * (1.0 / half.tan()),
            )
        };
        let support = Support::of(0, &body.surface(), s, 0.0).unwrap();
        // the largest told
        let (mut lo, mut hi) = (0.0, 8.0);
        for _ in 0..40 {
            let m = 0.5 * (lo + hi);
            if support.has_one_foot_each_side(s, m) {
                lo = m
            } else {
                hi = m
            }
        }
        let d = if rng.unit() < 0.7 {
            lo * rng.range(0.98, 1.0)
        } else {
            lo * rng.unit()
        };
        if d <= 0.0 || !support.has_one_foot_each_side(s, d) {
            continue;
        }
        told += 1;
        if d > 0.98 * lo {
            near += 1;
        }
        let n = body.foot(s).1;
        let b = any_square_to(n);
        let t = rng.range(0.0, 2.0 * PI);
        let side = b * t.cos() + n.cross(b) * t.sin();
        let count = |d: f64| {
            [side, -side].map(|side| {
                let f = |k: u32| {
                    let (a, c) = (PI * ((f64::from(k) + 0.5) / 3000.0 - 0.5)).sin_cos();
                    implicit(body, s + (side * c + n * a) * d) > 0.0
                };
                (0..2999).filter(|&k| f(k) != f(k + 1)).count()
            })
        };
        let c = count(d);
        assert_eq!(c, [1, 1], "{body:?} {s:?} {d}");
        if count(lo * 1.3) == [1, 1] {
            not_told_but_one += 1;
        }
    }
    println!(
        "told {told}, within 2% of the limit {near}; still one a side at 1.3 of the limit {not_told_but_one}"
    );
}

/// checks the oracle's own band by the definition, by implicit forms: feet on nappe, one crossing a side.
fn lawful(case: &Case, t: f64) -> Result<(), String> {
    let o = Oracle::of(*case);
    let c = o.spine(t);
    let f = o.feet(t);
    let tan = Oracle::tangent(case, c);
    for k in 0..2 {
        let g = implicit(case.bodies[k], f[k]);
        if case.form == Ball {
            if let Body::Cone(a, ax, ..) = case.bodies[k] {
                if (f[k] - a).dot(ax) <= 0.0 {
                    return Err(format!("past apex {k}"));
                }
            }
        }
        let _ = g;
        if case.form == Chamfer {
            let n = case.bodies[k].foot(c).1;
            let b = tan.cross(n).normalize();
            for side in [b, -b] {
                let h = |j: u32| {
                    let (a, cs) = (PI * ((f64::from(j) + 0.5) / 2000.0 - 0.5)).sin_cos();
                    implicit(case.bodies[k], c + (side * cs + n * a) * case.length) > 0.0
                };
                let m = (0..1999).filter(|&j| h(j) != h(j + 1)).count();
                if m != 1 {
                    return Err(format!("{m} feet on {k}"));
                }
            }
        }
    }
    Ok(())
}
/// coarse fits, any bound that is finite is held against the oracle.
#[test]
fn coarse_bounds() {
    let mut rng = Rng::from_seed(4242);
    let (mut n, mut fin, mut bad) = (0, 0, 0);
    let mut big = 0;
    let mut maxr = 0.0f64;
    let mut why: BTreeMap<String, usize> = BTreeMap::new();
    let t0 = Instant::now();
    while t0.elapsed().as_secs() < 200 {
        let wild = rng.unit() < 0.6;
        let case = any_case(&mut rng, wild);
        let s0 = Oracle::settle(&case, case.near);
        if !Oracle::residuals(&case, s0).iter().all(|f| f.abs() < 1e-9) {
            continue;
        }
        let (d, st) = case.described();
        n += 1;
        let Ok(band) = Band::of(&d) else {
            continue;
        };
        let Ok(guide) = Guide::follow(&band, &st, 1e-6 * case.length) else {
            continue;
        };
        for m in [12u32, 20, 40, 80] {
            let params: Vec<f64> = (0..=m).map(|k| f64::from(k) / f64::from(m)).collect();
            let Ok(Ok(fit)) = guide.fit(&band, &params) else {
                continue;
            };
            // random damage
            let hurt = case.length * rng.log_uniform(1e-6, 3e-2);
            let way = any_within(&mut rng, 1.0);
            let fit = if rng.unit() < 0.5 {
                fit
            } else {
                fit.map_points(|p| p + way * hurt)
            };
            let Ok(r) = measure(&band, &fit) else {
                continue;
            };
            if let Some(l) = r.unproved {
                *why.entry(format!("{l:?}")).or_default() += 1;
                continue;
            }
            let b = r.certificate.hull_sup;
            if !b.is_finite() {
                continue;
            }
            fin += 1;
            if b > 0.02 * case.length {
                big += 1;
            }
            let (w, rows) = Oracle::of(case).off(&fit, 3);
            maxr = maxr.max(w / b);
            let law = [0.1, 0.4, 0.77]
                .iter()
                .find_map(|t| lawful(&case, *t).err());
            if w > b + 1e-12
                || (0..2).any(|k| rows[k] > r.certificate.feet_sup[k] + 1e-12)
                || law.is_some()
            {
                bad += 1;
                if bad < 6 {
                    println!(
                        "BAD {case:?} m={m} w={w:e} rows={rows:?} {law:?} {:?}",
                        r.certificate
                    );
                }
            }
            break;
        }
    }
    println!(
        "cases {n} certified {fin} (bound over 2% of length {big}) bad {bad} tightest {maxr} unproved {why:?}"
    );
}
/// growth: old and new
#[test]
fn growth_same() {
    use crate::{SurfaceSide, growth as g, old_growth as o};
    use geom_core::Band as TB;
    let mut rng = Rng::from_seed(99);
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let t0 = Instant::now();
    let (mut a, mut b) = (0.0, 0.0);
    let band = TB::linear(Tol::witness()).unwrap();
    let mut shown = 0;
    while t0.elapsed().as_secs() < 230 {
        let case = if rng.unit() < 0.3 {
            old_case(&mut rng, false, false)
        } else {
            any_case(&mut rng, false)
        };
        let e = Case {
            form: Chamfer,
            ..case
        };
        let s0 = Oracle::settle(&e, e.near);
        if !Oracle::residuals(&e, s0).iter().all(|f| f.abs() < 1e-12) {
            continue;
        }
        let su = case.bodies.map(|b| b.surface());
        let sides = case.sides.map(|s| {
            if s == Along {
                SurfaceSide::Outer
            } else {
                SurfaceSide::Inner
            }
        });
        let tan = Oracle::tangent(&e, s0);
        let ball = case.form == Ball;
        let ext = 6.0 * case.length;
        let x = Instant::now();
        let n = g::grow::<f64>(
            [&su[0], &su[1]],
            sides,
            g::Stretch {
                from: s0,
                toward: tan,
                to: None,
            },
            ext,
            (
                if ball { g::Grown::Ball } else { g::Grown::Flat },
                case.length,
            ),
            band,
        );
        a += x.elapsed().as_secs_f64();
        let x = Instant::now();
        let p = o::grow::<f64>(
            [&su[0], &su[1]],
            sides,
            o::Stretch {
                from: s0,
                toward: tan,
                to: None,
            },
            ext,
            (
                if ball { o::Grown::Ball } else { o::Grown::Flat },
                case.length,
            ),
            band,
        );
        b += x.elapsed().as_secs_f64();
        let (n, p) = (format!("{n:?}"), format!("{p:?}"));
        let same = n == p;
        let h = |x: &str| x.chars().take(22).collect::<String>();
        if h(&n) != h(&p) && shown < 4 {
            shown += 1;
            println!(
                "DIFF {case:?}\n new {} \n old {}",
                &n[..200.min(n.len())],
                &p[..200.min(p.len())]
            );
        }
        *t.entry(format!("{} | {} | bits same {same}", h(&p), h(&n)))
            .or_default() += 1;
    }
    for (k, v) in t {
        println!("{v:5} {k}");
    }
    println!("time new {a:.1} old {b:.1}");
}
#[test]
fn growth_how() {
    use crate::{SurfaceSide, growth as g, old_growth as o};
    use geom_core::{Band as TB, Bounds};
    let mut rng = Rng::from_seed(7);
    let t0 = Instant::now();
    let mut by: BTreeMap<String, (usize, f64, f64, f64, i64)> = BTreeMap::new();
    let band = TB::linear(Tol::witness()).unwrap();
    let mut i = 0;
    while t0.elapsed().as_secs() < 100 {
        i += 1;
        let case = if rng.unit() < 0.5 {
            old_case(&mut rng, false, false)
        } else {
            any_case(&mut rng, false)
        };
        let e = Case {
            form: Chamfer,
            ..case
        };
        let s0 = Oracle::settle(&e, e.near);
        if !Oracle::residuals(&e, s0).iter().all(|f| f.abs() < 1e-12) {
            continue;
        }
        let su = case.bodies.map(|b| b.surface());
        let sides = case.sides.map(|s| {
            if s == Along {
                SurfaceSide::Outer
            } else {
                SurfaceSide::Inner
            }
        });
        let tan = Oracle::tangent(&e, s0);
        let ball = case.form == Ball;
        let ext = 6.0 * case.length;
        let fnew = || {
            let x = Instant::now();
            let n = g::grow::<f64>(
                [&su[0], &su[1]],
                sides,
                g::Stretch {
                    from: s0,
                    toward: tan,
                    to: None,
                },
                ext,
                (
                    if ball { g::Grown::Ball } else { g::Grown::Flat },
                    case.length,
                ),
                band,
            );
            (n, x.elapsed().as_secs_f64())
        };
        let fold = || {
            let x = Instant::now();
            let n = o::grow::<f64>(
                [&su[0], &su[1]],
                sides,
                o::Stretch {
                    from: s0,
                    toward: tan,
                    to: None,
                },
                ext,
                (
                    if ball { o::Grown::Ball } else { o::Grown::Flat },
                    case.length,
                ),
                band,
            );
            (n, x.elapsed().as_secs_f64())
        };
        let ((n, a), (p, b)) = if i % 2 == 0 {
            let n = fnew();
            (n, fold())
        } else {
            let p = fold();
            (fnew(), p)
        };
        let (Ok(n), Ok(p)) = (n, p) else {
            continue;
        };
        let nm = |b: Body| format!("{b:?}").split('(').next().unwrap().to_string();
        let mut k = [nm(case.bodies[0]), nm(case.bodies[1])];
        k.sort();
        let (x, y) = (
            n.chord().least.ends().unwrap(),
            p.chord().least.ends().unwrap(),
        );
        let v = by.entry(format!("{:?} {k:?}", case.form)).or_default();
        v.0 += 1;
        v.1 += a;
        v.2 += b;
        v.3 =
            v.3.max((x.lo() - y.lo()).abs().max((x.hi() - y.hi()).abs()) / y.hi());
        v.4 += n.sections().len() as i64 - p.sections().len() as i64;
    }
    for (k, v) in by {
        println!(
            "{k:40} n={:3} new {:6.2}s old {:6.2}s rel {:.1e} sections diff {}",
            v.0, v.1, v.2, v.3, v.4
        );
    }
}
/// the setbacks refused: what did the growth say?
#[test]
fn noroom_truth() {
    use crate::{SurfaceSide, growth as g};
    use geom_core::Band as TB;
    let band = TB::linear(Tol::witness()).unwrap();
    let mut rng = Rng::from_seed(5);
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let mut shown = 0;
    let t0 = Instant::now();
    while t0.elapsed().as_secs() < 120 {
        let mut case = any_case(&mut rng, false);
        case.form = Chamfer;
        case.length *= rng.range(3.0, 14.0);
        let s0 = Oracle::settle(&case, case.near);
        if !Oracle::residuals(&case, s0).iter().all(|f| f.abs() < 1e-12) {
            continue;
        }
        let (d, st) = case.described();
        let eps = 1e-4 * case.length;
        let r = fit_to(&d, &st, eps);
        let Err(e) = r else {
            continue;
        };
        let su = case.bodies.map(|b| b.surface());
        let sides = case.sides.map(|s| {
            if s == Along {
                SurfaceSide::Outer
            } else {
                SurfaceSide::Inner
            }
        });
        let n = g::grow::<f64>(
            [&su[0], &su[1]],
            sides,
            g::Stretch {
                from: s0,
                toward: Oracle::tangent(&case, s0),
                to: None,
            },
            case.length,
            (g::Grown::Flat, case.length),
            band,
        );
        let gw = match &n {
            Ok(n) => {
                use geom_core::Bounds;
                if n.fold().least.ends().unwrap().lo() > 0.0 {
                    "grows, unfolded"
                } else {
                    "grows, folds"
                }
            }
            Err(g::GrowthRefusal::Stops(_)) => "stops",
            Err(g::GrowthRefusal::Undecided { .. }) => "undecided",
            Err(_) => "other",
        };
        if gw == "grows, unfolded" && shown < 6 {
            shown += 1;
            println!("{case:?}\n   -> {e}");
        }
        *t.entry(format!("{} | growth {gw}", head(&format!("{e:?}"))))
            .or_default() += 1;
    }
    for (k, v) in t {
        println!("{v:5} {k}");
    }
}
/// cone past apex message
#[test]
fn apex_message() {
    let z = Vec3::unit_z();
    let r = 1e-3;
    let half = 30f64.to_radians();
    for bore in [1.84e-3, 1.5e-3, 1.1e-3] {
        let off = bore - r;
        let down = (off * half.cos() - r) / half.sin();
        let case = Case {
            form: Ball,
            bodies: [Body::Cone(O, -z, half, 0.02), Body::Cylinder(O, z, bore)],
            sides: [Along, Against],
            length: r,
            near: Point3::new(off, 0.0, -down),
        };
        println!("bore {bore}: {}", case.fitted(1e-7).unwrap_err());
    }
    // the ball past the apex over only a part of the spine: a bore off the cone's axis
    for ecc in [0.1e-3, 0.2e-3, 0.3e-3, 0.4e-3] {
        for from in [1.0, -1.0] {
            let bore = 1.95e-3;
            let off = bore - r;
            let x = ecc + from * off;
            let down = (x.abs() * half.cos() - r) / half.sin();
            let case = Case {
                form: Ball,
                bodies: [
                    Body::Cone(O, -z, half, 0.02),
                    Body::Cylinder(O + Vec3::unit_x() * ecc, z, bore),
                ],
                sides: [Along, Against],
                length: r,
                near: Point3::new(x, 0.0, -down),
            };
            println!(
                "ecc {ecc} from {from}: {:?}",
                case.fitted(1e-7).map(|x| x.1).map_err(|e| e.to_string())
            );
        }
    }
}
/// mutant 1: a flat cone, a curve held still, a guess at 1/|q| a tenth short.
#[test]
fn m1_held_normals_in_sigma() {
    let a = 88f64.to_radians();
    let (s, c) = (a.sin(), a.cos());
    let e = 0.1;
    let at = Point3::new(1.0, 0.0, (1.0 - e) * c / s);
    let f1 = e * c;
    let held = Vec3::new((1.0 - e) * c, 0.0, -s).normalize();
    let m = Vec3::new(-held.z, 0.0, held.x);
    let mut worst = 0.0f64;
    for sg in [1.0, -1.0] {
        let cone = Body::Cone(O, Vec3::unit_z(), a, 0.0);
        let plane = Body::Plane(at - m * (sg * f1), m);
        let d = BlendDescription {
            form: Chamfer,
            supports: [cone, plane].map(|b| BlendSupport {
                surface: b.surface(),
                side: Along,
            }),
            length: 1.0,
            witness: at,
        };
        let band = Band::of(&d).unwrap();
        let knots = cubic();
        let ch = |c: usize| {
            PatchSpans::along_u(
                &knots,
                &[Interval::point(at.to_array()[c]); 6],
                &[],
                &[0.0, 1.0],
            )
        };
        let g = greville(&knots);
        let far = Point3::new(1.0 / (1.0 - e), 0.0, 0.0);
        let spine = Spine::along(
            &band,
            &Track {
                channels: [0, 1, 2].map(ch),
                from: O,
                points: vec![far; 6],
                through: &|v| spline_through(&knots, &g, v),
            },
        );
        let cell = spine.cell(&band, 1, Interval::point(0.0)).unwrap();
        let eta = certified_hi(cell.eta);
        // in the plane of x and z the cone is a line: n·y=-f1, m·y=-sg f1
        let n = Vec3::new(c, 0.0, -s);
        assert!(
            (cone.distance(at) - f1).abs() < 1e-14,
            "{}",
            cone.distance(at)
        );
        let det = n.x * m.z - n.z * m.x;
        let (r1, r2) = (-f1, -sg * f1);
        let y = Vec3::new(
            (r1 * m.z - n.z * r2) / det,
            0.0,
            (n.x * r2 - m.x * r1) / det,
        );
        assert!(cone.distance(at + y).abs() < 1e-13 && plane.distance(at + y).abs() < 1e-13);
        println!(
            "away {:.9e} eta {:.9e} ratio {}",
            y.norm(),
            eta,
            y.norm() / eta
        );
        worst = worst.max(y.norm() / eta);
    }
    assert!(worst <= 1.0, "SPINE BOUND BROKEN {worst}");
}
/// mutant 3: worst per cell.
#[test]
fn m3_skew() {
    let mut rng = Rng::from_seed(31);
    let mut best = (0.0f64, String::new());
    let t0 = Instant::now();
    let (mut n, mut c) = (0, 0);
    while t0.elapsed().as_secs() < 100 {
        n += 1;
        let tilt = rng.range(0.4, 1.2);
        let dl = rng.range(0.4, 1.4);
        let case = Case {
            form: Chamfer,
            bodies: [
                Body::Cylinder(O, Vec3::unit_z(), 1.0),
                Body::Plane(O, Vec3::new(f64::sin(tilt), 0.0, f64::cos(tilt))),
            ],
            sides: [[Along, Against][rng.below(2)], Along],
            length: dl,
            near: Point3::new(0.0, 1.0, 0.0),
        };
        let oracle = Oracle::of(case);
        let by = dl * 1e-4;
        let v: [[f64; 3]; 2] = [0, 1].map(|_| [0; 3].map(|_| rng.range(-1.0, 1.0)));
        let v1t = rng.unit() < 0.7;
        let fit = closed_chamfer(160, |t| {
            let u = t / (2.0 * PI);
            let c = oracle.spine(u);
            let al = Oracle::tangent(&case, c);
            let f = oracle.feet(u);
            [0, 1].map(|k| {
                let arm = (f[k] - c).normalize();
                let b = al.cross(arm);
                let t = if v1t && k == 1 { -v[0][2] } else { v[k][2] };
                f[k] + (arm * v[k][0] + b * v[k][1] + al * t) * by
            })
        });
        let Ok(r) = measure(&Band::of(&case.described().0).unwrap(), &fit) else {
            continue;
        };
        for (su, &(a, b)) in r.cells.iter().enumerate().step_by(7) {
            let bd = r.bounds[su];
            if !bd.is_finite() {
                continue;
            }
            c += 1;
            let u = 0.5 * (a + b);
            for k in 0..1 {
                let p = fit.eval(u, 0.0);
                // nearest on the foot curve
                let f = |t: f64| oracle.feet(t)[k].distance(p);
                let mut best_t = u;
                let mut st = 1.0 / 160.0;
                let mut fb = f(u);
                while st > 1e-9 {
                    let q = [best_t - st, best_t + st]
                        .map(|x| (f(x), x))
                        .into_iter()
                        .find(|q| q.0 < fb);
                    match q {
                        Some(q) => {
                            fb = q.0;
                            best_t = q.1
                        }
                        None => st *= 0.5,
                    }
                }
                let ratio = fb / bd;
                if ratio > best.0 {
                    best = (
                        ratio,
                        format!(
                            "tilt {tilt} d {dl} cell {su} {v:?} {v1t} dist {fb:e} bound {bd:e}"
                        ),
                    );
                }
            }
        }
    }
    println!("tries {n} cells {c} worst {best:?}");
    assert!(best.0 <= 1.0, "FOOT BOUND BROKEN");
}
/// mutant 1, searched: a curve held still by a cone or ring and any other.
#[test]
fn s1_scan() {
    let mut rng = Rng::from_seed(12);
    let mut worst = (0.0f64, String::new());
    let mut n = 0;
    for _ in 0..60000 {
        let e = rng.log_uniform(1e-3, 0.2) * [1.0, -1.0][rng.below(2)];
        let (body, at) = if rng.unit() < 0.6 {
            let a = rng.range(0.05, 1.565);
            (
                Body::Cone(O, Vec3::unit_z(), a, 0.0),
                Point3::new(1.0, 0.0, 1.0 / a.tan()),
            )
        } else {
            let mj = rng.log_uniform(1.05, 8.0);
            let t = rng.range(0.0, 2.0 * PI);
            (
                Body::Ring(O, Vec3::unit_z(), mj, 1.0),
                Point3::new(mj + t.cos(), 0.0, t.sin()),
            )
        };
        let sg = [1.0, -1.0][rng.below(2)];
        let wit = at;
        let nb = body.foot(at).1;
        let at = at + nb * (e.abs() * sg * rng.unit());
        let nb = body.foot(at).1;
        let th = rng.range(0.2, 2.9);
        let perp = Vec3::new(-nb.z, 0.0, nb.x);
        let m = nb * th.cos() + perp * th.sin();
        let m = if rng.unit() < 0.3 {
            (m + Vec3::unit_y() * rng.range(-0.5, 0.5)).normalize()
        } else {
            m
        };
        let plane = Body::Plane(at + m * (e.abs() * rng.range(-1.0, 1.0) * 0.3), m);
        let d = BlendDescription {
            form: Chamfer,
            supports: [body, plane].map(|b| BlendSupport {
                surface: b.surface(),
                side: Along,
            }),
            length: 4.0,
            witness: wit,
        };
        let Ok(band) = Band::of(&d) else { continue };
        let knots = cubic();
        let g = greville(&knots);
        let ax = (at.x * at.x + at.y * at.y).sqrt();
        let far = Point3::new(ax / (1.0 + e), 0.0, at.z);
        let ch = |c: usize| {
            PatchSpans::along_u(
                &knots,
                &[Interval::point(at.to_array()[c]); 6],
                &[],
                &[0.0, 1.0],
            )
        };
        let spine = Spine::along(
            &band,
            &Track {
                channels: [0, 1, 2].map(ch),
                from: O,
                points: vec![far; 6],
                through: &|v| spline_through(&knots, &g, v),
            },
        );
        let Some(cell) = spine.cell(&band, 1, Interval::point(0.0)) else {
            continue;
        };
        n += 1;
        let held = [0, 1].map(|i| held_normal(&spine.levels[i].normal, 1, 0.5).normalize());
        let case = Case {
            form: Chamfer,
            bodies: [body, plane],
            sides: [Along; 2],
            length: 4.0,
            near: at,
        };
        let s = in_the_plane_of(&case, at, held);
        let r = at.distance(s) / certified_hi(cell.eta);
        if r > worst.0 {
            let y = s - at;
            let res = Oracle::residuals(&case, s);
            let held_off = [held[0].cross(held[1]).normalize().dot(y)];
            worst = (
                r,
                format!(
                    "e {e} {body:?} at {at:?} m {m:?} s {s:?} res at s {res:?} dist {:e} eta {:e} true f {:?} miss {:?} off-plane {held_off:?}",
                    at.distance(s),
                    certified_hi(cell.eta),
                    Oracle::residuals(&case, at),
                    [spine.levels[0].miss(1), spine.levels[1].miss(1)]
                ),
            );
        }
    }
    println!("SCAN read {n} worst {worst:?}");
    assert!(worst.0 <= 1.0 + 1e-9);
}
#[test]
fn folds_refused() {
    let mut rng = Rng::from_seed(2024);
    let t0 = Instant::now();
    let mut t: BTreeMap<String, (usize, f64, f64)> = BTreeMap::new();
    let mut shown = 0;
    while t0.elapsed().as_secs() < 230 {
        let mut case = if rng.unit() < 0.5 {
            old_case(&mut rng, false, true)
        } else {
            any_case(&mut rng, false)
        };
        case.form = Chamfer;
        if case.length < 0.3 {
            case.length *= rng.range(1.0, 9.0);
        }
        let s0 = Oracle::settle(&case, case.near);
        if !Oracle::residuals(&case, s0).iter().all(|f| f.abs() < 1e-12) {
            continue;
        }
        let eps = case.length * 10f64.powf(rng.range(-6.0, -3.0));
        let x = Instant::now();
        let r = case.fitted(eps);
        let dt = x.elapsed().as_secs_f64();
        let adv = Oracle::of(case).least_advance();
        let k = match &r {
            Ok(_) => "ok".to_string(),
            Err(e) => head(&format!("{e:?}")),
        };
        let a = if adv > 0.05 {
            "no fold"
        } else if adv > 0.0 {
            "nearly"
        } else {
            "folds"
        };
        if r.is_err() && k != "Description(NoRoom / support" && (adv > 0.0 || shown < 5) {
            shown += 1;
            println!(
                "{k} adv {adv:.3} eps/d {:.1e} {dt:.1}s {} {case:?}",
                eps / case.length,
                r.as_ref().unwrap_err()
            );
        }
        let v = t.entry(format!("{a:8} {k}")).or_default();
        v.0 += 1;
        v.1 += dt;
        v.2 = v.2.max(dt);
    }
    for (k, v) in t {
        println!(
            "{:5} {k} mean {:.2}s most {:.2}s",
            v.0,
            v.1 / v.0 as f64,
            v.2
        );
    }
}
/// Rings with R close to r, near the waist, and balls in the hole.
#[test]
fn tight_rings() {
    let mut rng = Rng::from_seed(88);
    let t0 = Instant::now();
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let mut bad = 0;
    while t0.elapsed().as_secs() < 120 {
        let major = 1.0 + rng.log_uniform(1e-3, 0.5);
        let hole = major - 1.0;
        let ring = Body::Ring(O, Vec3::unit_z(), major, 1.0);
        let lean = leaning(rng.range(0.0, 20.0));
        let side = [(); 2].map(|()| [Along, Against][rng.below(2)]);
        // the waist's circle cut by a floor, or a bore round the axis off it
        let (o, near) = if rng.unit() < 0.5 {
            (
                Body::Plane(O + Vec3::unit_z() * (hole * rng.range(-1.0, 1.0)), lean),
                Point3::new(hole, 0.0, 0.0),
            )
        } else {
            let rr = hole * rng.range(1.05, 2.0);
            (
                Body::Cylinder(
                    O + Vec3::unit_x() * (hole * rng.range(0.0, 0.3)),
                    leaning(rng.range(0.0, 8.0)),
                    rr,
                ),
                Point3::new(rr, 0.0, 0.3 * hole.sqrt()),
            )
        };
        let case = Case {
            form: [Ball, Chamfer][rng.below(2)],
            bodies: [ring, o],
            sides: side,
            length: hole * rng.log_uniform(0.02, 3.0),
            near,
        };
        let s0 = Oracle::settle(&case, near);
        if !(Oracle::residuals(&case, s0).iter().all(|f| f.abs() < 1e-12)) {
            continue;
        }
        let eps = case.length * rng.log_uniform(1e-5, 1e-1);
        match case.fitted(eps) {
            Ok((f, h)) => {
                let (w, _) = Oracle::of(case).off(&f, 3);
                let l = [0.1, 0.6].iter().find_map(|x| lawful(&case, *x).err());
                if w > h.hull_sup + 1e-12 || l.is_some() {
                    bad += 1;
                    println!("BAD {case:?} {w} {h:?} {l:?}");
                }
                *t.entry(format!("{:?} ok", case.form)).or_default() += 1;
            }
            Err(e) => {
                *t.entry(format!("{:?} {}", case.form, head(&format!("{e:?}"))))
                    .or_default() += 1;
            }
        }
    }
    println!("bad {bad} {t:#?}");
}
/// a lens between two rings: the mirror edge exactly as far from both feet.
#[test]
fn mirror_tie() {
    for (r, up) in [(0.3, 0.2), (0.3, 0.15)] {
        let w = f64::sqrt(r * r - up * up); // sections: circles at (1, ±up), radius r, crossing at 1±w
        // feet at the lens's middles: (1, r-up)
        let d = f64::hypot(w, r - up);
        for f in [0.9, 0.9999, 1.0 - 1e-9, 1.0, 1.0 + 1e-9, 1.0001, 1.1, 1.3] {
            let z = Vec3::unit_z();
            let case = Case {
                form: Chamfer,
                bodies: [
                    Body::Ring(O + z * up, z, 1.0, r),
                    Body::Ring(O - z * up, z, 1.0, r),
                ],
                sides: [Against, Against],
                length: d * f,
                near: Point3::new(1.0 + w, 0.0, 0.0),
            };
            for eps in [1e-6, 1e-9] {
                let x = Instant::now();
                let g = case.fitted(eps);
                println!(
                    "lens up {up} f {f} eps {eps:e}: {} {:.1}s",
                    match &g {
                        Ok((q, h)) => format!("ok {} {:e}", q.control().len(), h.hull_sup),
                        Err(e) => e.to_string(),
                    },
                    x.elapsed().as_secs_f64()
                );
            }
        }
    }
}
fn diag(name: &str, case: Case, eps: f64) {
    use crate::{SurfaceSide, growth as g};
    use geom_core::{Band as TB, Bounds};
    let band0 = TB::linear(Tol::witness()).unwrap();
    let r = case.fitted(eps).map(|x| x.1).map_err(|e| format!("{e:?}"));
    println!(
        "== {name}: {}",
        match &r {
            Ok(h) => format!("ok {:e}", h.hull_sup),
            Err(e) => e.clone(),
        }
    );
    let (d, st) = case.described();
    let band = Band::of(&d).unwrap();
    let guide = Guide::follow(&band, &st, eps).unwrap();
    let ff: Vec<(f64, String)> = (0..4096)
        .filter_map(|k| {
            let u = f64::from(k) / 4096.0;
            band.has_feet(guide.at(u).0)
                .err()
                .map(|e| (u, format!("{e:?}")))
        })
        .collect();
    println!(
        "   has_feet fails at {} of 4096 places, first {:?}",
        ff.len(),
        ff.first()
    );
    for m in [64u32, 512, 2048] {
        let params: Vec<f64> = (0..=m).map(|k| f64::from(k) / f64::from(m)).collect();
        match guide.fit(&band, &params) {
            Ok(Ok(f)) => match measure(&band, &f) {
                Ok(r) => {
                    let bad: Vec<_> = r
                        .cells
                        .iter()
                        .zip(&r.bounds)
                        .filter(|(_, b)| !b.is_finite())
                        .map(|(c, _)| c.0)
                        .collect();
                    println!(
                        "   m={m} unproved {:?} infinite cells {} at {:?}",
                        r.unproved,
                        bad.len(),
                        &bad[..bad.len().min(4)]
                    );
                }
                Err(e) => println!("   m={m} {e:?}"),
            },
            x => println!("   m={m} fit {:?}", x.is_ok()),
        }
    }
    let su = case.bodies.map(|b| b.surface());
    let sides = case.sides.map(|s| {
        if s == Along {
            SurfaceSide::Outer
        } else {
            SurfaceSide::Inner
        }
    });
    let e = Case {
        form: Chamfer,
        ..case
    };
    let s0 = Oracle::settle(&e, e.near);
    let n = g::grow::<f64>(
        [&su[0], &su[1]],
        sides,
        g::Stretch {
            from: s0,
            toward: Oracle::tangent(&e, s0),
            to: None,
        },
        case.length * 4.0,
        (
            if case.form == Ball {
                g::Grown::Ball
            } else {
                g::Grown::Flat
            },
            case.length,
        ),
        band0,
    );
    println!(
        "   growth: {}",
        match n {
            Ok(n) => format!(
                "GROWS, fold room {:?}",
                n.fold().least.ends().unwrap().lo() / case.length
            ),
            Err(e) => format!("{e:?}"),
        }
    );
    println!(
        "   lawful {:?} advance {}",
        (0..40)
            .filter_map(|k| lawful(&case, f64::from(k) / 40.0).err())
            .next(),
        Oracle::of(case).least_advance()
    );
}
#[test]
fn wall_reached_why() {
    let p = Point3::new;
    let v = Vec3::new;
    let a = Case {
        form: Chamfer,
        bodies: [
            Body::Ring(
                p(1.2109958783176389, -0.1902583709537649, 0.48540213114127184),
                v(
                    0.2835760700551778,
                    -0.9556953873211618,
                    -0.07893629802008444,
                ),
                0.27686135020578745,
                0.18634290685953095,
            ),
            Body::Cone(O, Vec3::unit_z(), 1.2168163961533376, 0.0),
        ],
        sides: [Against, Against],
        length: 0.1375713095317514,
        near: p(0.8035813047914127, -0.295137417594482, 0.2915673184331027),
    };
    let b = Case {
        form: Chamfer,
        bodies: [
            Body::Cone(O, Vec3::unit_z(), 0.36667463667032607, 2.8748144472480295),
            Body::Ring(
                p(0.7551467542958742, -0.5643825212266247, 2.39494526389019),
                v(0.3078626741757778, 0.906363480623642, -0.28935413396240983),
                0.23146531957455257,
                0.1673162069122786,
            ),
        ],
        sides: [Along, Along],
        length: 0.10000891050370495,
        near: p(0.9158082668487076, -0.5040370227645572, 2.754907768974772),
    };
    let c = Case {
        form: Chamfer,
        bodies: [
            Body::Sphere(O, 1.0),
            Body::Cylinder(
                p(-0.8511963920757163, 0.5248473131466748, 0.0),
                v(-0.756063642124982, 0.4081488532402097, -0.5116466384678092),
                0.24934471816117118,
            ),
        ],
        sides: [Against, Along],
        length: 0.46192155699739396,
        near: p(
            -0.9354806714701709,
            0.2972166819349198,
            -0.057037219917957245,
        ),
    };
    let d = Case {
        form: Chamfer,
        bodies: [
            Body::Plane(O, Vec3::unit_z()),
            Body::Cylinder(
                O,
                v(0.4752008680947654, 0.3699575583103109, 0.798320449450629),
                0.5905968974669983,
            ),
        ],
        sides: [Against, Against],
        length: 1.067061210437572,
        near: p(-0.5196528276644745, 0.11800438813839258, 0.2546381714866088),
    };
    diag("ring/cone", a, 1.87e-6);
    diag("cone/ring", b, 2.6e-6);
    diag("sphere/cyl", c, 1.1e-6);
    diag("plane/cyl fold", d, 2.96e-6);
}
#[test]
fn lean_skew_limit() {
    // a round bar cut by a slanted floor: the least setback, over its radius, that the fit refuses though the band has room and grows
    for ring in [false] {
        for deg in [0.0f64, 30.0, 45.0, 60.0] {
            for (sa, sb) in [
                (Along, Along),
                (Against, Along),
                (Along, Against),
                (Against, Against),
            ] {
                let n = leaning(deg);
                let mut row = String::new();
                let mut first = None;
                for k in 5..20 {
                    if first.is_some() {
                        break;
                    }
                    let d = f64::from(k) * 0.1;
                    let body = if ring {
                        Body::Ring(Point3::new(20.0, 0.0, 0.0), Vec3::unit_y(), 20.0, 1.0)
                    } else {
                        Body::Cylinder(O, Vec3::unit_z(), 1.0)
                    };
                    let case = Case {
                        form: Chamfer,
                        bodies: [body, Body::Plane(O, n)],
                        sides: [sa, sb],
                        length: d,
                        near: Point3::new(0.0, 1.0, 0.0),
                    };
                    let r = case.fitted(1e-5);
                    if r.is_ok() {
                        continue;
                    }
                    let e = head(&format!("{:?}", r.unwrap_err()));
                    let adv = Oracle::of(case).least_advance();
                    let l = (0..12).find_map(|j| lawful(&case, f64::from(j) / 12.0).err());
                    if adv > 0.02 && l.is_none() && first.is_none() {
                        let (dd, st) = case.described();
                        let _ = dd;
                        let so = old_fit::SpineStretch {
                            start: st.start,
                            along: st.along,
                            end: old_fit::StretchEnd::Closes,
                        };
                        first = Some(d);
                        row = format!(
                            "d/R {d:.2} {e} advance {adv:.2}; merge base: {}",
                            match old_fit::fit_to(&dd, &so, 1e-5) {
                                Ok(_) => "ok".into(),
                                Err(e) => head(&format!("{e:?}")),
                            }
                        );
                    }
                }
                if first.is_none() {
                    println!(
                        "LIM {deg} {sa:?} {sb:?}: every setback to 1.9 R fits, or folds, or has not one foot"
                    );
                }
                if first.is_some() {
                    println!("LIM ring={ring} {deg} {sa:?} {sb:?}: {row}");
                }
            }
        }
    }
}
#[test]
fn between_the_seeds() {
    let z = Vec3::unit_z();
    let r = 1e-3;
    let half = 30f64.to_radians();
    // the start is round the side where the ball rests; the bore's far side passes the apex between two seeds
    for ecc in [
        0.0835e-3, 0.0840e-3, 0.0841e-3, 0.0843e-3, 0.0846e-3, 0.085e-3, 0.09e-3, 0.1e-3,
    ] {
        for turn in [0.0, PI / 16.0] {
            let bore = 1.95e-3;
            let off = bore - r;
            let at = PI - turn;
            let (x, y) = (ecc + off * f64::cos(at - PI), off * f64::sin(at - PI));
            let q = x.hypot(y);
            let down = (q * half.cos() - r) / half.sin();
            let case = Case {
                form: Ball,
                bodies: [
                    Body::Cone(O, -z, half, 0.02),
                    Body::Cylinder(O + Vec3::unit_x() * ecc, z, bore),
                ],
                sides: [Along, Against],
                length: r,
                near: Point3::new(x, y, -down),
            };
            let t = Instant::now();
            let g = case
                .fitted(1e-7)
                .map(|x| x.1.hull_sup)
                .map_err(|e| e.to_string());
            println!(
                "ecc {:.4}mm least |q|/cos {:.5} start turn {turn:.2}: {g:?} {:.1}s",
                ecc * 1e3,
                (off - ecc) / half.cos() * 1e3,
                t.elapsed().as_secs_f64()
            );
        }
    }
}
#[test]
fn legit_long() {
    let mut rng = Rng::from_seed(606);
    let mut t: BTreeMap<String, (usize, f64, f64)> = BTreeMap::new();
    for i in 0..700 {
        let gen_ = i % 2 == 0;
        let mut case = if gen_ {
            any_case(&mut rng, false)
        } else {
            old_case(&mut rng, false, false)
        };
        case.form = Chamfer;
        let b = case
            .bodies
            .iter()
            .map(|b| match b {
                Body::Cylinder(_, _, r) | Body::Sphere(_, r) | Body::Ring(.., r) => *r,
                _ => f64::INFINITY,
            })
            .fold(f64::INFINITY, f64::min);
        if !b.is_finite() {
            continue;
        }
        case.length = b * rng.range(0.3, 1.6);
        let s0 = Oracle::settle(&case, case.near);
        if !Oracle::residuals(&case, s0).iter().all(|f| f.abs() < 1e-12) {
            continue;
        }
        let x = Instant::now();
        let r = case.fitted(1e-5 * case.length);
        let dt = x.elapsed().as_secs_f64();
        let k = match &r {
            Ok(_) => "ok".to_string(),
            Err(e) => head(&format!("{e:?}")),
        };
        let adv = Oracle::of(case).least_advance();
        if adv <= 0.02 {
            continue;
        }
        if r.is_err() && (0..24).any(|j| lawful(&case, f64::from(j) / 24.0).is_err()) {
            continue;
        }
        let v = t
            .entry(format!(
                "{} {k}",
                if gen_ { "cone/ring" } else { "old kinds" }
            ))
            .or_insert((0, 0.0, 9.0));
        v.0 += 1;
        v.1 = v.1.max(dt);
        v.2 = v.2.min(case.length / b);
    }
    for (k, v) in t {
        println!(
            "LEGIT {:4} {k} slowest {:.1}s least d/r {:.2}",
            v.0, v.1, v.2
        );
    }
}
