//! Review probes for PR 10779: poses its table does not have.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::PI;

use crate::line_contact_support::{circle, rect, tol};
use crate::r3_probes::*;
use geom_core::{Affine3, Point3, UnitVec3, Vec3};
use profile::SketchPlane;
use sweep::test_support::{extruded, sketch_from_axes};
use topo::BooleanResult;

fn boss(y: f64, z: f64, r: f64, at: f64) -> S {
    let p = sketch_from_axes(
        Point3::new(1.0, y, z),
        Vec3::unit_y(),
        Vec3::unit_z(),
        tol(),
    );
    done(extruded(p, vec![circle((0.0, 0.0), r, at)], 1.0, tol()))
}
fn both(what: &str, got: Result<BooleanResult<f64>, topo::BooleanError>) -> Option<S> {
    match got {
        Ok(BooleanResult::Body(r)) => Some(r.body),
        Ok(_) => {
            println!("== {what}: EMPTY");
            None
        }
        Err(e) => {
            println!(
                "== {what}: REFUSES {}",
                format!("{e:?}").chars().take(220).collect::<String>()
            );
            None
        }
    }
}
/// Two caps on one merged wall, one above the other, and one each side.
#[test]
fn r5_two_caps() {
    for (w, s) in [("on", ON), ("off", OFF)] {
        for (r, at) in [("rim off", 0.0), ("rim on", PI / 2.0)] {
            let one = boss(0.0, 0.25, 0.15, at);
            let two = boss(0.0, 0.7, 0.2, at);
            let name = format!("two caps {w} {r}");
            let Some(u) = both(&name, topo::union(&seamed(s), &one, tol())) else {
                continue;
            };
            seams_on(&name, &u, &two, Z(), (0.5, 0.9));
        }
    }
}
/// An annular cap: two stretches on one seam, two rims.
#[test]
fn r5_annular() {
    for (w, s) in [("on", ON), ("off", OFF)] {
        let p = sketch_from_axes(
            Point3::new(1.0, 0.0, 0.5),
            Vec3::unit_y(),
            Vec3::unit_z(),
            tol(),
        );
        let b = done(extruded(
            p,
            vec![circle((0.0, 0.0), 0.35, 0.0), circle((0.0, 0.0), 0.15, 0.3)],
            1.0,
            tol(),
        ));
        seams_on(&format!("annular {w}"), &seamed(s), &b, Z(), (0.65, 0.85));
    }
}
/// A cap of a block with a slot up from below: a cut across the legs
/// leaves the cap in pieces on one side.
#[test]
fn r5_legs() {
    for (w, s) in [("on", ON), ("off", OFF)] {
        let l = |x0: f64, x1: f64| {
            let p = |y: f64, z: f64| (geom_core::Point2::new(y, z), profile::Segment::Line);
            profile::RawLoop::new([
                p(-0.6, 0.1),
                p(x0, 0.1),
                p(x0, 0.6),
                p(x1, 0.6),
                p(x1, 0.1),
                p(0.6, 0.1),
                p(0.6, 0.9),
                p(-0.6, 0.9),
            ])
        };
        for (o, x0, x1) in [("leg on", 0.1, 0.3), ("slot on", -0.1, 0.2)] {
            let at = sketch_from_axes(
                Point3::new(1.0, 0.0, 0.0),
                Vec3::unit_y(),
                Vec3::unit_z(),
                tol(),
            );
            let b = done(extruded(at, vec![l(x0, x1)], 0.8, tol()));
            let range = if o == "leg on" {
                (0.1, 0.9)
            } else {
                (0.6, 0.9)
            };
            seams_on(&format!("legs {o} {w}"), &seamed(s), &b, Z(), range);
        }
    }
}
/// An elliptic cap: a slanted round bar cut at `x = 1`.
#[test]
fn r5_ellipse() {
    let a = Vec3::new(1.0, 0.2, 0.3).normalize();
    let u = Vec3::unit_y().cross(a).normalize();
    let v = a.cross(u);
    for (w, s) in [("on", ON), ("off", OFF)] {
        for at in [0.0, 0.7] {
            let p = sketch_from_axes(Point3::new(1.0, 0.0, 0.5) + a * -1.0, u, v, tol());
            let bar = done(extruded(p, vec![circle((0.0, 0.0), 0.25, at)], 2.0, tol()));
            let keep = done(extruded(
                sketch_from_axes(
                    Point3::new(1.0, 0.0, 0.0),
                    Vec3::unit_y(),
                    Vec3::unit_z(),
                    tol(),
                ),
                vec![rect(-3.0, -3.0, 3.0, 3.0)],
                5.0,
                tol(),
            ));
            let Some(b) = both("bar", topo::intersect(&bar, &keep, tol())) else {
                continue;
            };
            let k = 0.25 * (1.0f64 / (1.0 - a.z * a.z)).sqrt();
            seams_on(
                &format!("ellipse {w} {at}"),
                &seamed(s),
                &b,
                Z(),
                (0.5 - k, 0.5 + k),
            );
        }
    }
}
/// Point touches of a seam: a rim tangent to the ruling, crossed rods, and
/// the same beside a line touch of the same wall.
#[test]
fn r5_points() {
    for (w, s) in [("on", ON), ("off", OFF)] {
        for (o, y, r) in [("tangent rim", 0.3, 0.3), ("tangent rim small", -0.1, 0.1)] {
            for at in [0.0, PI / 2.0, 1.0] {
                seams_on(
                    &format!("point {o} {w} {at:.1}"),
                    &seamed(s),
                    &boss(y, 0.5, r, at),
                    Z(),
                    (0.3, 0.7),
                );
            }
        }
        for at in [ON, PI] {
            // A rod along y touching the wall at one point.
            let p = sketch_from_axes(
                Point3::new(1.3, -2.0, 0.5),
                Vec3::unit_z(),
                Vec3::unit_x(),
                tol(),
            );
            let rod = done(extruded(
                p,
                vec![circle((0.0, 0.0), 0.3, at - PI / 2.0)],
                4.0,
                tol(),
            ));
            seams_on(
                &format!("crossed rods {w} {at:.1}"),
                &seamed(s),
                &rod,
                Z(),
                (0.3, 0.7),
            );
            let name = format!("rod and boss {w} {at:.1}");
            let small = boss(0.0, 0.1, 0.08, 0.0);
            let Some(u) = both(&name, topo::union(&seamed(s), &small, tol())) else {
                continue;
            };
            seams_on(&name, &u, &rod, Z(), (0.3, 0.7));
        }
    }
}
/// A block and a boss on a cone's ruling, the cone's seam on it and off.
#[test]
fn r5_cone() {
    let l = cone_line();
    let m = l.d.cross(l.n);
    let frame = |o: Point3<f64>| {
        // u x v = n
        sketch_from_axes(o, m, m.cross(l.n) * -1.0, tol())
    };
    for (w, turn) in [
        ("off", 0.0),
        ("on -", -0.7),
        ("on +", 0.7),
        ("on pi", PI - 0.7),
    ] {
        let spin = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn);
        let c = done(
            topo::transform_rigid(&cone(), &geom_core::test_support::rigid(&spin, tol())).unwrap(),
        );
        for at in [0.0, PI / 2.0] {
            let b = done(extruded(
                frame(l.o + l.d * 0.5),
                vec![circle((0.0, 0.0), 0.2, at)],
                0.6,
                tol(),
            ));
            seams_on(&format!("cone boss {w} {at:.1}"), &c, &b, l, (0.3, 0.7));
        }
    }
}
/// The end of a touch kept alone, by an op with one side.
#[test]
fn r5_end_alone() {
    let l = Z();
    let (d, n, m) = (l.d, l.n, l.d.cross(l.n));
    for (w, s) in [("on", ON), ("off", OFF)] {
        for at in [0.0, PI / 2.0] {
            let b = boss(0.0, 0.5, 0.3, at);
            for (o, p, q) in [("ab", &seamed(s), &b), ("ba", &b, &seamed(s))] {
                let Some(u) = both("u", topo::union(p, q, tol())) else {
                    continue;
                };
                for (z, up) in [(0.8, 1.0), (0.2, -1.0), (0.8, -1.0)] {
                    for (kn, k) in [
                        ("m", d + m),
                        ("m small", d + m * 0.3),
                        ("mn", d + m * 0.7 + n * 0.3),
                        ("n", d + n * 0.5),
                        ("steep", d * 0.1 + m),
                        ("level", d),
                    ] {
                        let name = format!("end {w} {at:.1} {o} z{z} {up} {kn}");
                        let t = half(l, z, k * up);
                        say(&format!("{name} meet"), topo::intersect(&u, &t, tol()), l);
                        let t = half(l, z, k * -up);
                        say(&format!("{name} less"), topo::subtract(&u, &t, tol()), l);
                        split(&format!("{name} split"), &u, l, z, k);
                    }
                }
            }
        }
    }
}
/// The carry's cost: many seams each recorded in a face, a split that
/// merges none, and one that merges all.
#[test]
fn r5_cost() {
    for n in [4, 8, 16] {
        let rack = done(extruded(
            SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.0)),
            vec![rect(-1.0, 1.0, f64::from(n) * 3.0, 2.0)],
            1.0,
            tol(),
        ));
        let mut u = rack;
        for i in 0..n {
            let c = done(extruded(
                SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.0)),
                vec![circle((f64::from(i) * 3.0, 0.0), 1.0, PI / 2.0)],
                1.0,
                tol(),
            ));
            u = both("cost", topo::union(&u, &c, tol())).unwrap();
        }
        for (w, k) in [
            ("level", Vec3::unit_z()),
            ("tilt", Vec3::new(0.0, 0.3, 1.0)),
            ("beside", Vec3::unit_x()),
        ] {
            let o = if w == "beside" {
                Point3::new(1.5, 0.0, 0.0)
            } else {
                Point3::new(0.0, 1.0, 0.5)
            };
            let plane = topo::splitting::SplitPlane {
                origin: o,
                normal: UnitVec3::squared(k),
            };
            let start = std::time::Instant::now();
            let got = topo::split(&u, &plane, tol());
            println!(
                "COST n={n} rows={} {w}: {:?} {}",
                u.records().rows().len(),
                start.elapsed(),
                got.map_or_else(
                    |e| format!("{e:?}").chars().take(200).collect::<String>(),
                    |_| "ok".into()
                )
            );
        }
    }
}
