//! review-9159-r1 probe: dump bits of every conic reading on circles,
//! centre-held ellipses and vertex-anchored ellipses, for a base/head diff.
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
use geom::{Conic, Curve3};
use geom_core::{Point3, Size, Vec3};
use std::fmt::Write as _;

fn semi(k: &dyn Conic<f64>) -> (Vec3<f64>, Vec3<f64>) { k.semi_diameters() }
fn basis(k: &dyn Conic<f64>) -> (Vec3<f64>, Vec3<f64>) { k.plane_basis() }


fn h(x: f64) -> String { format!("{:016x}", x.to_bits()) }
fn hv(v: Vec3<f64>) -> String { format!("{} {} {}", h(v.x), h(v.y), h(v.z)) }
fn hp(p: Point3<f64>) -> String { format!("{} {} {}", h(p.x), h(p.y), h(p.z)) }

fn dump(out: &mut String, label: &str, c: &Curve3<f64>) {
    let k = c.conic().unwrap();
    let ts = [0.0, 1e-9, -3e-7, 1e-3, 0.03, -0.2, 0.5, 0.9, 1.5707963267948966, 2.4, -2.9, 3.141592653589793, 5.0, 6.283185307179586, -7.5];
    let ns = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.3, -0.7, 0.2), Vec3::new(-2.0, 1.0, 5.0)];
    let os = [Point3::new(0.0, 0.0, 0.0), Point3::new(1.5, -2.0, 0.25)];
    for &t in &ts {
        let p = k.point_at(t);
        writeln!(out, "{label} t={t:e} P {}", hp(p)).unwrap();
        writeln!(out, "{label} t={t:e} D1 {}", hv(k.derivative_at(t))).unwrap();
        writeln!(out, "{label} t={t:e} D2 {}", hv(k.second_derivative_at(t))).unwrap();
        let (jp, jd) = k.jet_at(t);
        writeln!(out, "{label} t={t:e} JET {} {}", hp(jp), hv(jd)).unwrap();
        writeln!(out, "{label} t={t:e} SPEED {}", h(k.speed_at(t))).unwrap();
        let rp = k.running_point(t);
        writeln!(out, "{label} t={t:e} RUNV {} {} {}", h(rp[0].value), h(rp[1].value), h(rp[2].value)).unwrap();
        writeln!(out, "{label} t={t:e} RUNE {} {} {}", h(rp[0].error), h(rp[1].error), h(rp[2].error)).unwrap();
        // azimuth of the point and of a point off it
        for q in [p, p + Vec3::new(1e-3, 2e-3, -1e-3), Point3::new(0.1, 0.2, 0.3)] {
            writeln!(out, "{label} t={t:e} AZ {}", h(k.azimuth(q).near(0.0))).unwrap();
            writeln!(out, "{label} t={t:e} AZT {}", h(k.azimuth(q).near(t))).unwrap();
            let (lv, (gx, gy)) = k.level_at(q);
            writeln!(out, "{label} t={t:e} LEVEL {} {} {}", h(lv), h(gx), h(gy)).unwrap();
            let (ux, uy) = k.unit_in_plane(q);
            writeln!(out, "{label} t={t:e} UNIT {} {} {}", h(ux), h(uy), h(k.height_of(q))).unwrap();
        }
    }
    let (sa, sb) = semi(k);
    writeln!(out, "{label} SEMI {} {}", hv(sa), hv(sb)).unwrap();
    let (bu, bv) = basis(k);
    writeln!(out, "{label} BASIS {} {}", hv(bu), hv(bv)).unwrap();
    let mf = k.major_frame();
    writeln!(out, "{label} MAJOR {} {} {} {}", h(mf.major), h(mf.minor), hv(mf.major_dir), h(mf.phase)).unwrap();
    writeln!(out, "{label} CENTER {} SPD {} {} CURV {}", hp(k.center()), h(k.speed_lo()), h(k.speed_hi()), h(k.curvature_hi())).unwrap();
    for &(a, b) in &[(0.0, 0.3), (-0.2, 0.9), (1.0, 4.0), (-3.0, 3.0), (0.0, 6.283185307179586)] {
        writeln!(out, "{label} SPEEDOVER {a} {b} {}", h(k.speed_over((a, b)))).unwrap();
    }
    for n in ns {
        let (p, q) = k.along(n);
        writeln!(out, "{label} ALONG {} {}", h(p), h(q)).unwrap();
        for o in os {
            writeln!(out, "{label} BELLY {}", h(k.belly_along(o, n))).unwrap();
            let poly = k.height_along(o, n);
            dump_poly(out, &format!("{label} H"), &poly, &ts);
            let (lo, hi) = poly.extremes();
            let (rlo, rhi) = poly.extremes_rounded();
            writeln!(out, "{label} HEXT {} {} {} {} {} {}", h(lo), h(hi), h(rlo.value), h(rlo.error), h(rhi.value), h(rhi.error)).unwrap();
            let (pp, qq) = poly.pair();
            writeln!(out, "{label} HPAIR {} {} SW {}", h(pp), h(qq), h(poly.swing())).unwrap();
            for &t in &ts { writeln!(out, "{label} HAT {} {}", h(poly.at(t)), h(poly.slope(t))).unwrap(); }
            let sq = poly.square();
            dump_poly(out, &format!("{label} H2"), &sq, &ts);
            dump_poly(out, &format!("{label} H4"), &sq.square(), &ts);
        }
    }
    let pos = k.position();
    for o in os {
        let d2 = pos.squared_distance(o, None);
        dump_poly(out, &format!("{label} SQ"), &d2, &ts);
        let ax = geom_core::UnitVec3::squared(Vec3::new(0.2, 0.3, 0.9));
        let d2a = pos.squared_distance(o, Some(ax));
        dump_poly(out, &format!("{label} SQA"), &d2a, &ts);
        let (first, amp, rest) = d2a.split_second();
        writeln!(out, "{label} SPLIT {} {}", h(amp), h(rest)).unwrap();
        dump_poly(out, &format!("{label} SPLIT1"), &first, &ts);
        dump_poly(out, &format!("{label} SQ4"), &d2.square(), &ts);
    }
    for &t in &ts { writeln!(out, "{label} POSPT {}", hp(pos.point_at(t))).unwrap(); }
}

