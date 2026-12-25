//! Review probes of PR 11075 (not for merging).
use core::f64::consts::TAU;

use geom_core::test_support::RawEnds as _;
use geom_core::{Dual, Interval, Point3, Real as _, UnitVec3, Vec3};
use test_utils::fuzz::{self, Rng};

use super::super::{Around, Cover, MeridianLine, ParamWindow};
use super::range_from_rows::Datum;
use super::{across, ipt, iv, ivec, point, unit};
use crate::{Frame, Line};

type Lift = fn(f64) -> Interval;

fn site_at<T: geom_core::Real>(
    o: Point3<f64>,
    d: Vec3<f64>,
    k: f64,
    at: fn(f64) -> T,
) -> Around<T> {
    let axis = Line {
        origin: o.map(at),
        dir: UnitVec3::squared(d.map(at)),
    };
    Around::Meridian(MeridianLine::of_slope(axis, at(k)))
}

/// The measure, by its own arithmetic: the signed distance in the half-plane.
fn truth(o: Point3<f64>, d: Vec3<f64>, k: f64, x: Point3<Interval>) -> Interval {
    let d = ivec(d);
    let len = d.dot(d).sqrt();
    let w = x - ipt(o);
    let h = w.dot(d) / len;
    let rho = w.cross(d).norm() / len;
    (rho - h * iv(k)) / (iv(1.0) + iv(k) * iv(k)).sqrt()
}

fn slope(r: &mut Rng) -> f64 {
    let s = if r.unit() < 0.5 { -1.0 } else { 1.0 };
    s * match r.unit() {
        x if x < 0.1 => 0.0,
        x if x < 0.25 => r.range(1e-9, 1e-3),
        x if x < 0.4 => 1.0 / r.range(1e-7, 1e-2),
        _ => r.range(0.0, 4.0),
    }
}

#[test]
fn review_lipschitz() {
    let mut r = fuzz::start("review::lipschitz");
    let mut worst = f64::NEG_INFINITY;
    for _ in 0..fuzz::scaled(200_000) {
        let (o, d, k) = (point(&mut r, 3.0), unit(&mut r), slope(&mut r));
        let Around::Meridian(line) = site_at(o, d, k, |x| x) else {
            unreachable!()
        };
        let p = match r.unit() {
            x if x < 0.3 => o + d * r.range(-3.0, 3.0),
            x if x < 0.4 => o,
            _ => point(&mut r, 3.0),
        };
        let step = 10f64.powf(r.range(-6.0, 0.5));
        // Half the steps along the measure's own gradient.
        let e = if r.unit() < 0.5 {
            unit(&mut r)
        } else {
            let out = across(d, &mut r);
            (out - d * k) / (1.0 + k * k).sqrt()
        };
        let q = p + e * step;
        let grew = (line.offset(p) - line.offset(q)).abs() - (p - q).norm();
        worst = worst.max(grew);
        assert!(
            grew < 3e-14,
            "{grew:e} {o:?} {d:?} {k} {p:?} {q:?}; {}",
            fuzz::replay()
        );
    }
    println!("REVIEW lipschitz worst {worst:e}");
}

