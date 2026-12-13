//! R1 review probe (not for merge): a sliver corner through the real extrude door.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Point2, Tol, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane};
use sweep::{Extrusion, extrude};

#[test]
fn r1_probe_e_a_sliver_corner_through_extrude() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    for (tag, len, eta) in [
        ("zero", 1e-3, 0.5 * band.zero()),
        ("zero long", 1.0, 0.5 * band.zero()),
        ("mid", 1e-3, 0.5 * (band.zero() + band.escalate())),
        ("3esc", 1e-3, 3.0 * band.escalate()),
    ] {
        let p = Profile::new(
            SketchPlane::xy(),
            vec![ProfileLoop::polygon([
                Point2::new(0.0, 0.0),
                Point2::new(2.0, 0.0),
                Point2::new(2.0, 2.0),
                Point2::new(len, eta),
            ])],
        )
        .validate(tol);
        let p = match p {
            Ok(p) => p,
            Err(e) => {
                eprintln!("R1-E {tag}: profile refused {e:?}");
                continue;
            }
        };
        match extrude(&p, Extrusion::Vector(Vec3::new(0.0, 0.0, 1.0)), tol) {
            Ok(b) => eprintln!(
                "R1-E {tag}: extrude Ok; tier3 {:?}; tier3' {:?}",
                topo::validate_geometric(&b.body, tol),
                topo::validate_pseudomanifold(&b.body, &topo::ContactRecords::default(), tol)
            ),
            Err(e) => eprintln!("R1-E {tag}: extrude Err {e:?}"),
        }
    }
}
