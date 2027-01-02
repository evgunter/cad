//! **A held locus certificate is read for the carrier it holds, to the last
//! number stored** (`geom_brep::LocusCertificate::covers`): a loop stores the
//! openings it is evaluated by beside its cyclic data, and a move can change
//! the one and not the other.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom/src/curves/periodic_nurbs.rs",
    "crates/geom/src/curves.rs",
    "crates/geom-brep/src/locus_certificate.rs",
    "crates/geom-brep/src/pcurve_cache.rs",
    "crates/topo/src/transform.rs",
];

use core::f64::consts::FRAC_PI_2;

use geom::Curve3;
use geom_brep::EdgeCurve;
use geom_core::{Affine3, Band, Point2, Point3, Real, RigidMotion, Tol, Vec3};
use sweep::test_support::{finished, prism_at};
use topo::{AtRestBody, BooleanResult, FinishedBody};

fn tol() -> Tol {
    Tol::witness()
}

/// Two rods through each other about `at`, united there.
fn crossed_rods(at: Vec3<f64>) -> AtRestBody<f64> {
    let rod = |r: f64, by: &[Affine3<f64>]| {
        let ends = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
        let mut rod = finished("a rod", prism_at(ends, -4.0, 8.0, tol()), tol());
        for by in by {
            let by = geom_core::test_support::rigid(by, tol());
            let placed = topo::transform_rigid(&rod, &by).unwrap();
            rod = finished("a placed rod", placed, tol());
        }
        rod
    };
    let across = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
    let there = Affine3::translation(at);
    match topo::union(&rod(1.0, &[there]), &rod(0.5, &[across, there]), tol()).unwrap() {
        BooleanResult::Body(joint) => joint.body,
        other => panic!("one body: {other:?}"),
    }
}

/// Whether the certificate that `edge` of `body` holds covers it as it stands.
fn covered(body: &AtRestBody<f64>, edge: &EdgeCurve<f64>) -> bool {
    let pair = edge.description().pair().unwrap().keys();
    let pair = pair.map(|key| body.get_surface(key).unwrap());
    let locus = edge.certificate().locus().unwrap();
    let carrier = edge.stored_carrier().curve();
    locus.covers(carrier, edge.params(), pair, Band::linear(tol()).unwrap())
}

/// **A move that changes a loop's openings alone leaves a certificate that is
/// not read**: the loops' base point stands a rounding off the plane `y = 0`,
/// and the cylinders' axes and every cyclic point stand clear of it, so a
/// move of `2⁻⁷⁰` along `y` is lost in all of these and not in the point that
/// an opening begins at. *Breaks if* `covers` compares the carriers by
/// content.
#[test]
fn a_loop_whose_openings_moved_reads_no_held_locus() {
    // The base point's height over the axes of the two rods.
    let height = 0.497_592_363_336_098_35;
    let there = crossed_rods(Vec3::new(0.375, -height, 0.875));
    let by = RigidMotion::translation(Vec3::new(0.0, Real::powi(2.0_f64, -70), 0.0)).unwrap();
    let after = there.moved(&by, tol()).unwrap();
    let mut told = 0;
    for (was, is) in there.edge_views().zip(after.edge_views()) {
        let (was, is) = (was.certified().unwrap(), is.certified().unwrap());
        let [a, b] = [was, is].map(|edge| edge.stored_carrier().curve());
        if !matches!(a, Curve3::Periodic(_)) || !a.same_content_by(b, f64::same_value) {
            continue;
        }
        assert!(covered(&there, was), "as it was built");
        let one = a.same_numbers_by(b, f64::same_value);
        assert_eq!(covered(&after, is), one, "after the move");
        told += usize::from(!one);
    }
    assert!(
        told > 0,
        "the premise: a loop differs in its openings alone"
    );
}
