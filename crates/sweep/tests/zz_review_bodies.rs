//! REVIEW PROBE (not for merge): whole bodies with a spheroid face, by size, ratio and place.
#![allow(clippy::all, warnings)]
use core::f64::consts::PI;
use geom_core::{Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::revolved_about_y;
use topo::test_support as ts;
#[test]
#[ignore = "review probe"]
fn bodies() {
    let tol = Tol::witness();
    let axis = (Point3::origin(), Vec3::unit_y());
    let turn = geom_core::Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), Vec3::new(2.0, -3.0, 6.0) / 7.0, 1.3);
    let tilt = geom_core::test_support::rigid(&turn, tol);
    for a in [0.01, 1.0, 5.0, 10.0, 50.0, 200.0, 450.0] { for ratio in [1.0, 0.01, 0.03, 0.1, 0.3, 3.0, 10.0, 30.0, 100.0] {
        let c: f64 = a * ratio; if c > 460. || c < 1e-3 { continue; }
        for (nm, t) in [("whole", None), ("wedge1", Some(1.0)), ("wedge4", Some(4.0))] {
            let prof = vec![(Point2::new(0.0, -a), 1.0), (Point2::new(0.0, a), 0.0)];
            let body = revolved_about_y(prof, t.map_or(Revolution::Full, Revolution::Partial), tol);
            let body = if ratio == 1.0 { body } else { ts::stretched_along(&body, axis, ratio, tol) };
            let tilted = topo::transform_rigid(&body, &tilt).unwrap();
            let far = topo::transform_rigid(&tilted, &RigidMotion::translation(Vec3::new(500.0, -480.0, 490.0)).unwrap()).unwrap();
            let want = 4.0 / 3.0 * PI * a * a * c * t.map_or(1.0, |t: f64| t / (2.0 * PI));
            for (place, b) in [("home", &body), ("tilt", &tilted), ("far", &far)] {
                let r = ts::measure_to(b, topo::Settle::Resolution(geom_core::quantity::Length::from_meters(1e-9)), tol);
                match r { Ok((_, h)) => { let (lo, hi) = h.volume.unwrap().pair(); let out = (lo - want).max(want - hi).max(0.0);
                        println!("{nm:7} a={a} ratio={ratio} {place:5} ok rel-width {:.1e} rel-out {:.1e}", (hi - lo) / want, out / want) }
                    Err(e) => println!("{nm:7} a={a} ratio={ratio} {place:5} REFUSED {:.300}", format!("{e:?}")) }
            }
        }
    } }
}
