//! Review probe: every other kind's bodies, readings and refusals as text,
//! to be compared between two trees.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs)]
use geom::Surface;
use geom_core::*;
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::Body;

fn tol() -> Tol { Tol::witness() }
fn sha(s: &str) -> String {
    // FNV-1a, 64 bits
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in s.bytes() { h ^= u64::from(b); h = h.wrapping_mul(0x0100_0000_01b3); }
    format!("{h:016x}/{}", s.len())
}
fn guard(what: &str, f: impl FnOnce() -> String) {
    let r = catch_unwind(AssertUnwindSafe(f)).unwrap_or_else(|e| format!("PANIC {:?}", e.downcast_ref::<String>().map(|s| s.chars().take(200).collect::<String>())));
    println!("SAME {what} :: {r}");
}
fn pop() -> Vec<(String, Body<f64>)> {
    let mut v: Vec<(String, Body<f64>)> = Vec::new();
    let mut add = |n: String, f: &dyn Fn() -> Body<f64>| match catch_unwind(AssertUnwindSafe(f)) { Ok(b) => v.push((n, b)), Err(_) => println!("SAME build {n} :: PANIC") };
    add("dome".into(), &|| ts::dome(1.0, tol()));
    add("dome.01".into(), &|| ts::dome(0.01, tol()));
    add("lantern".into(), &|| ts::lantern(tol()));
    add("lentil".into(), &|| ts::lentil(tol()));
    add("ball".into(), &|| ts::ball_poled_z(0.7, Vec3::new(0.1, 0.2, 0.3), tol()));
    add("ballx".into(), &|| ts::ball_poled(0.7, Vec3::new(0.1, 0.2, 0.3), Vec3::new(0.6, 0.0, 0.8), tol()));
    add("bowl".into(), &|| ts::bowl(tol()));
    add("waisted".into(), &|| ts::waisted(tol()));
    add("cavity".into(), &|| ts::domed_cavity(tol()));
    add("hemi".into(), &|| ts::hemisphere_on_flat_base(0.8, tol()));
    add("boss".into(), &|| ts::boss(true, tol()));
    add("dboss".into(), &|| ts::domed_boss(0.5, tol()));
    add("cube".into(), &|| ts::cube::<f64>(1.0, tol()));
    add("elbow".into(), &|| ts::swept_elbow(tol()));
    add("loft".into(), &|| ts::loft_prism(tol()));
    for t in [Revolution::Full, Revolution::Partial(1.0), Revolution::Partial(5.0)] {
        for b in [0.2, 0.5, 0.9] { add(format!("zone{b}{t:?}"), &|| ts::sphere_zone(b, t, tol())); }
        add(format!("spool{t:?}"), &|| ts::spool(t, tol()));
        // cone, torus and sphere walls, off the axis and on it
        for (i, p) in [
            vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(1.0, 0.0), 0.0), (Point2::new(0.4, 1.0), 0.0), (Point2::new(0.0, 1.0), 0.0)],
            vec![(Point2::new(1.0, 0.0), 0.3), (Point2::new(2.0, 0.0), 0.4), (Point2::new(1.6, 1.0), -0.2), (Point2::new(1.0, 1.0), 0.0)],
            vec![(Point2::new(0.0, -1.0), 0.5), (Point2::new(0.8, 0.6), 0.0), (Point2::new(0.0, 1.2), 0.0)],
            vec![(Point2::new(3.0, 0.0), 1.0), (Point2::new(4.0, 0.0), 1.0)],
        ].into_iter().enumerate() {
            add(format!("prof{i}{t:?}"), &|| ts::revolved_about_y(p.clone(), t, tol()));
        }
    }
    let ball = |x: f64| { let m = RigidMotion::translation(Vec3::new(x, 0.2, 0.3)).unwrap(); ts::finished("b", topo::transform_rigid(&ts::ball_poled_z(1.0, Vec3::zero(), tol()), &m).unwrap(), tol()) };
    add("lens".into(), &|| Body::clone(&topo::intersect(&ball(0.1), &ball(1.5), tol()).unwrap().body().unwrap().body));
    add("two".into(), &|| Body::clone(&topo::union(&ball(0.1), &ball(1.5), tol()).unwrap().body().unwrap().body));
    let cube = ts::finished("c", ts::cube::<f64>(1.0, tol()), tol());
    add("cubeball".into(), &|| Body::clone(&topo::subtract(&cube, &ball(0.3), tol()).unwrap().body().unwrap().body));
    v
}
fn embedding(b: &Body<f64>) -> String {
    let Ok(of) = topo::geometric(b, tol()) else { return "not at rest".into() };
    let bud = topo::clearance::Budgets { max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 8_192 };
    format!("{:?}", topo::clearance::embedded(&of, b.faces().map(|(f, _)| f).collect(), Band::linear(tol()).unwrap(), bud))
}
fn t3(b: &Body<f64>) -> String { let s = format!("{:?}", topo::validate_geometric(b, tol())); format!("{} {}", sha(&s), s.chars().take(160).collect::<String>()) }
#[test]
fn same() {
    std::panic::set_hook(Box::new(|_| {}));
    let band = Band::linear(tol()).unwrap();
    let e = tol().eps();
    let m = RigidMotion::rotation_about_axis(Point3::new(0.3, -0.2, 0.5), UnitVec3::squared(Vec3::new(1.0, 2.0, -0.7)), 1.1).unwrap();
    for (n, b0) in pop() {
        for (pose, b) in [("", b0.clone()), ("~", topo::transform_rigid(&b0, &m).unwrap())] {
            let n = format!("{n}{pose}");
            guard(&format!("{n} body"), || sha(&format!("{b:?}")));
            guard(&format!("{n} t3"), || t3(&b));
            guard(&format!("{n} emb"), || sha(&embedding(&b)));
            guard(&format!("{n} meas"), || sha(&format!("{:?}", topo::test_support::measure_to(&b, topo::Settle::Resolution(quantity::Length::from_meters(e.max(1e-7))), tol()))));
            guard(&format!("{n} wedge"), || sha(&b.edges().map(|(k, _)| format!("{:?}", topo::edge_wedge(&b, k, band))).collect::<String>()));
            for (f, _) in b.faces().take(6) {
                guard(&format!("{n} ov {f:?}"), || { let s = format!("{:?}", topo::chart_region_overlap(&b, f, &b, f, band)); sha(&s) });
                guard(&format!("{n} flip {f:?}"), || b.flipped_face_sense_for_tests(f, tol()).map_or("none".into(), |x| t3(&x)));
                let k = b.get_face(f).unwrap().surface;
                let Ok(s) = b.get_surface(k) else { continue };
                for d in [2.5, 12.0, -3.0, 1e5] {
                    let up = |fr: geom::Frame<f64>| geom::Frame::new(fr.origin() + fr.axis() * (d * e), fr.axis(), fr.u_ref());
                    let moved = match *s {
                        Surface::Sphere { frame, radius } => Surface::Sphere { frame, radius: geom::Radius::fixture(radius.get() + d * e, tol()) },
                        Surface::Cylinder { frame, radius } => Surface::Cylinder { frame, radius: geom::Radius::fixture(radius.get() + d * e, tol()) },
                        Surface::Plane { frame } => Surface::Plane { frame: up(frame) },
                        Surface::Cone { frame, slope } => Surface::Cone { frame: up(frame), slope },
                        Surface::Torus { frame, ring } => Surface::Torus { frame: up(frame), ring },
                        _ => continue,
                    };
                    guard(&format!("{n} moved {d} {f:?}"), || b.with_surface_moved_for_tests(k, moved.clone()).map_or("none".into(), |x| t3(&x)));
                }
            }
            for q in [Point3::new(0.05, 0.07, 0.11), Point3::new(0.9, 0.1, 0.2), Point3::new(3.0, 1.0, 0.0), Point3::new(0.0, 0.0, 0.0)] {
                guard(&format!("{n} pis {q:?}"), || format!("{:?}", topo::point_in_solid(&b, q, band, tol())).chars().take(300).collect());
            }
        }
    }
}
#[test]
fn same_scalars() {
    std::panic::set_hook(Box::new(|_| {}));
    guard("iv waisted", || sha(&format!("{:?}", topo::validate_geometric(&ts::waisted_at::<Interval>(tol()), tol()))));
    guard("iv bowl", || { let b = ts::bowl_at::<Interval>(tol()); sha(&format!("{b:?}{:?}", topo::validate_geometric(&b, tol()))) });
    guard("iv ball", || { let b = ts::ball_poled_z_at::<Interval>(Interval::from_f64(0.7), Vec3::zero(), tol()); sha(&format!("{b:?}{:?}", topo::validate_geometric(&b, tol()))) });
    guard("iv hemi", || { let b = ts::hemisphere_on_flat_base_at::<Interval>(Interval::from_f64(0.7), tol()); sha(&format!("{b:?}{:?}", topo::validate_geometric(&b, tol()))) });
    guard("dual bowl", || { let b = ts::bowl_at::<Dual64>(tol()); sha(&format!("{b:?}{:?}", topo::validate_geometric_structural(&b, tol()))) });
    guard("dual hemi", || { let b = ts::hemisphere_on_flat_base_at::<Dual64>(Dual64::from_f64(0.7), tol()); sha(&format!("{b:?}{:?}", topo::validate_geometric_structural(&b, tol()))) });
}
