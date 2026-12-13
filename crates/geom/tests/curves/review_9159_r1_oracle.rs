//! review-9159-r1 probe: dump an arc-held ellipse's stored numbers and
//! readings at general phases, judged outside by a 60-digit oracle
//! (oracle_judge.py).
#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]
use geom::{Conic, Curve3, CurveDatum, DatumValue};
use geom_core::{Point3, Size, Vec3};
use std::fmt::Write as _;

fn h(x: f64) -> String { format!("{:016x}", x.to_bits()) }
fn hv(v: Vec3<f64>) -> String { format!("{} {} {}", h(v.x), h(v.y), h(v.z)) }
fn hp(p: Point3<f64>) -> String { format!("{} {} {}", h(p.x), h(p.y), h(p.z)) }

fn poly(out: &mut String, tag: &str, p: &geom::ConicPoly<f64>, ts: &[f64]) {
    for &t in ts {
        let j = p.jet_at(t);
        write!(out, "{tag} JET {}", h(t)).unwrap();
        for r in j { write!(out, " {} {}", h(r.value), h(r.error)).unwrap(); }
        writeln!(out).unwrap();
        let ha = p.half_angle_about(t);
        write!(out, "{tag} HALF {}", h(t)).unwrap();
        for x in ha { write!(out, " {}", h(x)).unwrap(); }
        writeln!(out).unwrap();
    }
    for &(a, b) in &[(0.0, 0.3), (-0.2, 0.9), (1.0, 4.0), (-1e-3, 1e-3), (-1e-6, 2e-6), (2.9, 3.4)] {
        let (lo, hi) = p.range_over((a, b));
        writeln!(out, "{tag} RANGE {} {} {} {}", h(a), h(b), h(lo), h(hi)).unwrap();
    }
    let (lo, hi) = p.range_over_turn();
    writeln!(out, "{tag} TURN {} {} {} {}", h(lo), h(hi), h(p.noise()), h(p.terms())).unwrap();
}

