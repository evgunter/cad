//! Review probe of the spheroid kind (not for merge): every sphere of a
//! real body restated as a spheroid, and the doors asked of both.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use geom::{Radius, SpheroidRadii, Surface};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support::{ball_poled_z, dome, finished, lantern, revolved_about_y, sphere_zone};
use topo::{Body, FaceKey, SurfaceKey};

fn tol() -> Tol { Tol::witness() }
fn band() -> Band { Band::linear(tol()).unwrap() }

/// `body` with every sphere restated as a spheroid of polar radius `k` times its own.
fn stretched(body: &Body<f64>, k: f64) -> (Body<f64>, usize) {
    let mut out = body.clone();
    let keys: Vec<(SurfaceKey, Surface<f64>)> = body
        .faces()
        .map(|(_, f)| f.surface)
        .filter_map(|s| body.get_surface(s).ok().cloned().map(|x| (s, x)))
        .collect();
    let mut n = 0;
    for (key, s) in keys {
        if let Surface::Sphere { frame, radius } = s {
            let r = Radius::get(radius);
            assert!(topo::test_support::restate_surface(&mut out, key, Surface::Spheroid {
                frame, radii: SpheroidRadii::fixture(r, k * r, tol()),
            }));
            n += 1;
        }
    }
    (out, n)
}
fn cut(s: String) -> String { let s = s.replace('\n', " "); s.chars().take(420).collect() }
fn say<R>(what: &str, f: impl FnOnce() -> R) where R: core::fmt::Debug {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(r) => println!("   {what}: {}", cut(format!("{r:?}"))),
        Err(e) => println!("   {what}: PANIC {}", cut(e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default())),
    }
}
fn bodies() -> Vec<(&'static str, Body<f64>)> {
    let t = tol();
    let ball = |c: Vec3<f64>| {
        let b = revolved_about_y(vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)], Revolution::Full, t);
        finished("ball", topo::transform_rigid(&b, &RigidMotion::translation(c).unwrap()).unwrap(), t)
    };
    let (a, b) = (ball(Vec3::new(0.1, 0.2, 0.3)), ball(Vec3::new(1.5, 0.2, 0.3)));
    let lens = topo::intersect(&a, &b, t).unwrap().body().unwrap().body.clone();
    let mut inside_out = Body::clone(&lens);
    for (k, _) in lens.faces() { inside_out = inside_out.flipped_face_sense_for_tests(k, t).unwrap(); break; }
    vec![
        ("ball", ball_poled_z(1.0, Vec3::zero(), t)),
        ("dome", dome(1.0, t)),
        ("lantern", lantern(t)),
        ("zone", sphere_zone(0.5, Revolution::Full, t)),
        ("half zone", sphere_zone(0.5, Revolution::Partial(1.2), t)),
        ("lens", Body::clone(&lens)),
        ("lens, one face flipped", inside_out),
        ("hemisphere", crate::common::wrap_tip::hemisphere()),
    ]
}
fn curved(b: &Body<f64>) -> FaceKey {
    b.faces().find(|(k, _)| matches!(b.face_surface(*k), Ok(Surface::Sphere { .. } | Surface::Spheroid { .. }))).unwrap().0
}

#[test]
fn v1_tier3_of_every_sphere_as_a_spheroid() {
    for (name, body) in bodies() {
        println!("== {name}");
        for k in [f64::NAN, 1.0, 1.5] {
            let (b, tag) = if k.is_nan() { (body.clone(), "sphere".to_owned()) } else { let (b, n) = stretched(&body, k); (b, format!("spheroid x{k} ({n} faces)")) };
            println!(" {tag}");
            say("tier 1/2", || topo::validate_closed(&b).map_err(|e| e.len()));
            let read = catch_unwind(AssertUnwindSafe(|| topo::validate_geometric(&b, tol())));
            let read = match read { Ok(r) => r, Err(e) => { println!("   tier 3: PANIC {}", e.downcast_ref::<String>().cloned().unwrap_or_default()); continue; } };
            match read {
                Ok(()) => println!("   tier 3: OK"),
                Err(e) => for e in e { println!("   tier 3: {}\n      = {}", cut(format!("{e:?}")), cut(e.to_string())); },
            }
        }
    }
}

