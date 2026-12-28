use super::{DescribedChart, Orbit, joint_has_room};
use geom::Surface;
use geom_core::{Band, Point3, Vec3};

const EPS: f64 = 1e-9;

/// A band near the tightest a run admits: `K = 2.1`.
fn tight() -> Band {
    Band::new(EPS, 2.1 * EPS).unwrap()
}

/// The fence at `vertex`, on the orbit a harmonic image on
/// `surface` walks (a sphere's, half periods with its twin).
fn room(surface: &Surface<f64>, vertex: Point3<f64>) -> bool {
    // A rim winding once: the second channel is an angle on a
    // sphere, a length on a cone.
    let v = match surface {
        Surface::Sphere { .. } | Surface::Torus { .. } => geom_brep::Channel::fixed_angle(0.0),
        _ => geom_brep::Channel::constant(0.0),
    };
    let image = geom_brep::Pcurve::Harmonic {
        u: geom_brep::Channel::Angle {
            phase: 0.0,
            winding: 1,
        },
        v,
    };
    joint_has_room(
        DescribedChart::of(surface),
        vertex,
        Some(geom_brep::Period::new(core::f64::consts::TAU)),
        Orbit::of(surface, &image),
        tight(),
    )
}

/// **The room fence holds at a small `K`.** A wrong orbit pick needs
/// the joint's two chart ends half a step apart in azimuth, and
/// those ends sit within `2ε` of the vertex, so the fence decides a
/// quarter of the chord the vertex's parallel spans half a step
/// across (`d·sin(step/4)/2`) against the escalation, the band padded
/// by the `ε` the ends' stand-off can move it. At `K = 2.1` a cone
/// vertex `4ε` from the axis refuses: its quarter chord, `2ε`, is short
/// of the escalation, though a quarter of the arc, `πε`, passes it even
/// padded. So does one `6ε` off, whose quarter chord `3ε`
/// passes the escalation `2.1ε` but not its padding. At `7ε` it has
/// room.
#[test]
fn at_a_small_k_a_cone_joint_near_the_axis_has_no_room() {
    let alpha: f64 = 0.3;
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        geom::ConeSlope::fixture_half_angle(alpha),
    ));
    let at = |d: f64| Point3::new(d, 0.0, d / alpha.tan());
    assert!(!room(&cone, at(4.0 * EPS)), "4ε from the axis: no room");
    assert!(
        !room(&cone, at(6.0 * EPS)),
        "6ε from the axis: the ends' stand-off leaves no room"
    );
    assert!(room(&cone, at(7.0 * EPS)), "7ε from the axis: room");
}

/// The sphere's step is half a period, so its chord is the
/// `sin(π/4)` one, and one `10ε` off has room at `K = 2.1`. A vertex
/// `5.5ε` from the axis refuses: its quarter chord, `1.94ε`, is short of
/// the escalation, though a quarter of the arc the half step spans,
/// `2.16ε`, passes it. One `8.5ε` off refuses: its quarter chord,
/// `3.01ε`, is short of the escalation padded by the ends' `ε`, though
/// the chord at `d − 2ε` would pass the escalation alone. The chord is
/// the vertex's parallel's, at its distance from the axis, not a chord of
/// the sphere's radius: at that one every vertex would have room.
#[test]
fn at_a_small_k_a_sphere_joint_near_a_pole_has_no_room() {
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    };
    let at = |d: f64| Point3::new(d, 0.0, (1.0 - d * d).sqrt());
    assert!(!room(&sphere, at(5.5 * EPS)), "5.5ε from the axis: no room");
    assert!(!room(&sphere, at(8.5 * EPS)), "8.5ε from the axis: no room");
    assert!(room(&sphere, at(10.0 * EPS)), "10ε from the axis: room");
}
