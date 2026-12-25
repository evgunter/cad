//! Review probes of PR 11075 (not for merging).
use core::f64::consts::TAU;

use geom_core::test_support::RawEnds as _;
use geom_core::{Dual, Interval, Point3, Real as _, UnitVec3, Vec3};
use test_utils::fuzz::{self, Rng};

use super::super::{Around, ConeLine, Cover, ParamWindow};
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
    Around::Cone(ConeLine::of_slope(axis, at(k)))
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
        let Around::Cone(line) = site_at(o, d, k, |x| x) else {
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
    for case in 0..fuzz::scaled(300) {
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
    for case in 0..fuzz::scaled(1500) {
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
                    matches!(s, Around::Cone(_))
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

/// Candidate fast row: a wall and a cone about an axis beside the line's and
/// parallel to it, and a slab about one square to it, in closed form.
#[test]
fn candidate_a_piece_beside_the_line_reads_its_shift_and_its_tilt() {
    let line = |sin_over_cos: f64| site_at(Point3::origin(), Vec3::unit_z(), sin_over_cos, |x| x);
    let near = |(a, b): (f64, f64), (c, d): (f64, f64), what: &str| {
        assert!(
            (a - c).abs() < 1e-14 && (b - d).abs() < 1e-14,
            "{what}: ({a}, {b}), not ({c}, {d})"
        );
    };
    let beside = Frame::new(Point3::new(0.3, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
    let up = |lo: f64, hi: f64| {
        Cover::segment(
            beside.origin() + Vec3::unit_z() * lo,
            beside.origin() + Vec3::unit_z() * hi,
        )
        .unwrap()
    };
    // Radius in [0.7, 1.3] at every height of [0, 1].
    near(
        Cover::wall(&beside, 1.0, &up(0.0, 1.0))
            .unwrap()
            .range_about(&line(0.75)),
        (0.7 * 0.8 - 0.6, 1.3 * 0.8),
        "a wall",
    );
    // Radius 2h -+ 0.3 over [1, 2].
    near(
        Cover::cone(&beside, 2f64.atan(), &up(1.0, 2.0))
            .unwrap()
            .range_about(&line(0.75)),
        (1.7 * 0.8 - 0.6, 4.3 * 0.8 - 1.2),
        "a cone",
    );
    // About an axis square to the line's, through its apex: the wall's top and
    // bottom stand on the line's axis, 0.5 along it, and its side 0.4 off it.
    let square = Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y());
    let thin = Cover::segment(Point3::new(-0.01, 0.0, 0.0), Point3::new(0.01, 0.0, 0.0)).unwrap();
    let (lo, hi) = Cover::wall(&square, 0.5, &thin)
        .unwrap()
        .range_about(&line(0.75));
    assert!(
        lo <= -0.3 && 0.5 <= hi + 1e-15,
        "a wall square to the line: ({lo}, {hi})"
    );
}
