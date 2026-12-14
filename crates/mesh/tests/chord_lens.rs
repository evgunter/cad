//! Scratch probes for the chord's lens (not for commit as is).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, RawLoop as _, SketchPlane};
use sweep::{Revolution, revolve};

use crate::common::{axis_y, validated};

fn turned(pts: &[(f64, f64)]) -> topo::AtRestBody<f64> {
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
}

fn plate(loops: Vec<ProfileLoop<f64>>, depth: f64) -> topo::AtRestBody<f64> {
    let vp = Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .expect("the plate validates");
    let extrusion = sweep::Extrusion::Distance {
        depth,
        side: sweep::ExtrudeSide::Along,
    };
    sweep::extrude(&vp, extrusion, Tol::witness())
        .expect("the plate extrudes")
        .body
}

fn disc() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(1.0, 0.0), 1.0),
        (Point2::new(-1.0, 0.0), 1.0),
    ])
}

fn hole(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx + r, cy), -1.0),
        (Point2::new(cx - r, cy), -1.0),
    ])
}

fn revolved_about(axis: Vec3<f64>, corners: &[(f64, f64)]) -> topo::AtRestBody<f64> {
    let axis = axis * (1.0 / axis.norm());
    let seed = if axis.z.abs() < 0.9 {
        Vec3::new(0.0, 0.0, 1.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    };
    let u = seed.cross(axis);
    let u = u * (1.0 / u.norm());
    let frame = RigidMotion::squared(Point3::origin(), u.cross(axis), u);
    let profile = ProfileLoop::polygon(corners.iter().map(|&(x, y)| Point2::new(x, y)));
    let vp = Profile::new(SketchPlane::from_frame(frame), vec![profile])
        .validate(Tol::witness())
        .expect("the profile validates");
    let about = sweep::RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    revolve(&vp, about, Revolution::Full, Tol::witness())
        .expect("the profile revolves")
        .body
}

fn boolean(
    op: topo::BooleanOp,
    a: topo::AtRestBody<f64>,
    b: topo::AtRestBody<f64>,
) -> Result<topo::AtRestBody<f64>, String> {
    topo::boolean_op_with(op, &a, &b, topo::SweepStrategy::Realized, Tol::witness())
        .map_err(|e| format!("{e:?}"))
        .and_then(|r| {
            r.body()
                .map(|b| b.body.clone())
                .ok_or_else(|| "empty".to_string())
        })
}

fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> topo::AtRestBody<f64> {
    topo::test_support::finished(
        "brick",
        sweep::test_support::brick::<f64>(x, y, z, Tol::witness()),
        Tol::witness(),
    )
}

fn report(what: &str, body: &topo::AtRestBody<f64>, deltas: &[f64]) {
    for &d in deltas {
        match mesh::tessellate(body, d, Tol::witness()) {
            Ok(m) => {
                let check = mesh::validate::check_mesh(&m);
                let vol = mesh::validate::signed_volume(&m);
                eprintln!(
                    "PROBE {what} δ {d}: Ok tris {} check {check:?} vol {vol:.6}",
                    m.patches.iter().map(|p| p.triangles.len()).sum::<usize>()
                );
            }
            Err(e) => eprintln!("PROBE {what} δ {d}: Err {e:?}"),
        }
    }
}

fn sweep40() -> Vec<f64> {
    let mut v: Vec<f64> = (0..40)
        .map(|i| 1e-3 * (2.0f64 / 1e-3).powf(f64::from(i) / 39.0))
        .collect();
    v.extend([0.0728, 0.075]);
    v
}

#[test]
#[ignore = "probe"]
fn probe_frustum_and_ring() {
    let f = turned(&[(0.5, 0.0), (0.95, 0.0), (1.0, 0.01), (1.0, 0.5), (0.5, 0.5)]);
    report("frustum", &f, &sweep40());
    for h in [0.0225, 0.0231, 0.024] {
        let f = turned(&[(0.5, 0.0), (0.95, 0.0), (1.0, h), (1.0, 0.5), (0.5, 0.5)]);
        report(&format!("frustum h{h}"), &f, &[0.0728, 0.075]);
    }
    let r = turned(&[
        (0.5, 0.0),
        (0.95, 0.0),
        (0.95, 0.3),
        (1.0, 0.3),
        (1.0, 0.5),
        (0.5, 0.5),
    ]);
    report("ring", &r, &sweep40());
}

#[test]
#[ignore = "probe"]
fn probe_discs() {
    let a = 22.5f64.to_radians();
    for at in [0.97, 0.90] {
        let b = plate(vec![disc(), hole(at * a.cos(), at * a.sin(), 0.01)], 0.1);
        report(&format!("disc hole {at}"), &b, &[1e9, 1.0, 0.1, 0.01]);
    }
}

#[test]
#[ignore = "probe"]
fn probe_steep_oblique_cylinder() {
    for tilt in [60.0f64, 75.0, 85.0] {
        let t = tilt.to_radians();
        let axis = Vec3::new(t.sin(), 0.0, t.cos());
        let cyl = revolved_about(axis, &[(0.0, -3.0), (0.5, -3.0), (0.5, 3.0), (0.0, 3.0)]);
        let cut = boolean(
            topo::BooleanOp::Subtract,
            cyl,
            brick((-9.0, 9.0), (-9.0, 9.0), (0.1, 9.0)),
        );
        match cut {
            Ok(b) => report(&format!("oblique {tilt}"), &b, &[1e9, 1.0, 0.1, 0.03, 0.01]),
            Err(e) => eprintln!("PROBE oblique {tilt}: boolean {e}"),
        }
    }
}

#[test]
#[ignore = "probe"]
fn probe_planar_arcs() {
    for bulge in [-0.3, -0.45, -0.49] {
        let lp = bulge_loop(vec![
            (Point2::new(0.0, 0.0), bulge),
            (Point2::new(2.0, 0.0), 0.0),
            (Point2::new(2.0, 1.0), bulge),
            (Point2::new(0.0, 1.0), 0.0),
        ]);
        let b = plate(vec![lp], 0.2);
        report(&format!("two arcs {bulge}"), &b, &[1e9, 1.0, 0.1, 0.01]);
    }
    // A tangent corner at the origin: the arc about (0, 1) arrives along
    // the x axis, which the line leaves along.
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(2.0, 0.0), 0.0),
        (Point2::new(2.0, 1.0), 0.0),
        (Point2::new(1.0, 1.0), -(core::f64::consts::FRAC_PI_8).tan()),
    ]);
    match Profile::new(SketchPlane::xy(), vec![lp]).validate(Tol::witness()) {
        Ok(_) => {
            let lp = bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(2.0, 0.0), 0.0),
                (Point2::new(2.0, 1.0), 0.0),
                (Point2::new(1.0, 1.0), -(core::f64::consts::FRAC_PI_8).tan()),
            ]);
            let b = plate(vec![lp], 0.2);
            report("tangent corner", &b, &[1e9, 1.0, 0.1, 0.01]);
        }
        Err(e) => eprintln!("PROBE tangent corner: profile {e:?}"),
    }
}

