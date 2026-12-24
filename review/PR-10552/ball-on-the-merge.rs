// Appended to a_swept_bar_round_trips.rs on a trial merge of 57e02240414 with PR 10476 (e12a46351d8).
#[test]
fn r52_ball_fn() {
    use geom::{Frame, Radius, RingTorus, Surface};
    let eps = tol().eps();
    let band = geom_core::Band::linear(tol()).unwrap();
    let f = |o: Point3<f64>| {
        Frame::of_motion(&RigidMotion::squared_about_stated(
            o,
            geom_core::UnitVec3::squared(Vec3::unit_z()),
            Vec3::unit_x(),
        ))
    };
    for (ring, tube) in [(1.0, 0.25), (1.0, 0.9), (3.0, 0.1)] {
        let t = Surface::Torus {
            frame: f(Point3::origin()),
            ring: RingTorus::fixture(ring, tube, tol()),
        };
        for (d, v) in [
            ("out", Vec3::unit_x()),
            ("in", -Vec3::unit_x()),
            ("along", Vec3::unit_y()),
            ("above", Vec3::unit_z()),
        ] {
            for k in [0.0, 0.1, 0.2, 0.3, 0.5, 0.7, 0.9, 1.5, 3.0, 30.0, 1e5] {
                let b = Surface::Sphere {
                    frame: f(Point3::new(ring, 0.0, 0.0) + v * (k * eps)),
                    radius: Radius::fixture(tube, tol()),
                };
                let s = match geom_brep::shared_section_circle(&t, &b, band) {
                    Ok(Some(_)) => "circle",
                    Ok(None) => "none",
                    Err(_) => "UNDECIDED",
                };
                let c = match geom_brep::crossing_section_circles(&t, &b, band) {
                    Ok(v) => format!("{} circles", v.len()),
                    Err(e) => format!("UNDECIDED {:?}", e.predicate),
                };
                println!("BALLFN ring {ring} tube {tube} {d} {k} eps: shared {s}, crossing {c}");
            }
        }
    }
}
