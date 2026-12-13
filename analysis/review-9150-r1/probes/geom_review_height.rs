//! Review 9150 r1 probe (same file on head and base): every first-degree
//! reading of `Conic::height_along`, in bits, at f64 and Interval.
use std::fmt::Write as _;

use geom_core::{Bounds, Decide, Interval, Point3, Size, Vec3};

use super::{Circle, Conic, Ellipse, Frame, Held};
use crate::curves::boxes::ArcWindow;

fn b<T: Bounds>(x: T) -> String {
    format!("{:016x}:{:016x}", x.lo().to_bits(), x.hi().to_bits())
}

fn run<T: Decide + Bounds>(tag: &str) -> String {
    let mut out = String::new();
    let frames = [
        Frame::new(
            Point3::new(1.3, -0.7, 0.4),
            Vec3::new(0.5522240050794545, 0.3110026418424273, 0.7735153553621528),
            Vec3::new(0.6816514125372342, -0.702621773621506, -0.20414209516648582),
        ),
        Frame::new(Point3::new(0.5, -1.0, 2.0), Vec3::new(2.0, 2.0, 1.0) / 3.0, Vec3::new(1.0, -2.0, 2.0) / 3.0),
        Frame::new(Point3::new(-0.25, 0.75, 0.5), Vec3::unit_z(), Vec3::unit_x()),
    ];
    let lift = |v: Vec3<f64>| Vec3::new(T::from_f64(v.x), T::from_f64(v.y), T::from_f64(v.z));
    for (fi, frame) in frames.iter().enumerate() {
        let ft = frame.map_scalar(T::from_f64);
        for a in [1e-2, 1.0, 37.0, 1e4, 1e6, 1e9] {
            for ratio in [1.0, 0.3, 2.5] {
                for hold in 0..6 {
                    let phase = [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)];
                    let size = |x: f64| Size::fixture(T::from_f64(x));
                    let circle;
                    let ellipse;
                    let k: &dyn Conic<T> = if hold == 5 {
                        if ratio != 1.0 {
                            continue;
                        }
                        circle = Circle::new(ft, size(a));
                        &circle
                    } else {
                        ellipse = Ellipse {
                            at: ft,
                            held: if hold == 0 {
                                Held::Centre
                            } else {
                                let (c0, s0) = phase[hold - 1];
                                Held::Arc { phase: (T::from_f64(c0), T::from_f64(s0)) }
                            },
                            semi_u: size(a),
                            semi_v: size(a * ratio),
                        };
                        &ellipse
                    };
                    let t0 = if hold == 0 || hold == 5 { 0.7 } else { let (c0, s0): (f64, f64) = phase[hold - 1]; s0.atan2(c0) };
                    let near = frame.origin();
                    for (si, (d, n)) in [
                        (Vec3::new(0.31, -0.22, 0.17), Vec3::new(0.2, 0.9, -0.4)),
                        (Vec3::new(3e-4, 1e-4, -2e-4), Vec3::new(0.0, 0.0, 1.0)),
                        (Vec3::new(40.0, -7.0, 11.0), Vec3::new(-3.0, 0.5, 2.0)),
                        (Vec3::new(0.1, 0.2, 0.3), frame.axis()),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let o = near + d;
                        let ot = Point3::new(T::from_f64(o.x), T::from_f64(o.y), T::from_f64(o.z));
                        let h = k.height_along(ot, lift(n));
                        let key = format!("{tag} f{fi} a{a:e} r{ratio} h{hold} s{si}");
                        let (lo, hi) = h.extremes();
                        let _ = writeln!(out, "{key} swing {} ext {} {} crest {}", b(h.swing()), b(lo), b(hi), b(h.crest()));
                        for e in [0.0, 1e-9, -3e-7, 1e-3, 0.4, -1.3, 2.9, 3.1] {
                            let t = T::from_f64(t0 + e);
                            let at = h.at(t);
                            let _ = writeln!(out, "{key} t{e:e} at {} slope {}", b(at), b(h.slope(t)));
                            // roots at the level this height itself reads, and from the extremes.
                            let level = T::from_f64(at.lo());
                            let r = h.roots(level);
                            let rf = h.roots_from(level, (lo - level, hi - level));
                            let _ = writeln!(out, "{key} t{e:e} roots {} {} from {} {}", b(r[0]), b(r[1]), b(rf[0]), b(rf[1]));
                        }
                        let past = T::from_f64(hi.hi() + 0.5);
                        let r = h.roots(past);
                        let _ = writeln!(out, "{key} past roots {} {}", b(r[0]), b(r[1]));
                        for (w0, w1) in [(-1e-6, 1e-6), (-0.3, 0.9), (-3.0, 3.0), (1.0, 1.0 + 1e-9), (2.0, 4.5)] {
                            let w = ArcWindow::new(T::from_f64(t0 + w0), T::from_f64(t0 + w1));
                            let (elo, ehi) = h.extent(&w);
                            let (xlo, xhi) = k.extent_along(&w, ot, lift(n));
                            let _ = writeln!(out, "{key} w{w0:e} extent {} {} along {} {}", b(elo), b(ehi), b(xlo), b(xhi));
                        }
                        let (p, q) = k.along(lift(n));
                        let _ = writeln!(out, "{key} along {} {}", b(p), b(q));
                    }
                }
            }
        }
    }
    out
}

#[test]
fn review_height_bits() {
    let dir = std::env::var("REVIEW_OUT").unwrap();
    std::fs::write(format!("{dir}/height_f64.txt"), run::<f64>("f")).unwrap();
    std::fs::write(format!("{dir}/height_iv.txt"), run::<Interval>("i")).unwrap();
}
