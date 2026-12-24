use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{ProfileLoop, SketchPlane};
use sweep::{LoftError, loft_body};
fn places(ms: &[Affine3<f64>], tol: Tol) -> Vec<SketchPlane<f64>> {
    ms.iter()
        .map(|m| SketchPlane::from_frame(geom_core::test_support::rigid(m, tol)))
        .collect()
}

fn turn(at: [f64; 3], about: [f64; 3], angle: f64) -> Affine3<f64> {
    Affine3::rotation_about_axis(
        Point3::new(at[0], at[1], at[2]),
        Vec3::new(about[0], about[1], about[2]),
        angle,
    )
}
#[test]
fn probe_depth() {
    let tol = Tol::witness();
    let read = |theta: f64, h: f64, side: f64| {
        let d = vec![bulge_loop(vec![
            (Point2::new(0.0, -1.0), 0.0),
            (Point2::new(0.0, 1.0), side),
        ])];
        let ps = places(
            &[
                Affine3::identity(),
                Affine3::translation(Vec3::new(1.2, 0.0, h)) * turn([0.0; 3], [0.0, 1.0, 0.0], theta),
            ],
            tol,
        );
        match loft_body::<f64>(&vec![d; 2], &ps, 1, tol) {
            Ok(_) => "OK".to_string(),
            Err(LoftError::NotFinished { findings }) => {
                let mut k: Vec<String> = findings.as_slice().iter().map(|f| format!("{f:?}").split([' ', '{']).next().unwrap().to_string()).collect();
                k.dedup();
                k.join("+")
            }
            Err(e) => format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_string(),
        }
    };
    for theta in [0.3, 0.5, 0.7, 0.9] {
        let row: Vec<String> = (0..12).map(|k| { let h = 0.05 * 1.5_f64.powi(k); format!("{h:.3}:{}", read(theta, h, -1.0)) }).collect();
        println!("theta {theta} {}", row.join(" "));
        // Close on the last step from a refusal as mixed to a body.
        let (mut lo, mut hi) = (0.05, 0.05 * 1.5_f64.powi(11));
        if read(theta, lo, -1.0) == "OK" || read(theta, hi, -1.0) != "OK" { continue }
        for _ in 0..40 {
            let mid = 0.5 * (lo + hi);
            if read(theta, mid, -1.0) == "OK" { hi = mid } else { lo = mid }
        }
        println!("  edge {lo:?} {} | {hi:?} OK", read(theta, lo, -1.0));
        for e in [1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2] {
            println!("   +{e}: {}   -{e}: {}", read(theta, hi + e, -1.0), read(theta, lo - e, -1.0));
        }
    }
}
