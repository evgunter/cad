//! PROBE: a plug that touches a frame's sides, both standing out of a round rod.
use geom_core::*;
use sweep::test_support::{cylinder_of_arcs_at, prism_at};
use topo::BooleanResult;
use topo::test_support::finished;
fn main() {
    let tol = Tol::witness();
    let prism = |c: &[(f64, f64)], z: (f64, f64)| {
        finished(
            "p",
            prism_at::<f64>(
                c.iter()
                    .map(|&(x, y)| (Point2::new(x + 0.05, y + 0.37), 0.0))
                    .collect(),
                z.0,
                z.1 - z.0,
                tol,
            ),
            tol,
        )
    };
    let sq = |h: f64| [(-h, -h), (h, -h), (h, h), (-h, h)];
    let turn = geom_core::test_support::rigid(
        &Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::unit_y(),
            std::f64::consts::FRAC_PI_2,
        ),
        tol,
    );
    let rod = finished(
        "rod",
        topo::transform_rigid(
            &finished(
                "r",
                cylinder_of_arcs_at(2, 3.0, Point2::new(0.0, 0.0), -4.0, 8.0, tol),
                tol,
            ),
            &turn,
        )
        .unwrap(),
        tol,
    );
    for n in 0..=4 {
        let z = (2.0, 4.0);
        let frame =
            match topo::subtract(&prism(&sq(1.5), z), &prism(&sq(1.0), (1.0, 5.0)), tol).unwrap() {
                BooleanResult::Body(b) => b.body,
                _ => panic!(),
            };
        let c: Vec<_> = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)]
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| if i < n { (x, y) } else { (0.6 * x, 0.6 * y) })
            .collect();
        let lump = match topo::union(&frame, &prism(&c, z), tol) {
            Ok(BooleanResult::Body(b)) => b.body,
            e => {
                println!("{n} lump {:.300}", format!("{:?}", e.err()));
                continue;
            }
        };
        for (what, r) in [
            ("rod+lump", topo::union(&rod, &lump, tol)),
            ("rod-lump", topo::subtract(&rod, &lump, tol)),
        ] {
            match r {
                Ok(BooleanResult::Body(b)) => println!(
                    "{n} {what} faces {} vol {:?}",
                    b.body.faces().count(),
                    topo::mass_properties(&b.body, tol, topo::test_support::pinned_resolution(tol))
                        .map(|m| m.enclosure.volume)
                        .ok()
                ),
                Ok(_) => println!("empty"),
                Err(e) => println!("{n} {what} ERR {:.300}", format!("{e:?}")),
            }
        }
    }
}
