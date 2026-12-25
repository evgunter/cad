//! With `TorusFaceOutsideItsLoops` taken out: who reads a notched donut, and how.
use super::*;
use geom_core::{Band, Point2, Point3, Vec3, Affine3};
#[allow(dead_code)]
#[path = "../../sweep/tests/a_notch_on_a_torus_at_any_pose.rs"]
mod notch;
use std::f64::consts::PI;
#[test]
fn readers_of_a_notched_donut() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for (u, v0) in [((0.4, 1.3), 0.9), ((0.2, 6.0), -1.2), ((-0.5, 0.6), 0.3)] {
        let (body, _) = notch::notched(u, v0, [0.0; 4], tol);
        println!("# {u:?} {v0}: {}", verdict(&body, tol));
        // Points against the set itself.
        let holds = |p: Point3<f64>| {
            let rho = p.x.hypot(p.y) - 1.5;
            let a = (p.y.atan2(p.x) - u.0).rem_euclid(2.0 * PI);
            let in_notch = a < u.1 - u.0 && p.z > 0.5 * f64::sin(v0);
            (rho.hypot(p.z) < 0.5) && !in_notch
        };
        let (mut n, mut wrong, mut unread) = (0, 0, 0);
        for i in 0..11 { for j in 0..11 { for k in 0..7 {
            let p = Point3::new(-2.13 + 0.421 * f64::from(i), -2.09 + 0.417 * f64::from(j), -0.51 + 0.171 * f64::from(k));
            n += 1;
            match topo::point_in_solid(&body, p, band, tol) {
                Ok(s) => { let inside = format!("{s:?}").starts_with("In"); if inside != holds(p) { wrong += 1; println!("   {p:?} {s:?}"); } }
                Err(_) => unread += 1,
            }
        }}}
        println!("   points {n}: wrong {wrong}, unread {unread}");
        if topo::validate_geometric(&body, tol).is_err() { continue; }
        let fin = finished("n", body.clone(), tol);
        match step_export::step_string(&fin, &step_export::StepOptions::default(), tol) {
            Ok(t) => println!("   step: {}", read(&t, tol)), Err(e) => println!("   step out: {e:?}") }
        let vol = |b: &topo::Body<f64>| { let b = finished("v", b.clone(), tol); topo::mass_properties(&b, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure.volume };
        let whole = vol(&body);
        // A ball of 0.1: in the tube far from the notch, across the torus, in the notch's air, clear.
        let mid = 0.5 * (u.0 + u.1);
        for (what, a, rho, z, r) in [("inside", mid + PI, 1.5, 0.05, 0.1), ("across the wall", mid + PI, 2.0, 0.05, 0.1), ("in the notch", mid, 1.5, 0.5 * f64::sin(v0) + 0.2, 0.1), ("clear", mid + PI, 2.4, 0.05, 0.1)] {
            let ball = revolved_about_y(vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)], Revolution::Full, tol);
            let ball = topo::transform_rigid(&ball, &geom_core::test_support::rigid(&Affine3::translation(Vec3::new(rho * f64::cos(a), rho * f64::sin(a), z)), tol)).unwrap();
            let said = less(&body, &ball, tol).map(|b| whole - vol(&b));
            println!("   less a ball ({:.6}) {what}: takes {said:?}", 4.0 / 3.0 * PI * r.powi(3));
        }
    }
}
