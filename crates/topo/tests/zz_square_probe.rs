//! Probe: a box split by a plane a hair off square to its sides.
use geom_core::{Point3, Tol, Vec3};
use topo::test_support::{brick, split_plane};
#[test]
fn a_box_split_a_hair_off_square() {
    let tol = Tol::witness();
    let body = topo::finish(
        topo::Built::of(brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol)),
        tol,
    )
    .unwrap();
    for lean in [1e-9_f64, 3e-9, 5e-9, 1e-8, 1.5e-8, 3e-8, 1e-7, 1e-6] {
        for (name, n) in [
            ("x", Vec3::new(lean, 0.0, 1.0)),
            ("xy", Vec3::new(lean, lean, 1.0)),
        ] {
            let got = topo::split(&body, &split_plane(Point3::new(0.5, 0.5, 0.4), n, tol), tol);
            eprintln!(
                "PROBE {lean:e} {name}: {}",
                match got {
                    Ok(_) => "ok".to_string(),
                    Err(e) => format!("{e:?}"),
                }
            );
        }
    }
    panic!("shown");
}
