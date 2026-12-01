//! DELTA2 probe (E1): the two readings `nearer_by_belly` meets, the belly
//! (`Conic::belly_along`) and the height's own reach `min(hi, −lo)`
//! (`Height::extremes`), for one conic and plane, at `f64` and at
//! `Interval`, the Interval conic built four ways. Prints, per build, how
//! many planes give DISJOINT enclosures (what `meet_readings` panics on),
//! the widths, and at f64 how far the two readings part.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]
use geom::{Conic, Curve3, Ellipse};
use geom_core::{Bounds, Interval, Point3, Real, Vec3};

fn iv(x: f64) -> Interval { <Interval as Real>::from_f64(x) }
fn lp(p: Point3<f64>) -> Point3<Interval> { Point3::new(iv(p.x), iv(p.y), iv(p.z)) }
fn lv(p: Vec3<f64>) -> Vec3<Interval> { Vec3::new(iv(p.x), iv(p.y), iv(p.z)) }
fn fat(x: f64) -> Interval { Interval::from_bounds(x - x.abs() * 2e-16, x + x.abs() * 2e-16) }
fn fv(p: Vec3<f64>) -> Vec3<Interval> { Vec3::new(fat(p.x), fat(p.y), fat(p.z)) }

fn main() {
    let anchor = Point3::new(1.3, -0.7, 0.4);
    let axis = Vec3::new(0.5522240050794545, 0.3110026418424273, 0.7735153553621528);
    let toward = Vec3::new(0.6816514125372342, -0.702621773621506, -0.20414209516648582);
    for a in [1e2_f64, 1e3, 1e6, 1e9] {
        for b in [0.3 * a, 1.04 * a.sqrt()] {
            let e = Ellipse::anchored(anchor, axis, toward, a, b);
            let builds: Vec<(&str, Ellipse<Interval>)> = vec![
                ("lifted (map_scalar)", match Curve3::Ellipse(e).map_scalar(iv) { Curve3::Ellipse(x) => x, _ => unreachable!() }),
                ("anchored at Interval, point inputs", Ellipse::anchored(lp(anchor), lv(axis), lv(toward), iv(a), iv(b))),
                ("anchored at Interval, 1-ulp-wide directions", Ellipse::anchored(lp(anchor), fv(axis), fv(toward), iv(a), iv(b))),
                ("lifted then re-seamed", match Curve3::Ellipse(e.seamed_near(1.5)).map_scalar(iv) { Curve3::Ellipse(x) => x, _ => unreachable!() }),
            ];
            let (n0, u0, v0) = (e.axis(), e.u_ref(), e.v_ref());
            let mut planes = Vec::new();
            for tilt in [0.0, 1e-12, 1e-9, 1e-6, 1e-3, 0.3, 1.2] {
                for (du, dv) in [(1.0, 0.0), (0.0, 1.0), (0.6, -0.8)] {
                    let n = (n0 * f64::cos(tilt) + (u0 * du + v0 * dv) * f64::sin(tilt)).normalize();
                    for off in [0.0, 1e-12, 3e-11, 1e-9, 3e-8, 1e-3, 1.0] {
                        planes.push((anchor + n * off + v0 * 0.3, n));
                        planes.push((anchor - n * off, n));
                    }
                }
            }
            let mut part = 0.0_f64;
            for (o, n) in &planes {
                let belly = e.belly_along(*o, *n);
                let (lo, hi) = e.height_along(*o, *n).extremes();
                part = part.max((belly - hi.min(-lo)).abs());
            }
            println!("a={a:e} b={b:.3e}: f64 belly vs height reach part by up to {part:.3e} m over {} planes (u*a = {:.1e})", planes.len(), 1.1e-16 * a);
            for (name, ei) in &builds {
                let (mut disjoint, mut wb, mut wh, mut worst) = (0, 0.0_f64, 0.0_f64, 0.0_f64);
                let col_point = Bounds::lo(ei.u_ref().x) == Bounds::hi(ei.u_ref().x);
                for (o, n) in &planes {
                    let belly = ei.belly_along(lp(*o), lv(*n));
                    let (lo, hi) = ei.height_along(lp(*o), lv(*n)).extremes();
                    let reach = hi.min(iv(0.0) - lo);
                    wb = wb.max(belly.hi() - belly.lo());
                    wh = wh.max(reach.hi() - reach.lo());
                    let gap = (belly.lo() - reach.hi()).max(reach.lo() - belly.hi());
                    if gap > 0.0 || gap.is_nan() { disjoint += 1; worst = worst.max(gap); }
                }
                println!("    {name}: seam column a point: {col_point}; DISJOINT {disjoint} of {} (worst gap {worst:.2e}); widest belly {wb:.2e}, widest height reach {wh:.2e}", planes.len());
            }
        }
    }
}