#[test]
fn review_9159_r1_oracle_dump() {
    let mut out = String::new();
    let anchors = [Point3::new(3.5, -1.0, 2.0), Point3::new(1e3, 2e3, -5e2), Point3::new(1e6, -3e5, 2e5), Point3::new(3e9, 1e9, -2e9)];
    let frames = [(Vec3::new(2.0, 2.0, 1.0), Vec3::new(1.0, -2.0, 2.0)), (Vec3::new(-0.3, 0.9, 0.1), Vec3::new(0.7, 0.2, 0.3))];
    let pi = std::f64::consts::PI;
    let phases = [0.0, 0.45, 0.927_295_218_001_612_2, pi / 2.0 - 1e-6, pi / 2.0, 1.85, pi - 1e-7, pi, -2.6, -pi / 2.0 + 1e-9, 1e-8];
    let base_ts = [1e-9, 3e-7, 1e-5, 1e-3, 0.03, 0.2, 0.5, 0.9, 1.5, 2.5, 3.1, pi, 4.0, 6.0, 2.0 * pi, 6.3];
    let ts: Vec<f64> = base_ts.iter().flat_map(|&t| [t, -t]).chain([0.0]).collect();
    let poly_ts = [0.0, 1e-9, -1e-5, 1e-3, -0.2, 0.9, 2.5, -pi, 6.0];
    let mut id = 0usize;
    for anchor in anchors {
        for (n, toward) in frames {
            for a in [1.0, 1e2, 1e4, 1e6] {
                for ratio in [0.37, 1e-3, 1.0, 2.5] {
                    for th0 in phases {
                        let (s0, c0) = f64::sin_cos(th0);
                        let semi = (Size::fixture(a), Size::fixture(ratio * a));
                        let c = Curve3::ellipse_anchored_at(anchor, n, toward, semi, (c0, s0)).unwrap();
                        let k = c.conic().unwrap();
                        let pt = |x| match c.data().named(x) { Some(DatumValue::Point(p)) => p, o => panic!("{o:?}") };
                        let dir = |x| match c.data().named(x) { Some(DatumValue::Direction(v)) => v, o => panic!("{o:?}") };
                        let sz = |x| match c.data().named(x) { Some(DatumValue::Held(v)) => v, o => panic!("{o:?}") };
                        let ph = dir(CurveDatum::Phase);
                        let (bu, bv) = k.plane_basis();
                        id += 1;
                        let tag = format!("E{id}");
                        writeln!(out, "{tag} STORED {} {} {} {} {} {} {} {} {}", hp(pt(CurveDatum::Anchor)), hv(dir(CurveDatum::Axis)), hv(bu), hv(bv),
                            h(sz(CurveDatum::SemiU)), h(sz(CurveDatum::SemiV)), h(ph.x), h(ph.y), h(th0)).unwrap();
                        writeln!(out, "{tag} SPD {} {}", h(k.speed_lo()), h(k.speed_hi())).unwrap();
                        for &t in &ts {
                            let p = k.point_at(t);
                            let rp = k.running_point(t);
                            writeln!(out, "{tag} PT {} {} {} {} {} {} {} {} {} {}", h(t), hp(p), hv(k.derivative_at(t)), hv(k.second_derivative_at(t)),
                                h(k.azimuth(p).near(t)), h(k.speed_at(t)), h(rp[0].error), h(rp[1].error), h(rp[2].error),
                                h(k.readback_length((0.0, t)) ), ).unwrap();
                            writeln!(out, "{tag} REACH {} {}", h(t), h(k.summand_reach((0.0, t)))).unwrap();
                        }
                        let mf = k.major_frame();
                        writeln!(out, "{tag} MAJOR {} {} {} {}", h(mf.major), h(mf.minor), hv(mf.major_dir), h(mf.phase)).unwrap();
                        let (sa, sb) = k.semi_diameters();
                        writeln!(out, "{tag} SEMID {} {} {}", hv(sa), hv(sb), hp(k.center())).unwrap();
                        let ax = dir(CurveDatum::Axis);
                        let ns = [Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.3, -0.7, 0.2), ax + Vec3::new(1e-6, 2e-6, -1e-6), bu * 0.3 + ax];
                        let os = [Point3::origin(), anchor + Vec3::new(0.1, -0.2, 0.05), anchor + bu * (0.5 * a)];
                        for (ni, nn) in ns.iter().enumerate() {
                            for (oi, o) in os.iter().enumerate() {
                                let hpoly = k.height_along(*o, *nn);
                                let t2 = format!("{tag} H {ni} {oi}");
                                writeln!(out, "{t2} ARGS {} {}", hp(*o), hv(*nn)).unwrap();
                                poly(&mut out, &t2, &hpoly, &poly_ts);
                                let (rlo, rhi) = hpoly.extremes_rounded();
                                let (pp, qq) = hpoly.pair();
                                writeln!(out, "{t2} EXT {} {} {} {} {} {}", h(rlo.value), h(rlo.error), h(rhi.value), h(rhi.error), h(pp), h(qq)).unwrap();
                            }
                        }
                        let pos = k.position();
                        let wax = geom_core::UnitVec3::squared(Vec3::new(0.2, 0.3, 0.9));
                        for (oi, o) in os.iter().enumerate() {
                            for (ai, axis) in [None, Some(wax)].into_iter().enumerate() {
                                let sq = pos.squared_distance(*o, axis);
                                let t2 = format!("{tag} SQ {ai} {oi}");
                                let w = axis.map_or(Vec3::new(0.0, 0.0, 0.0), |w| w.get());
                                writeln!(out, "{t2} ARGS {} {}", hp(*o), hv(w)).unwrap();
                                poly(&mut out, &t2, &sq, &poly_ts);
                                let (first, amp, rest) = sq.split_second();
                                writeln!(out, "{t2} SPLIT {} {}", h(amp), h(rest)).unwrap();
                                for &t in &poly_ts {
                                    let v = first.value_at(t);
                                    writeln!(out, "{t2} SPLIT1 {} {} {}", h(t), h(v.value), h(v.error)).unwrap();
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    std::fs::write(std::env::var("R9159_ORACLE").unwrap(), out).unwrap();
}