/// Every kind of cover against cones' lines, at f64, at Interval points, and
/// at boxes (data and site widened): samples hold.
#[test]
fn review_every_kind_off_a_cone() {
    let mut r = fuzz::start("review::kinds");
    const W: f64 = 1e-6;
    let wide: Lift = |x| Interval::from_bounds(x - W, x + W);
    let mut worst = (f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut tight = std::collections::BTreeMap::<&str, (f64, f64)>::new();
    for case in 0..fuzz::scaled(40) {
        let near = Datum::drawn(&mut r);
        let there = near.moved(unit(&mut r) * [0.0, 0.0, 1e3][case % 3]);
        let tol = 512.0 * f64::EPSILON * (there.c - Point3::origin()).norm().max(8.0);
        let curves = there.curves();
        let boxes = curves.each_ref().map(super::range_from_rows::lifted);
        let covers = there.covers(|x| x, &curves);
        let icovers = there.covers(iv, &boxes);
        let wcovers = there.covers(wide, &boxes);
        let samples = there.samples(&boxes);
        for s in 0..8 {
            let (o, d) = match s {
                0 | 1 => (there.c, there.axis),
                2 => (there.c + there.axis * r.range(-3.0, 3.0), there.axis * -1.0),
                3 => (there.c + there.u * r.range(-1.0, 1.0), there.axis),
                4 => (there.c, unit(&mut r)),
                _ => (there.c + unit(&mut r) * r.range(0.0, 3.0), unit(&mut r)),
            };
            let k = match s {
                0 => there.half_angle.tan(),
                1 => -there.half_angle.tan(),
                _ => slope(&mut r),
            };
            let (fs, is, ws) = (
                site_at(o, d, k, |x| x),
                site_at(o, d, k, iv),
                site_at(o, d, k, wide),
            );
            for (n, (what, cover)) in covers.iter().enumerate() {
                let (lo, hi) = cover.range_about(&fs);
                let (ilo, ihi) = icovers[n].1.range_about(&is);
                let (wlo, whi) = wcovers[n].1.range_about(&ws);
                let (mut least, mut most) = (f64::INFINITY, f64::NEG_INFINITY);
                for &x in &samples[n] {
                    let m = truth(o, d, k, x);
                    least = least.min(m.hi());
                    most = most.max(m.lo());
                    let says = || {
                        format!(
                            "case {case} site {s} {what}: {m:?} vs f64 [{lo}, {hi}] iv [{ilo:?}, {ihi:?}] wide [{wlo:?}, {whi:?}] k {k}; {}",
                            fuzz::replay()
                        )
                    };
                    // The datum's wall and cone samples stand a part in 1e12 inside.
                    let inside = if matches!(*what, "a wall" | "a cone") {
                        1e-11
                    } else {
                        0.0
                    };
                    let tol = tol + inside;
                    assert!(
                        ilo.lo() - inside <= m.hi() && m.lo() <= ihi.hi(),
                        "IV {}",
                        says()
                    );
                    assert!(wlo.lo() <= m.hi() && m.lo() <= whi.hi(), "WIDE {}", says());
                    assert!(lo - tol <= m.hi() && m.lo() <= hi + tol, "F64 {}", says());
                    worst.0 = worst.0.max(lo - m.hi());
                    worst.1 = worst.1.max(m.lo() - hi);
                }
                let t = tight.entry(what).or_insert((f64::INFINITY, f64::INFINITY));
                t.0 = t.0.min(least - lo);
                t.1 = t.1.min(hi - most);
            }
        }
    }
    println!("REVIEW kinds worst f64 {worst:?}\n{tight:#?}");
}

/// A cone's surface at any half angle, on a skewed frame, either sign, over
/// a window that may lie on either nappe, cross or end at the apex; about
/// its axis, its own lines, and any other site; and at a box of half angles.
#[test]
fn review_a_cone_surface_of_any_angle() {
    let mut r = fuzz::start("review::cone_surface");
    let mut worst = f64::NEG_INFINITY;
    for case in 0..fuzz::scaled(40) {
        let axis = unit(&mut r) * r.range(0.5, 2.0);
        let u = across(axis, &mut r) + unit(&mut r) * r.range(0.0, 0.05);
        let o = point(&mut r, 2.0);
        let alpha = match case % 5 {
            0 => core::f64::consts::FRAC_PI_2 - 10f64.powf(r.range(-6.0, -1.0)),
            1 => 10f64.powf(r.range(-8.0, -1.0)),
            _ => r.range(0.05, 1.5),
        } * if r.unit() < 0.5 { -1.0 } else { 1.0 };
        let (v0, v1) = match case % 4 {
            0 => (r.range(-2.0, -0.1), r.range(0.1, 2.0)),
            1 => (0.0, r.range(0.1, 2.0)),
            2 => {
                let a = r.range(0.1, 2.0);
                (a, a + r.range(0.0, 1.0))
            }
            _ => {
                let a = r.range(-2.0, -0.1);
                (a - r.range(0.0, 1.0), a)
            }
        };
        // Over the box of half angles too.
        let spread = [0.0, 1e-9, 1e-3][case % 3]
            * alpha.abs().min(core::f64::consts::FRAC_PI_2 - alpha.abs());
        let angle = |r: &mut Rng| {
            if spread == 0.0 {
                alpha
            } else {
                r.range(alpha - spread, alpha + spread)
            }
        };
        let ifr = Frame::new(ipt(o), ivec(axis), ivec(u));
        let (ia, iu) = (ifr.axis(), ifr.u_ref());
        let on = |v: f64, al: f64, t: f64| {
            let (s, c) = iv(al).sin_cos();
            let (st, ct) = iv(t).sin_cos();
            let rho = iu * ct + ia.cross(iu) * st;
            ifr.origin() + (ia * c + rho * s) * iv(v)
        };
        let xs: Vec<_> = (0..64)
            .map(|k| {
                let v = match k {
                    0 => v0,
                    1 => v1,
                    _ => r.range(v0, v1),
                };
                let al = angle(&mut r);
                on(v, al, r.range(0.0, TAU))
            })
            .collect();
        let iw = Cover::net(xs.clone()).unwrap();
        let ial = Interval::from_bounds(alpha - spread, alpha + spread);
        let Some(ic) = Cover::cone(&ifr, ial, &iw) else {
            continue;
        };
        let mids: Vec<Point3<f64>> = xs
            .iter()
            .map(|x| x.map(|c| 0.5 * (c.lo() + c.hi())))
            .collect();
        let fr = Frame::new(o, axis, u);
        let fc = (spread == 0.0)
            .then(|| Cover::cone(&fr, alpha, &Cover::net(mids.clone()).unwrap()))
            .flatten();
        let sites: Vec<(Point3<f64>, Vec3<f64>, f64)> = vec![
            (o, axis, alpha.tan()),
            (o, axis, -alpha.tan()),
            (o, axis, 0.0),
            (o, axis * -1.0, alpha.tan()),
            (o + axis * r.range(-1.0, 1.0), axis, slope(&mut r)),
            (point(&mut r, 2.0), axis, slope(&mut r)),
            (o, unit(&mut r), slope(&mut r)),
            (point(&mut r, 2.0), unit(&mut r), slope(&mut r)),
            (point(&mut r, 2.0), unit(&mut r), 0.0),
        ];
        for (n, &(so, sd, k)) in sites.iter().enumerate() {
            let (lo, hi) = ic.range_about(&site_at(so, sd, k, iv));
            let line = Around::Line(Line {
                origin: ipt(so),
                dir: UnitVec3::squared(ivec(sd)),
            });
            let (llo, lhi) = ic.range_about(&line);
            for &x in &xs {
                let m = truth(so, sd, k, x);
                assert!(
                    lo.lo() <= m.hi() && m.lo() <= hi.hi(),
                    "case {case} site {n} {m:?} [{lo:?}, {hi:?}] alpha {alpha} k {k}; {}",
                    fuzz::replay()
                );
                let m = truth(so, sd, 0.0, x);
                assert!(
                    llo.lo() <= m.hi() && m.lo() <= lhi.hi(),
                    "LINE case {case} site {n} {m:?} [{llo:?}, {lhi:?}] alpha {alpha}; {}",
                    fuzz::replay()
                );
            }
            if let Some(fc) = &fc {
                let (lo, hi) = fc.range_about(&site_at(so, sd, k, |x| x));
                for &x in &xs {
                    let m = truth(so, sd, k, x);
                    let past = (lo - m.hi()).max(m.lo() - hi);
                    worst = worst.max(past);
                }
            }
        }
        // Points: the slab's wall.
        let q = point(&mut r, 2.0);
        let near = ic.nearest_about(&Around::Point(ipt(q)));
        for &x in &xs {
            assert!(
                near.lo() <= (x - ipt(q)).norm().hi(),
                "POINT case {case}; {}",
                fuzz::replay()
            );
        }
    }
    println!("REVIEW cone surface f64 worst {worst:e}");
}

/// Two regions, every site either proposes: no gap over the sampled distance.
#[test]
fn review_a_gap_is_a_distance_from_below() {
    let mut r = fuzz::start("review::gap");
    let mut closest = f64::INFINITY;
    for case in 0..fuzz::scaled(60) {
        let one = Datum::drawn(&mut r);
        let mut two = Datum::drawn(&mut r);
        if case % 2 == 0 {
            two.axis = one.axis * if case % 4 == 0 { 1.0 } else { -1.0 };
            two.u = across(two.axis, &mut r);
            two.c = one.c + one.axis * r.range(-2.0, 2.0);
        }
        let read = |d: &Datum| {
            let c = d.curves().each_ref().map(super::range_from_rows::lifted);
            (d.covers(iv, &c), d.samples(&c))
        };
        let ((ca, sa), (cb, sb)) = (read(&one), read(&two));
        for (n, (wa, a)) in ca.iter().enumerate() {
            for (m, (wb, b)) in cb.iter().enumerate() {
                let gap = a
                    .about()
                    .into_iter()
                    .chain(b.about())
                    .map(|s| {
                        let ((na, fa), (nb, fb)) = (a.range_about(&s), b.range_about(&s));
                        (na - fb).lo().max((nb - fa).lo())
                    })
                    .fold(f64::NEG_INFINITY, f64::max);
                if gap <= 0.0 {
                    continue;
                }
                let mut d = f64::INFINITY;
                for &x in &sa[n] {
                    for &y in &sb[m] {
                        d = d.min((x - y).norm().hi());
                    }
                }
                closest = closest.min(d - gap);
                assert!(
                    gap <= d,
                    "case {case} {wa} {wb}: gap {gap} distance {d}; {}",
                    fuzz::replay()
                );
            }
        }
    }
    println!("REVIEW gap: least slack {closest:e}");
}

/// What a dual reads of a cone about its own axis, its lines, a coaxial line.
#[test]
fn review_dual() {
    type D = Dual<f64>;
    let c = D::constant;
    for moving in 0..3 {
        let o = Point3::new(
            if moving == 1 {
                D::variable(0.0)
            } else {
                c(0.0)
            },
            c(0.0),
            c(0.0),
        );
        let frame = Frame::new(
            o,
            Vec3::new(c(0.0), c(0.0), c(1.0)),
            Vec3::new(c(1.0), c(0.0), c(0.0)),
        );
        let al = if moving == 2 {
            D::variable(0.5)
        } else {
            c(0.5)
        };
        let at = |z: f64| Point3::new(c(0.0), c(0.0), c(z));
        for (lo, hi) in [(1.0, 2.0), (-1.0, 2.0), (0.0, 1.0)] {
            let cone = Cover::cone(&frame, al, &Cover::segment(at(lo), at(hi)).unwrap()).unwrap();
            let solid = Cover::frustum(
                o,
                frame.axis_unit(),
                al.tan(),
                ParamWindow::new(c(lo), c(hi)),
            )
            .unwrap();
            for s in cone.about() {
                println!(
                    "REVIEW dual moving {moving} [{lo},{hi}] cone {:?} solid {:?} site {}",
                    cone.range_about(&s),
                    solid.range_about(&s),
                    matches!(s, Around::Meridian(_))
                );
            }
            let fixed = Around::Line(Line {
                origin: at(0.0),
                dir: UnitVec3::squared(Vec3::new(c(0.0), c(0.0), c(1.0))),
            });
            println!(
                "REVIEW dual moving {moving} fixed line {:?}",
                cone.range_about(&fixed)
            );
        }
    }
}

/// Faces of a cone from 1e-7 off its axis to 1e-7 off a plane, partial or
/// whole, either nappe, the apex in or not, between two rims cut by tilted
/// planes: each boundary piece moved up to `d` any way. Every point of the
/// face stands within `d` of the cover, by every reading.
#[test]
fn delta_a_face_with_its_boundary_off_the_cone() {
    let mut r = fuzz::start("review::delta_face");
    let eps = geom_core::Tol::witness().eps();
    let mut worst = f64::NEG_INFINITY;
    let mut loose = [0.0f64; 3];
    for case in 0..fuzz::scaled(600) {
        let slope = 10f64.powf(r.range(-7.0, 7.0));
        let slope = if case % 3 == 0 {
            r.range(0.1, 5.0)
        } else {
            slope
        };
        let alpha = slope.atan();
        let (sin, cos) = alpha.sin_cos();
        let nappe = if r.unit() < 0.5 { 1.0 } else { -1.0 };
        let d = [0.0, 0.99 * eps][case % 2];
        let axis = unit(&mut r);
        let u = across(axis, &mut r);
        let v = axis.cross(u);
        let apex = point(&mut r, 2.0);
        let frame = Frame::new(apex, axis, u);
        let on =
            |t: f64, s: f64| apex + (axis * cos + (u * t.cos() + v * t.sin()) * sin) * (s * nappe);
        // A plane's cut: s = c / (1 - m cos(t - t0)).
        let cut = |r: &mut Rng, c: f64| {
            let (m, t0) = (
                if r.unit() < 0.3 {
                    0.0
                } else {
                    r.range(0.0, 0.6)
                },
                r.range(0.0, TAU),
            );
            move |t: f64| c / (1.0 - m * (t - t0).cos())
        };
        let c0 = r.range(0.05, 1.0);
        let (low, high) = (cut(&mut r, c0), cut(&mut r, c0 * r_ratio(case)));
        let apexed = case % 5 == 0;
        let (t0, t1) = if r.unit() < 0.4 {
            (0.0, TAU)
        } else {
            let a = r.range(0.0, TAU);
            (a, a + r.range(0.05, 5.0))
        };
        let ts: Vec<f64> = (0..=60)
            .map(|i| t0 + (t1 - t0) * f64::from(i) / 60.0)
            .collect();
        let mut boundary = Vec::new();
        let mut face = Vec::new();
        let (mut s_lo, mut s_hi) = (f64::INFINITY, 0.0f64);
        for &t in &ts {
            let (a, b) = (
                if apexed { 0.0 } else { low(t).min(high(t)) },
                low(t).max(high(t)),
            );
            s_lo = s_lo.min(a);
            s_hi = s_hi.max(b);
            boundary.push(on(t, a) + unit(&mut r) * d);
            boundary.push(on(t, b) + unit(&mut r) * d);
            for i in 0..=4 {
                face.push(on(t, a + (b - a) * f64::from(i) / 4.0));
            }
        }
        // Read as one point set, or as a chain of the rulings' segments.
        let region = if case % 4 < 2 {
            Cover::points(boundary.clone()).unwrap()
        } else {
            boundary
                .chunks(2)
                .map(|c| Cover::segment(c[0], c[1]).unwrap())
                .reduce(Cover::hull)
                .unwrap()
        };
        let region = if apexed {
            region.hull(Cover::points(vec![apex]).unwrap())
        } else {
            region
        };
        let cover = Cover::cone(&frame, alpha, &region).unwrap();
        let slack = d * (1.0 + 1e-9) + 3e-14;
        let mut sites = cover.about();
        sites.push(site_at(
            point(&mut r, 2.0),
            unit(&mut r),
            slope_of(&mut r),
            |x| x,
        ));
        sites.push(Around::Point(point(&mut r, 2.0)));
        for (n, s) in sites.iter().enumerate() {
            let (lo, hi) = cover.range_about(s);
            for &x in &face {
                let m = match s {
                    Around::Meridian(l) => l.offset(x),
                    Around::Line(l) => l.distance(x),
                    Around::Point(q) => (x - *q).norm(),
                    _ => unreachable!(),
                };
                // Two nappes within the tolerance of one plane are one.
                let flat = if n < 3 && cos * s_hi * 2.0 < 2.0 * d + 1e-15 {
                    2.0 * d
                } else {
                    0.0
                };
                worst = worst.max((lo - m).max(m - hi) - d - flat);
                assert!(
                    lo - m <= slack + flat && m - hi <= slack + flat,
                    "case {case} site {n} slope {slope} d {d:e}: {m} not in [{lo}, {hi}] (past {:e}); {}",
                    (lo - m).max(m - hi),
                    fuzz::replay()
                );
            }
        }
        for _ in 0..4 {
            let e = unit(&mut r);
            let sup = cover.support_from(apex, e);
            for &x in &face {
                assert!(
                    (x - apex).dot(e) <= sup + 2.0 * slack,
                    "case {case} support slope {slope}: {:e}; {}",
                    (x - apex).dot(e) - sup,
                    fuzz::replay()
                );
            }
        }
        // How loose: the ruling lengths read against the face's own.
        let (near, far) = cover.range_about(&sites[0]);
        if cos * s_lo > 4.0 * d {
            loose[case % 4 / 2] = loose[case % 4 / 2]
                .max((s_lo * sin - near).abs())
                .max((far - s_hi * sin).abs());
        }
    }
    println!(
        "REVIEW delta face: worst past {worst:e}, loosest radii points {:e} segments {:e}",
        loose[0], loose[1]
    );
}

fn r_ratio(case: usize) -> f64 {
    [0.2, 0.9, 1.0, 1.7, 3.0][case % 5]
}

fn slope_of(r: &mut Rng) -> f64 {
    slope(r)
}

/// The same over boxes: a box of half angles, frames and boundary points.
#[test]
fn delta_a_face_over_a_box() {
    let mut r = fuzz::start("review::delta_box");
    let mut none = 0;
    for case in 0..fuzz::scaled(600) {
        let slope = 10f64.powf(r.range(-5.0, 5.0));
        let w = [0.0, 1e-12, 1e-7, 1e-3][case % 4];
        let alpha = slope
            .atan()
            .clamp(2.0 * w, core::f64::consts::FRAC_PI_2 - 2.0 * w);
        let wide = |x: f64| Interval::from_bounds(x - w, x + w);
        let (axis, apex) = (Vec3::unit_z(), Point3::new(0.0, 0.0, 0.0));
        let frame = Frame::new(apex.map(wide), axis.map(iv), Vec3::unit_x().map(iv));
        let nappe = if r.unit() < 0.5 { 1.0 } else { -1.0 };
        let (s0, s1) = (
            if case % 5 == 0 {
                0.0
            } else {
                r.range(0.01, 1.0)
            },
            r.range(1.0, 2.0),
        );
        // Members of the box, each with its own angle and apex.
        let members: Vec<_> = (0..12)
            .map(|_| (alpha + r.range(-w, w), point(&mut r, 1.0).map(|x| x * w)))
            .collect();
        let on = |(al, o): (f64, Point3<f64>), t: f64, s: f64| {
            let (sn, cs) = iv(al).sin_cos();
            let (st, ct) = iv(t).sin_cos();
            Point3::new(
                iv(o.x) + sn * ct * iv(s * nappe),
                iv(o.y) + sn * st * iv(s * nappe),
                iv(o.z) + cs * iv(s * nappe),
            )
        };
        let ts: Vec<f64> = (0..8).map(|_| r.range(0.0, TAU)).collect();
        let hulled = |t: f64, s: f64| {
            let ps: Vec<_> = members.iter().map(|&m| on(m, t, s)).collect();
            let of = |f: &dyn Fn(&Point3<Interval>) -> Interval| {
                Interval::from_bounds(
                    ps.iter().map(|p| f(p).lo()).fold(f64::INFINITY, f64::min),
                    ps.iter()
                        .map(|p| f(p).hi())
                        .fold(f64::NEG_INFINITY, f64::max),
                )
            };
            Point3::new(of(&|p| p.x), of(&|p| p.y), of(&|p| p.z))
        };
        let region = if case % 2 == 0 {
            Cover::points(
                ts.iter()
                    .flat_map(|&t| [hulled(t, s0), hulled(t, s1)])
                    .collect(),
            )
            .unwrap()
        } else {
            ts.iter()
                .map(|&t| Cover::segment(hulled(t, s0), hulled(t, s1)).unwrap())
                .reduce(Cover::hull)
                .unwrap()
        };
        let Some(cover) = Cover::cone(&frame, wide(alpha), &region) else {
            none += 1;
            continue;
        };
        for &m in &members {
            for &t in &ts {
                for s in [s0, 0.5 * (s0 + s1), s1] {
                    let x = on(m, t, s);
                    for (n, site) in cover.about().iter().enumerate() {
                        let (lo, hi) = cover.range_about(site);
                        // A member's own site stands in the box of sites.
                        let y = match site {
                            Around::Meridian(l) => l.offset(x),
                            Around::Line(l) => l.distance(x),
                            _ => unreachable!(),
                        };
                        assert!(
                            lo.lo() <= y.hi() && y.lo() <= hi.hi(),
                            "case {case} site {n} slope {slope} w {w:e} {y:?} [{lo:?}, {hi:?}]; {}",
                            fuzz::replay()
                        );
                    }
                    let q = Point3::new(0.3, -0.2, 0.9);
                    let n = cover.nearest_about(&Around::Point(ipt(q)));
                    assert!(
                        n.lo() <= (x - ipt(q)).norm().hi(),
                        "case {case} point; {}",
                        fuzz::replay()
                    );
                }
            }
        }
    }
    println!("REVIEW delta box: held; {none} read no cover");
}

/// Tilted cuts as their own ellipses' arcs: held, and how loose.
#[test]
fn delta_a_tilted_rim_as_its_ellipse() {
    let mut r = fuzz::start("review::delta_ellipse");
    let mut loosest = (0.0f64, 0.0f64, 0.0f64);
    for case in 0..fuzz::scaled(400) {
        let k = if case % 2 == 0 {
            r.range(0.1, 3.0)
        } else {
            10f64.powf(r.range(0.0, 4.0))
        };
        let m = r.range(0.0, 0.8) / k;
        let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let whole = r.unit() < 0.5;
        let (t0, t1) = if whole {
            (0.0, TAU)
        } else {
            let a = r.range(0.0, 3.0);
            (a, a + r.range(0.1, 3.0))
        };
        let rim = |c: f64| {
            let (x1, x2) = (k * c / (1.0 - k * m), -k * c / (1.0 + k * m));
            let (xc, n) = (0.5 * (x1 + x2), (1.0 + m * m).sqrt());
            let a = 0.5 * (x1 - x2) * n;
            let b = ((k * (m * xc + c)).powi(2) - xc * xc).sqrt();
            let fr = Frame::new(
                Point3::new(xc, 0.0, m * xc + c),
                Vec3::new(-m / n, 0.0, 1.0 / n),
                Vec3::new(1.0 / n, 0.0, m / n),
            );
            (fr, a, b)
        };
        let c0 = r.range(0.2, 1.0) / k.max(1.0);
        let c1 = c0 * r.range(1.1, 3.0);
        let at = |(fr, a, b): (Frame<f64>, f64, f64), t: f64| {
            fr.origin() + fr.u_ref() * (a * t.cos()) + fr.axis().cross(fr.u_ref()) * (b * t.sin())
        };
        let arc = |x: (Frame<f64>, f64, f64)| {
            Cover::arc(&x.0, (x.1, x.2), ParamWindow::new(t0, t1)).unwrap()
        };
        let (one, two) = (rim(c0), rim(c1));
        // Parallel cuts are homothetic: one parameter is one ruling.
        let region = arc(one).hull(arc(two));
        let region = if whole {
            region
        } else {
            region
                .hull(Cover::segment(at(one, t0), at(two, t0)).unwrap())
                .hull(Cover::segment(at(one, t1), at(two, t1)).unwrap())
        };
        let cover = Cover::cone(&frame, k.atan(), &region).unwrap();
        let sites = cover.about();
        let (lo, hi) = cover.range_about(&sites[0]);
        let (mut least, mut most) = (f64::INFINITY, 0.0f64);
        for i in 0..=80 {
            let t = t0 + (t1 - t0) * f64::from(i) / 80.0;
            let (p, q) = (at(one, t), at(two, t));
            for f in [0.0, 0.3, 0.7, 1.0] {
                let x = p + (q - p) * f;
                for s in &sites {
                    let (l, h) = cover.range_about(s);
                    let y = match s {
                        Around::Meridian(g) => g.offset(x),
                        Around::Line(g) => g.distance(x),
                        _ => unreachable!(),
                    };
                    assert!(
                        l - 1e-12 <= y && y <= h + 1e-12,
                        "case {case} k {k}: {y} [{l}, {h}]; {}",
                        fuzz::replay()
                    );
                }
                let rho = x.x.hypot(x.y);
                least = least.min(rho);
                most = most.max(rho);
            }
        }
        // The heights' reading before the mend: the least height by the slope.
        let (h0, _) = region.range_along(Point3::origin(), Vec3::unit_z());
        let was = h0 * k;
        loosest.0 = loosest.0.max((least - lo) / least);
        loosest.1 = loosest.1.max((hi - most) / most);
        loosest.2 = loosest.2.max((least - was) / least);
    }
    println!(
        "REVIEW delta ellipse: nearest loose by {:.3} of itself (by heights {:.3}), farthest {:.3}",
        loosest.0, loosest.2, loosest.1
    );
}