fn dump_poly(out: &mut String, label: &str, p: &geom::ConicPoly<f64>, ts: &[f64]) {
    for &t in ts {
        let j = p.jet_at(t);
        write!(out, "{label} JET t={t:e}").unwrap();
        for r in j { write!(out, " {} {}", h(r.value), h(r.error)).unwrap(); }
        writeln!(out).unwrap();
        let ha = p.half_angle_about(t);
        write!(out, "{label} HALF").unwrap();
        for x in ha { write!(out, " {}", h(x)).unwrap(); }
        writeln!(out).unwrap();
    }
    for &(a, b) in &[(0.0, 0.3), (-0.2, 0.9), (1.0, 4.0), (-1e-3, 1e-3)] {
        let (lo, hi) = p.range_over((a, b));
        writeln!(out, "{label} RANGE {} {} F4 {} D2 {}", h(lo), h(hi), h(p.fourth_over((a, b))), h(p.derivative_over(2, (a, b)))).unwrap();
    }
    let (lo, hi) = p.range_over_turn();
    writeln!(out, "{label} TURN {} {} NOISE {} TERMS {} SUP {} F4 {} D1 {}", h(lo), h(hi), h(p.noise()), h(p.terms()), h(p.sup()), h(p.fourth_bound()), h(p.derivative_bound(1))).unwrap();
}

#[test]
fn review_9159_r1_dump() {
    let mut out = String::new();
    let centres = [Point3::new(0.0, 0.0, 0.0), Point3::new(3.5, -1.0, 2.0), Point3::new(1e5, -2e4, 7e3), Point3::new(-3e8, 1e8, 2e7)];
    let frames = [(Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)), (Vec3::new(2.0, 2.0, 1.0), Vec3::new(1.0, -2.0, 2.0)), (Vec3::new(-0.3, 0.9, 0.1), Vec3::new(0.7, 0.2, 0.3))];
    for (ci, c) in centres.iter().enumerate() {
        for (fi, (n, u)) in frames.iter().enumerate() {
            for a in [1e-2, 1.0, 37.0, 1e3, 1e6, 1e9] {
                let circ = Curve3::circle(*c, *n, Size::fixture(a), *u);
                dump(&mut out, &format!("circle c{ci} f{fi} a{a:e}"), &circ);
                for ratio in [0.37, 1e-3, 2.5, 1.0] {
                    let semi = (Size::fixture(a), Size::fixture(ratio * a));
                    let e = Curve3::ellipse(*c, *n, semi.0, semi.1, *u).unwrap();
                    dump(&mut out, &format!("ellipse c{ci} f{fi} a{a:e} r{ratio}"), &e);
                    for (si, th) in [1.4, -2.0, 3.0].into_iter().enumerate() {
                        dump(&mut out, &format!("ellipse-seamed{si} c{ci} f{fi} a{a:e} r{ratio}"), &e.seamed_near(th).unwrap());
                    }
                    dump(&mut out, &format!("ellipse-rev c{ci} f{fi} a{a:e} r{ratio}"), &e.reversed().unwrap());
                    let v = Curve3::ellipse_anchored(*c, *n, *u, semi).unwrap();
                    dump(&mut out, &format!("vanch c{ci} f{fi} a{a:e} r{ratio}"), &v);
                    dump(&mut out, &format!("vanch-rev c{ci} f{fi} a{a:e} r{ratio}"), &v.reversed().unwrap());
                }
            }
        }
    }
    let path = std::env::var("R9159_DUMP").unwrap();
    std::fs::write(path, out).unwrap();
}