#[test]
fn v1_doors_on_a_spheroid_face() {
    use topo::test_support as ts;
    for (name, body) in bodies() {
        if !["ball", "dome", "half zone"].contains(&name) { continue; }
        for k in [f64::NAN, 1.0, 1.5] {
            let b = if k.is_nan() { body.clone() } else { stretched(&body, k).0 };
            println!("== {name} k={k}");
            let f = curved(&b);
            say("mass", || ts::measure_unvalidated(&b, tol(), ts::pinned_resolution(tol())).map_err(|e| e.to_string()).map(|m| format!("{m:?}")));
            say("mass structural", || ts::measure_unvalidated_structural(&b, tol()).map_err(|e| e.to_string()).map(|m| format!("{m:?}")));
            say("classify", || ts::classify_unvalidated(&b, tol()).map_err(|e| e.to_string()).map(|m| format!("{m:?}")));
            for q in [Point3::new(0.0, 0.0, 0.0), Point3::new(0.1, 0.2, 1.2), Point3::new(5.0, 0.1, 0.2)] {
                say(&format!("point_in_solid {q:?}"), || topo::point_in_solid(&b, q, band(), tol()).map_err(|e| e.to_string()));
            }
            say("mint_pcurves", || topo::mint_pcurves(&mut b.clone(), tol()).map_err(|e| e.to_string()));
            say("face cover", || topo::face_cover(&b, f, band()));
            say("transform", || topo::transform_rigid(&b, &RigidMotion::translation(Vec3::new(1., 2., 3.)).unwrap()).map(|t| t.face_surface(f).cloned().ok()).map_err(|e| e.to_string()));
            say("mirror", || topo::mirror_body(&b, &topo::Reflection::across(Point3::new(1., 0., 0.), Vec3::new(1., 2., 0.5), tol()).unwrap(), tol()).map(|t| t.face_surface(f).cloned().ok()).map_err(|e| e.to_string()));
            say("replace_face_offset", || topo::replace_face_offset(&mut b.clone(), f, 0.1, tol(), geom_core::WorkAllowance::ONE).map_err(|e| e.to_string()).map(|_| ()));
            say("offset_surfaces_together", || topo::offset_surfaces_together(&mut b.clone(), &[topo::ChartMove { faces: vec![f], distance: 0.1 }], band(), tol(), geom_core::WorkAllowance::ONE).map_err(|e| e.to_string()).map(|_| ()));
            say("chart overlap with itself", || topo::chart_region_overlap(&b, f, &b, f, band()).map_err(|e| e.to_string()));
            say("carrier relation with itself", || topo::boolean::carrier_pair_relation(&b, f, &b, f, band()));
            say("overlap with itself", || topo::boolean::overlap((&b, f), (&b, f), band()).map_err(|e| e.to_string()));
            say("normal, plane, pose", || (topo::readback::face_pose(&b, f).map_err(|e| e.to_string()), topo::readback::face_carrier_kind(&b, f)));
            for (e, _) in b.edges() {
                say(&format!("wedge {e:?}"), || topo::edge_wedge(&b, e, band()));
                break;
            }
            say("split plane", || ts::split_reduce_unfinished(&b, &topo::SplitPlane { origin: Point3::new(0., 0., 0.1), normal: geom_core::UnitVec3::checked(Vec3::unit_z()) }, tol()).map(|_| ()).map_err(|e| e.to_string()));
        }
    }
}

/// The shipped finish door on the dome, its sphere stated as a round spheroid: point for point the same body.
#[test]
fn v1_the_finish_refuses_a_spheroid_zone_typed() {
    let (b, n) = stretched(&dome(1.0, tol()), 1.0);
    assert_eq!(n, 1);
    let got = catch_unwind(AssertUnwindSafe(|| topo::finish(topo::Built::of(b), tol()).map(|_| ())));
    assert!(got.is_ok(), "the finish panicked rather than refuse the kind");
}
