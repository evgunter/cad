//! BLEND unit 4 review probes (r4): a rim named by the profile vertex
//! that made it names the same rim, in the same place, once the body is
//! posed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use sweep::test_support::{CircleAt, Within, assert_closed_circle, keyed};

fn tol() -> Tol {
    Tol::witness()
}

/// **A rim named by its vertex survives posing.** The dome's four
/// rims, each named by the profile vertex that revolved to it, are the
/// same edges after a quarter turn about `x` — the keys
/// `transform_rigid` carries — and each sits where the turn puts it:
/// the circle about `(0, 0, y)` on the `z` axis that it was about
/// `(0, y, 0)` on `y`. A record-named rim has no station premise for a
/// pose to break. `1e-12` is the turn's rounding at unit scale.
#[test]
fn a_domes_vertex_names_the_same_rim_after_posing() {
    use sweep::test_support::dome_rims::{BORE_FOOT, BORE_MOUTH, EQUATOR, SHOULDER};
    let d = keyed::dome(1.0, tol());
    let posed = topo::transform_rigid(
        &d.body,
        &geom_core::test_support::rigid(
            &geom_core::Affine3::rotation_about_axis(
                geom_core::Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(1.0, 0.0, 0.0),
                core::f64::consts::FRAC_PI_2,
            ),
            tol(),
        ),
    )
    .unwrap();
    let h = core::f64::consts::FRAC_1_SQRT_2;
    for (name, v, y, r) in [
        ("bore foot", BORE_FOOT, 0.0, 0.5),
        ("equator", EQUATOR, 0.0, 1.0),
        ("shoulder", SHOULDER, h, h),
        ("bore mouth", BORE_MOUTH, h, 0.5),
    ] {
        let rim = d.rim(0, v);
        assert_eq!(
            d.rim_in(&posed, 0, v),
            rim,
            "{name}: the posed body's rim through the vertex's edge is the same edges"
        );
        // 1e-12 (a length, a sine, a sum of turns): rounding of one
        // quarter-turn pose at unit scale.
        assert_closed_circle(
            &posed,
            &rim,
            CircleAt {
                centre: geom_core::Point3::new(0.0, 0.0, y),
                axis: geom_core::Vec3::unit_z(),
                radius: r,
            },
            Within {
                length: 1e-12,
                angle: 1e-12,
            },
            name,
        );
    }
    assert_ne!(
        d.one_edge_rim(0, BORE_FOOT),
        d.one_edge_rim(0, BORE_MOUTH),
        "the two bore rims of one radius are two edges"
    );
}
