//! Review 9150-r2: the first-degree readings' bits, one source compiled on
//! main (`Height`) and on the head (`ConicPoly`); prints a digest per
//! scalar. Not a suite row.
#![allow(clippy::all, clippy::pedantic)]
use super::{Conic, Ellipse};
use crate::curves::boxes::ArcWindow;
use crate::{Curve3, Frame};
use geom_core::{Bounds, Interval, Point3, Real, Size, Vec3};

fn conics() -> Vec<Curve3<f64>> {
    let mut v = vec![];
    let s = Point3::new(1.3, -0.7, 0.4);
    for (n, u) in [
        (Vec3::new(2.0, 2.0, 1.0) / 3.0, Vec3::new(1.0, -2.0, 2.0) / 3.0),
        (Vec3::new(0.3, -0.71, 0.2), Vec3::new(0.1, 0.4, 0.9)),
    ] {
        for a in [1e-2, 1.0, 1e3, 1e6, 1e9] {
            v.push(Curve3::circle(s, n, Size::fixture(a), u));
            v.push(Curve3::Ellipse(Ellipse::new(Frame::new(s, n, u), Size::fixture(a), Size::fixture(0.3 * a))));
            let e = Ellipse::anchored(s, n, u, Size::fixture(a), Size::fixture(0.3 * a));
            for r in e.restatements() {
                v.push(Curve3::Ellipse(r));
            }
            v.push(Curve3::Ellipse(e.quarter_turned_where(1.0)));
        }
    }
    v
}

fn h64(acc: &mut u64, x: f64) {
    *acc = acc.wrapping_mul(0x100000001b3).wrapping_add(x.to_bits() ^ 0xcbf29ce484222325);
}

#[test]
fn review_first_degree_bits() {
    let mut per: Vec<(String, u64)> = vec![];
    for (ci, c) in conics().into_iter().enumerate() {
        let k = c.conic().unwrap();
        let ci_ = c.map_scalar(geom_core::lift::Embed);
        let ki = ci_.conic().unwrap();
        for (o, n) in [
            (Point3::new(0.2, 0.1, -0.3), Vec3::new(0.3, 0.1, 1.0)),
            (k.point_at(0.4) + Vec3::new(1e-9, 0.0, 0.0), Vec3::new(0.0, 0.6, 0.8)),
            (k.point_at(0.1), Vec3::new(1.0, 2.0, 3.0)),
        ] {
            let mut acc = 0u64;
            let h = k.height_along(o, n);
            for t in [-2.0, -0.3, 0.0, 1e-7, 0.4, 2.9] {
                h64(&mut acc, h.at(t));
                h64(&mut acc, h.slope(t));
            }
            h64(&mut acc, h.swing());
            let (lo, hi) = h.extremes();
            h64(&mut acc, lo);
            h64(&mut acc, hi);
            for (t0, t1) in [(-0.5, 0.7), (0.0, 1e-6), (1.0, 5.0)] {
                let (a, b) = h.extent(&ArcWindow::new(t0, t1));
                h64(&mut acc, a);
                h64(&mut acc, b);
            }
            h64(&mut acc, h.crest());
            for level in [lo, 0.5 * (lo + hi), hi * 0.999, 0.0] {
                for r in h.roots(level) {
                    h64(&mut acc, r);
                }
                for r in h.roots_from(level, (lo - level, hi - level)) {
                    h64(&mut acc, r);
                }
            }
            // Interval
            let iv = |p: Point3<f64>| Point3::new(Interval::from_f64(p.x), Interval::from_f64(p.y), Interval::from_f64(p.z));
            let ivv = |p: Vec3<f64>| Vec3::new(Interval::from_f64(p.x), Interval::from_f64(p.y), Interval::from_f64(p.z));
            let hi_ = ki.height_along(iv(o), ivv(n));
            let ih = |acc: &mut u64, x: Interval| {
                h64(acc, x.lo());
                h64(acc, x.hi());
            };
            for t in [-2.0, -0.3, 0.0, 1e-7, 0.4, 2.9] {
                let t = Interval::from_f64(t);
                ih(&mut acc, hi_.at(t));
                ih(&mut acc, hi_.slope(t));
            }
            ih(&mut acc, hi_.swing());
            let (ilo, ihi) = hi_.extremes();
            ih(&mut acc, ilo);
            ih(&mut acc, ihi);
            let (a, b) = hi_.extent(&ArcWindow::new(Interval::from_f64(-0.5), Interval::from_f64(0.7)));
            ih(&mut acc, a);
            ih(&mut acc, b);
            ih(&mut acc, hi_.crest());
            for r in hi_.roots(Interval::from_f64(0.0)) {
                ih(&mut acc, r);
            }
            for r in hi_.roots_from(Interval::from_f64(0.0), (ilo, ihi)) {
                ih(&mut acc, r);
            }
            per.push((format!("conic {ci} o/n {o:?}"), acc));
        }
    }
    let mut all = 0u64;
    for (k, v) in &per {
        println!("BITS {k} {v:016x}");
        h64(&mut all, f64::from_bits(*v));
    }
    println!("BITS-ALL {all:016x} over {}", per.len());
}