#[test]
#[ignore = "probe"]
fn probe_non_conics() {
    // A tee of two cylinders.
    let a = revolved_about(
        Vec3::new(0.0, 0.0, 1.0),
        &[(0.0, -1.0), (0.5, -1.0), (0.5, 1.0), (0.0, 1.0)],
    );
    let b = revolved_about(
        Vec3::new(1.0, 0.0, 0.0),
        &[(0.0, -1.5), (0.3, -1.5), (0.3, 1.5), (0.0, 1.5)],
    );
    match boolean(topo::BooleanOp::Union, a, b) {
        Ok(t) => report("tee", &t, &[1e9, 1.0, 0.1, 0.03, 0.01]),
        Err(e) => eprintln!("PROBE tee: boolean {e}"),
    }
    // A torus less a box: plane faces bounded by spirics.
    let torus = revolve(
        &validated(vec![bulge_loop(vec![
            (Point2::new(1.25, 0.0), 1.0),
            (Point2::new(0.75, 0.0), 1.0),
        ])]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body;
    match boolean(
        topo::BooleanOp::Subtract,
        torus,
        brick((0.5, 9.0), (-9.0, 9.0), (-9.0, 9.0)),
    ) {
        Ok(t) => report("square ring less box", &t, &[1e9, 1.0, 0.1, 0.01]),
        Err(e) => eprintln!("PROBE ring less box: boolean {e}"),
    }
}
