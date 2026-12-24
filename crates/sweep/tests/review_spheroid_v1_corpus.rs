//! Review probe (not for merge): a fingerprint of every other kind's answers, run before and after.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use geom_core::{Band, Point3, RigidMotion, Tol, Vec3};
use sweep::test_support as f;
use sweep::Revolution;
use std::panic::{AssertUnwindSafe, catch_unwind};
#[test]
fn v1_corpus_fingerprint() {
    let t = Tol::witness();
    let band = Band::linear(t).unwrap();
    let bodies = vec![
        ("block", f::block::<f64>(1., 2., 3., t)), ("ball", f::ball_poled_z(1.0, Vec3::zero(), t)),
        ("dome", f::dome(1.0, t)), ("lantern", f::lantern(t)), ("lentil", f::lentil(t)),
        ("zone", f::sphere_zone(0.5, Revolution::Full, t)), ("spool", f::spool(Revolution::Full, t)),
        ("spool half", f::spool(Revolution::Partial(2.0), t)), ("cavity", f::domed_cavity(t)),
        ("waisted", f::waisted(t)), ("elbow", f::swept_elbow(t)),
    ];
    let show = |n: &str, w: &str, g: &dyn Fn() -> String| {
        let s = catch_unwind(AssertUnwindSafe(g)).unwrap_or_else(|_| "PANIC".into());
        println!("FP {n} | {w} | {}", s.replace('\n', "\\n"));
    };
    for (n, b) in &bodies {
        show(n, "tier3", &|| format!("{:?}", topo::validate_geometric(b, t)));
        show(n, "mass", &|| format!("{:?}", topo::test_support::measure_unvalidated(b, t, topo::test_support::pinned_resolution(t))));
        show(n, "mint", &|| { let mut c = b.clone(); format!("{:?} {:?}", topo::mint_pcurves(&mut c, t), topo::validate_geometric(&c, t)) });
        for (k, face) in b.faces() {
            show(n, "cover", &|| format!("{:?}", topo::face_cover(b, k, band)));
            show(n, "kind+pose", &|| format!("{:?} {:?}", topo::readback::face_carrier_kind(b, k), topo::readback::face_pose(b, k)));
            show(n, "overlap", &|| format!("{:?}", topo::chart_region_overlap(b, k, b, k, band)));
            show(n, "offset", &|| { let mut c = b.clone(); format!("{:?} {:?}", topo::replace_face_offset(&mut c, k, 0.03, t, geom_core::WorkAllowance::ONE).map(|_| ()), c.face_surface(k)) });
            show(n, "chart", &|| { let s = b.get_surface(face.surface).unwrap(); let q = Point3::new(0.31, 0.42, 0.53);
                format!("{:?} {:?} {:?} {:?} {:?}", s.chart_point(q, band), geom_brep::implicit_residual(s, q), geom_brep::implicit_gradient(s, q), geom_brep::min_radius_of_curvature(s, q),
                    geom_brep::chart_stretch_sup(s).map(|(a, b)| (a.get(), b.get())).ok()) });
        }
        for (e, _) in b.edges() { show(n, "wedge", &|| format!("{:?}", topo::edge_wedge(b, e, band))); }
        for q in [Point3::new(0.01, 0.02, 0.03), Point3::new(0.6, 0.3, 0.2), Point3::new(9., 1., 2.)] { show(n, "in", &|| format!("{:?}", topo::point_in_solid(b, q, band, t))); }
        show(n, "finished", &|| {
            let Ok(a) = topo::finish(topo::Built::of(b.clone()), t) else { return "not finished".into() };
            let ball = f::finished("tool", topo::transform_rigid(&f::ball_poled_z(0.4, Vec3::zero(), t), &RigidMotion::translation(Vec3::new(0.8, 0.1, 0.2)).unwrap()).unwrap(), t);
            let sum = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>| match r { Ok(r) => match r.body() { Some(x) => format!("{:?}", topo::test_support::measure_unvalidated(&x.body, t, topo::test_support::pinned_resolution(t))), None => "empty".into() }, Err(e) => format!("{e:?}") };
            format!("U {} S {} I {} | shell {:?} | mesh {:?} | step {:?}", sum(topo::union(&a, &ball, t)), sum(topo::subtract(&a, &ball, t)), sum(topo::intersect(&a, &ball, t)),
                topo::shell(&a, 0.05, t, geom_core::WorkAllowance::ONE).map(|s| topo::test_support::measure_unvalidated(&s.body, t, topo::test_support::pinned_resolution(t))).map_err(|e| e.to_string()),
                mesh::tessellate(&a, 1e-2, t), step_export::step_string(&a, &Default::default(), t))
        });
    }
}
