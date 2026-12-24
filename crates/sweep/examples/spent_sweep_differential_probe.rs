//! **A differential probe of the stops that say a floor or a cap**: seeded
//! poses printed one a line, so that two builds' outputs compare with
//! `diff`. `sect N SEED` prints pair sections of near-tangent cylinders and
//! cones, `bool N SEED` and `bsp N SEED` Booleans (crossed and near-tangent
//! solids, spline walls; nested walls a few bands apart), `clr N SEED`
//! clearances and embeddings at tight budgets, `march 0 0` the cone door
//! where the ruling sweep is spent.
//!
//! `cargo run -p sweep --example spent_sweep_differential_probe -- bsp 24 9`
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom::Surface;
use geom_brep::{ExtentBall, SectionRead};
use geom_core::{Affine3, Band, Interval, Point2, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::test_support::{
    brick, cylinder_of_arcs_at, cylinder_of_arcs_in, finished, loft_prism, lofted_cylinder,
};
use topo::clearance::{Budgets, Side, min_separation};
use topo::{Body, BooleanOp, SweepStrategy, boolean_op_with};
struct R(u64);
impl R {
    fn n(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.n()
    }
    fn l(&mut self, a: f64, b: f64) -> f64 {
        let s = if self.n() < 0.5 { -1.0 } else { 1.0 };
        s * (self.r(a.ln(), b.ln())).exp()
    }
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn cyl(o: Point3<f64>, ax: Vec3<f64>, r: f64) -> Surface<f64> {
    let a = ax.normalize();
    Surface::Cylinder {
        frame: geom::Frame::new(o, a, a.orthonormal_basis().0),
        radius: geom::Radius::fixture(r, Tol::witness()),
    }
}
fn cone(o: Point3<f64>, ax: Vec3<f64>, h: f64) -> Surface<f64> {
    let a = ax.normalize();
    Surface::Cone {
        frame: geom::Frame::new(o, a, a.orthonormal_basis().0),
        half_angle: geom::HalfAngle::fixture(h),
    }
}
fn sect(tag: &str, a: &Surface<f64>, b: &Surface<f64>, ball: ExtentBall<f64>) {
    let s = catch_unwind(AssertUnwindSafe(|| {
        match geom_brep::pair_section(a, b, Some(ball), None::<geom_core::NoLane>, band()) {
            Ok(SectionRead::Built(s)) => format!("OK {:?} | {:?}", s.counted(), s.decided()),
            Ok(SectionRead::Elsewhere(d)) => format!("ELSE {d:?}"),
            Err(e) => format!("ERR {e:?} ## {e}"),
        }
    }))
    .unwrap_or("PANIC".into());
    println!("SECT {tag} {s}");
}
fn sections(n: usize, seed: u64) {
    let mut g = R(seed);
    for i in 0..n {
        let tilt = if g.n() < 0.3 {
            g.r(-1.2, 1.2)
        } else {
            g.l(1e-9, 0.5)
        };
        let ax = Vec3::new(tilt.sin(), g.l(1e-10, 1e-2), tilt.cos());
        let r = if g.n() < 0.2 {
            g.r(10.0, 300.0)
        } else {
            g.r(0.3, 3.0)
        };
        let off = g.l(1e-10, 1e-1);
        let k = i % 3;
        let (a, b) = match k {
            0 => (cyl(Point3::origin(), Vec3::unit_z(), r), {
                let r2 = g.r(0.2, 1.0) * r;
                let d = if g.n() < 0.5 { r + r2 } else { r - r2 } + off;
                cyl(Point3::new(d, 0.0, 0.0), ax, r2)
            }),
            1 => {
                let r2 = g.r(0.1, 1.0);
                let h = g.r(0.2, 1.2);
                let d = (1.0 + 0.0) * h.tan() + off + if g.n() < 0.5 { r2 } else { -r2 };
                (
                    cone(Point3::origin(), Vec3::unit_z(), h),
                    cyl(Point3::new(d, 0.0, 1.0), ax, r2),
                )
            }
            _ => {
                let h = g.r(0.2, 1.2);
                let h2 = g.r(0.2, 1.2);
                (
                    cone(Point3::origin(), Vec3::unit_z(), h),
                    cone(Point3::new(g.r(-1.0, 1.0), off, g.r(0.0, 2.0)), ax, h2),
                )
            }
        };
        let c = match k {
            0 => Point3::new(r, 0.0, 0.0),
            1 => Point3::new(0.5, 0.0, 1.0),
            _ => Point3::origin(),
        };
        let ball = ExtentBall::fixture(c, g.r(0.5, 4.0));
        if std::env::var("PROBE_IDX").is_ok_and(|x| x == i.to_string()) {
            println!("POSE {a:?}\n{b:?}\n{ball:?}");
        }
        sect(&format!("{i} k{k}"), &a, &b, ball);
        if i % 4 == 0 {
            sect(&format!("{i}r k{k}"), &b, &a, ball);
        }
    }
    let z = band().zero();
    for (r, gap) in [(100.0, 20.0), (100.0, 40.0), (1000.0, 200.0)] {
        let t = 0.45 * z;
        sect(
            &format!("wide {r} {gap}"),
            &cyl(Point3::origin(), Vec3::unit_z(), r),
            &cyl(
                Point3::origin(),
                Vec3::new(t.sin(), 0.0, t.cos()),
                r + gap * z,
            ),
            ExtentBall::fixture(Point3::new(r, 0.0, 0.0), 1.0),
        );
    }
}
fn pose(b: &Body<f64>, m: Affine3<f64>) -> Body<f64> {
    topo::transform_rigid(b, &geom_core::test_support::rigid(&m, Tol::witness())).unwrap()
}
fn boole(tag: &str, a: &Body<f64>, b: &Body<f64>) {
    let t = Tol::witness();
    let r = catch_unwind(AssertUnwindSafe(|| {
        let (a, b) = (finished("a", a.clone(), t), finished("b", b.clone(), t));
        let mut out = Vec::new();
        for (n, op) in [
            ("U", BooleanOp::Union),
            ("I", BooleanOp::Intersect),
            ("D", BooleanOp::Subtract),
        ] {
            out.push(
                match boolean_op_with(op, &a, &b, SweepStrategy::Realized, t) {
                    Ok(r) => match sweep::test_support::rims::RealizedBody::of(r) {
                        None => format!("{n} EMPTY"),
                        Some(m) => format!(
                            "{n} f{} e{} v{} {:?}",
                            m.body.faces().count(),
                            m.body.edges().count(),
                            m.body.vertices().count(),
                            m.body.points().fold(0u64, |h, (_, p)| h.rotate_left(5)
                                ^ p.x.to_bits()
                                ^ p.y.to_bits().rotate_left(9)
                                ^ p.z.to_bits().rotate_left(21))
                        ),
                    },
                    Err(e) => format!(
                        "{n} ERR {} ## st={:?} ## {e}",
                        format!("{e:?}").chars().take(400).collect::<String>(),
                        e.refusal()
                    ),
                },
            );
        }
        out.join(" || ")
    }))
    .unwrap_or("PANIC".into());
    println!("BOOL {tag} {r}");
}
fn booles(n: usize, seed: u64) {
    let t = Tol::witness();
    let mut g = R(seed);
    for i in 0..n {
        if i > 0 && false {}
        let r = g.r(0.4, 1.0);
        let k = i % 4;
        let b = cylinder_of_arcs_at(3, r, Point2::new(0.0, 0.0), -2.5, 5.0, t);
        let tilt = if g.n() < 0.5 {
            g.l(1e-8, 1e-2)
        } else {
            g.r(0.2, 1.3)
        };
        let m = |x: f64| {
            Affine3::translation(Vec3::new(x, 0.0, 1.0))
                * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), tilt)
        };
        let off = g.l(1e-9, 1e-2);
        match k {
            0 => {
                let a = cylinder_of_arcs_at(3, 1.0, Point2::new(0.0, 0.0), 0.0, 2.0, t);
                boole(&format!("{i} cc"), &a, &pose(&b, m(1.0 + r + off)))
            }
            1 => {
                let a = cylinder_of_arcs_at(3, 1.0, Point2::new(0.0, 0.0), 0.0, 2.0, t);
                boole(&format!("{i} cx"), &a, &pose(&b, m(0.3 * r)))
            }
            2 => {
                let a = lofted_cylinder(2.0, t);
                let q = brick((0.2, 1.0 + off), (-0.7, 0.6), (-0.5, 1.3), t);
                boole(
                    &format!("{i} lb"),
                    &a,
                    &pose(
                        &q,
                        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), tilt * 0.3),
                    ),
                )
            }
            _ => {
                let a = loft_prism(t);
                let q = brick((-0.4, 0.5), (-0.3, 3.0), (0.4, 1.1), t);
                boole(
                    &format!("{i} pb"),
                    &a,
                    &pose(
                        &q,
                        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), tilt),
                    ),
                )
            }
        }
    }
}
fn bsp(n: usize, seed: u64) {
    let t = Tol::witness();
    let mut g = R(seed);
    let z = band().zero();
    for i in 0..n {
        let r1 = if i % 3 == 0 { 100.0 } else { g.r(1.0, 5.0) };
        let gap = g.r(11.0, 200.0) * z;
        let r2 = if i % 2 == 0 {
            r1 - gap
        } else {
            g.r(0.6, 0.95) * r1
        };
        let d = r1 - r2 - gap;
        let tilt = g.l(0.1 * z, 3.0 * z);
        let a = cylinder_of_arcs_at(3, r1, Point2::new(0.0, 0.0), 0.0, 2.0, t);
        let b = cylinder_of_arcs_at(3, r2, Point2::new(d, 0.0), 0.5, 1.0, t);
        let b = match catch_unwind(AssertUnwindSafe(|| {
            pose(
                &b,
                Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), tilt),
            )
        })) {
            Ok(b) => b,
            Err(_) => {
                println!("BOOL {i} posefail");
                continue;
            }
        };
        boole(
            &format!("{i} sp r{r1:.3} r2{r2:.3} gap{gap:.2e} tilt{tilt:.2e}"),
            &a,
            &b,
        );
    }
}
fn clear(n: usize, seed: u64) {
    let t = Tol::witness();
    let mut g = R(seed);
    for i in 0..n {
        let gap = [1e-15, 1e-10, 3e-9, 1e-6, 1e-3, 0.2][i % 6] * g.r(0.8, 1.2);
        let a = cylinder_of_arcs_in::<Interval>(3, 1.0, Point2::new(0.0, 0.0), 0.0, 1.0, t);
        let b = cylinder_of_arcs_in::<Interval>(
            2,
            0.5,
            Point2::new(1.5 + gap, 0.0),
            g.r(-0.5, 0.5),
            1.0,
            t,
        );
        let bd = Budgets {
            max_cell_depth: [0, 3, 6, 12, 30, 60][(i / 6) % 6],
            max_cell_pairs: [40, 400, 4000][i % 3],
        };
        let s = catch_unwind(AssertUnwindSafe(|| {
            let fs = |b: &Body<Interval>| b.faces().map(|(k, _)| k).collect::<Vec<_>>();
            let x = min_separation(
                &Side {
                    body: &a,
                    faces: fs(&a),
                },
                &Side {
                    body: &b,
                    faces: fs(&b),
                },
                false,
                band(),
                bd,
            );
            format!("{x:?}")
        }))
        .unwrap_or("PANIC".into());
        println!("CLR {i} {gap:e} {bd:?} {s}");
        if i % 6 == 0 {
            let f = finished("a", a.clone(), t);
            let fs = f.faces().map(|(k, _)| k).collect();
            let e = topo::clearance::embedded(&f.geometric(), fs, band(), bd);
            println!("EMB {i} {bd:?} {e:?}");
        }
    }
}
fn march() {
    // cone_ruled_ssi on a spent sweep
    use geom_brep::ssi::{SsiDomain, cone_ruled_ssi};
    let mut g = R(77);
    let mut hit = 0;
    for i in 0..60000 {
        if hit >= 6 {
            break;
        }
        let h = g.r(0.2, 1.2);
        let r2 = g.r(0.1, 1.0);
        let off = g.l(1e-10, 1e-4);
        let tilt = g.l(1e-9, 1e-2);
        let a = cone(Point3::origin(), Vec3::unit_z(), h);
        let b = cyl(
            Point3::new(h.tan() + off + r2, 0.0, 1.0),
            Vec3::new(h.tan() + tilt, g.l(1e-10, 1e-2), 1.0),
            r2,
        );
        let ball = ExtentBall::fixture(Point3::new(0.5, 0.0, 1.0), 2.0);
        let e = match geom_brep::pair_section(&a, &b, Some(ball), None::<geom_core::NoLane>, band())
        {
            Err(e) => e,
            _ => continue,
        };
        let s = format!("{e:?}");
        if !(s.contains("SweepSpent")
            || std::env::var("PROBE_IDX").is_ok_and(|x| x.split(',').any(|y| y == i.to_string())))
        {
            continue;
        }
        hit += 1;
        println!("POSE {i} h={h:?} r2={r2:?} off={off:?} tilt={tilt:?} b={b:?}");
        for (hx, ex) in [(3.0, 1.0), (1e-3, 1e-3)] {
            let d = SsiDomain {
                center: Point3::new(h.tan(), 0.0, 1.0),
                half_extent: hx,
                extent: ex,
                floor_scale: 1.0,
            };
            let x = cone_ruled_ssi(&a, &b, ball, d, band());
            match x {
                Ok(_) => println!("MARCH {i} ok"),
                Err(x) => println!("MARCH {i} dom{hx:e} sect={s} -> {x:?} ## {x}"),
            }
        }
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let n: usize = a[2].parse().unwrap();
    let s: u64 = a[3].parse().unwrap();
    std::panic::set_hook(Box::new(|i| eprintln!("{i}")));
    match a[1].as_str() {
        "sect" => sections(n, s),
        "bool" => booles(n, s),
        "clr" => clear(n, s),
        "bsp" => bsp(n, s),
        _ => march(),
    }
}
