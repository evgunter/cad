//! **An edge on a wall within `ε`, of a conic that leaves the wall past the
//! edge's ends** (D3): the slanted cut of one rod runs so on another that the
//! first touches. The edge is on the wall, and its image there is the general
//! one, since the conic is not the wall's own section. Its closed form as one
//! would stand off by the ratio of the two radii. Every row holds at `f64` and
//! at `Interval`, and at every `ε` of the run.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::tol::{band, eps};
use core::f64::consts::TAU;

use geom::{Curve3, Frame, Radius, Surface};
use geom_brep::{IncidenceRead, Pcurve, PcurveCache, chart_pcurve_over, read_incidence};
use geom_core::lift::Stated;
use geom_core::scalar_map::Included as _;
use geom_core::{Interval, Point3, Size, Tol, Vec3};

fn frame() -> Frame<f64> {
    Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x())
}

fn radius(r: f64) -> Radius<f64> {
    Radius::fixture(r, Tol::witness())
}

/// A chart, and a point on it with the normal and a tangent there.
type Spot = (
    &'static str,
    Surface<f64>,
    Point3<f64>,
    Vec3<f64>,
    Vec3<f64>,
);

/// A chart of each kind that has a general image for a conic, and the plane.
fn spots() -> [Spot; 7] {
    let frame = frame();
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let half = 0.5_f64.atan();
    let out = Vec3::new(half.cos(), 0.0, -half.sin());
    [
        (
            "a plane",
            Surface::Plane { frame },
            Point3::new(0.25, 0.0, 0.0),
            z,
            x,
        ),
        (
            "a cylinder",
            Surface::Cylinder {
                frame,
                radius: radius(0.5),
            },
            Point3::new(0.5, 0.0, 0.25),
            x,
            y,
        ),
        (
            "an elliptic cylinder",
            Surface::EllipticCylinder {
                frame,
                section: geom::SectionAxes::fixture(0.5, 0.75, Tol::witness()),
            },
            Point3::new(0.5, 0.0, 0.25),
            x,
            y,
        ),
        (
            "a sphere",
            Surface::Sphere {
                frame,
                radius: radius(0.5),
            },
            Point3::new(0.5, 0.0, 0.0),
            x,
            y,
        ),
        (
            "a cone",
            Surface::Cone(geom::Cone::at_apex(
                frame,
                geom::ConeSlope::fixture_half_angle(half),
            )),
            Point3::new(0.5, 0.0, 1.0),
            out,
            y,
        ),
        (
            "a cone held at a circle",
            Surface::Cone(geom::Cone::at_circle(
                frame,
                radius(0.5),
                geom::ConeSlope::fixture_half_angle(half),
            )),
            Point3::new(0.625, 0.0, 0.25),
            out,
            y,
        ),
        (
            "a torus",
            Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(1.0, 0.25, Tol::witness()),
            },
            Point3::new(1.25, 0.0, 0.0),
            x,
            y,
        ),
    ]
}

/// The conics that leave `(at, normal, along)` along the tangent `along` from
/// `off` above it: circles that bend into the wall, off it and aslant, and an
/// ellipse as the plane `z = 2y` cuts of a rod.
fn conics(at: Point3<f64>, normal: Vec3<f64>, along: Vec3<f64>, off: f64) -> Vec<Curve3<f64>> {
    let across = normal.cross(along);
    let start = at + normal * off;
    let from = |inward: Vec3<f64>, r: f64| {
        let centre = start + inward * r;
        Curve3::circle(centre, (-inward).cross(along), Size::fixture(r), -inward)
    };
    let slant = (across + normal * 0.75) * 0.8;
    let aslant = (along + across * 2.0) * 0.2_f64.sqrt();
    let ellipse = geom::Ellipse::new(
        Frame::new(start - normal, aslant.cross(normal), aslant),
        Size::fixture(5.0_f64.sqrt()),
        Size::fixture(1.0),
    );
    vec![
        from(-normal, 0.125),
        from(normal, 2.0),
        from(slant, 0.375),
        Curve3::Ellipse(ellipse),
    ]
}

/// The half length of an edge over which nothing here bends off a wall by a
/// tenth of `ε`, and the parameter where it starts.
fn edge(carrier: &Curve3<f64>) -> [f64; 2] {
    let half = 0.1 * eps().sqrt();
    let mid = match carrier {
        Curve3::Ellipse(_) => core::f64::consts::FRAC_PI_2,
        _ => 0.0,
    };
    [mid - half, mid + half]
}

/// How the read ends: on the wall, in band, or off it.
fn ended<V>(got: &Result<V, geom_brep::PcurveCertifyError>) -> &'static str {
    match got.as_ref().map_err(IncidenceRead::of) {
        Ok(_) => "on",
        Err(Some(read)) if read.is_definite() => "off",
        Err(Some(IncidenceRead::Undecided(_))) => "in band",
        Err(_) => "another",
    }
}

/// **An edge within `ε` of the wall is on it, and its image is the general
/// one, where its conic is decidedly off the wall over its turn.** The image
/// certifies and follows the edge: a closed form taken on the edge's answer is
/// of the wrong section, and refuses at its certificate. An edge past `ε` is in
/// band, and one a hundred off refuses. A torus's form is of degree four, and
/// at `1e-12` its rounding along a conic of 2 m, which the bound pays for, is
/// most of `ε`: an edge half of one off may be in band there, and refuses as
/// undecided. Its turn is no way out: over that every conic here is off.
#[test]
fn an_edge_within_eps_of_a_wall_takes_the_general_image() {
    let lift = Interval::from_f64;
    for (what, wall, at, normal, along) in spots() {
        let flat = matches!(wall, Surface::Plane { .. });
        let wide = wall.fixture_at(Stated(&lift));
        for (k, want) in [
            (0.0, "on"),
            (0.5, "on"),
            (-0.5, "on"),
            (1.5, "in band"),
            (-1.5, "in band"),
            (3.0, "in band"),
            (100.0, "off"),
        ] {
            let rounded = matches!(wall, Surface::Torus { .. }) && eps() < 1e-11;
            let meets = |got: &str| got == want || rounded && k.abs() == 0.5 && got == "in band";
            for (which, carrier) in conics(at, normal, along, k * eps()).into_iter().enumerate() {
                let [t0, t1] = edge(&carrier);
                let what = format!("{what}, conic {which}, {k} ε off");
                let turn = read_incidence(&carrier, 0.0, TAU, &wall, band());
                assert_eq!(ended(&turn), "off", "{what}, over its turn: {turn:?}");
                let held = carrier.fixture_at(Stated(lift));
                let read = read_incidence(&carrier, t0, t1, &wall, band());
                assert!(meets(ended(&read)), "{what}: {read:?}");
                let read = read_incidence(&held, lift(t0), lift(t1), &wide, band());
                assert!(meets(ended(&read)), "{what}, over intervals: {read:?}");
                let image = chart_pcurve_over(&carrier, t0, t1, &wall, band());
                assert!(meets(ended(&image)), "{what}: {image:?}");
                let Ok(image) = image else { continue };
                assert_eq!(
                    matches!(image, Pcurve::Projected(_)),
                    !flat,
                    "{what}: {image:?}"
                );
                for t in [t0, 0.5 * (t0 + t1), t1] {
                    let uv = image.eval(t);
                    let miss = (wall.eval(uv.x, uv.y) - carrier.eval(t)).norm();
                    assert!(miss <= 0.6 * eps(), "{what}: the image is {miss} off");
                }
                let row = PcurveCache::certify(image, t0, t1, &carrier, &wall, band());
                assert!(row.is_ok(), "{what}: {:?}", row.err());
            }
        }
    }
}

/// **A conic within `ε` of a wall over its edge and far off over its turn is
/// read by a bound and not by samples**: an arc whose top is between two
/// samples, just past `ε`, and whose ends are nearly as far under the plane. At
/// `1e-12` the difference is under the numbers' own rounding.
#[test]
fn an_arc_past_eps_between_its_samples_is_not_read_on() {
    if eps() < 1e-9 {
        return;
    }
    let plane = Surface::Plane { frame: frame() };
    // The arc falls `1.8ε` from its top to its ends, `1.9ε` to the farther.
    let half = (3.6 * eps()).sqrt();
    let arc = |top: f64| {
        let centre = Point3::new(0.0, 0.0, top - 1.0);
        Curve3::circle(centre, Vec3::unit_y(), Size::fixture(1.0), Vec3::unit_z())
    };
    let read = |top: f64, shift: f64| {
        let (t0, t1) = (-half + shift, half + shift);
        read_incidence(&arc(top), t0, t1, &plane, band())
    };
    let between = [0.0, 0.25, 0.5, 0.75].map(|part| part * half / 32.0);
    for shift in between {
        let what = format!("shifted {shift}");
        assert_eq!(ended(&read(0.99 * eps(), shift)), "on", "{what}");
        assert_eq!(ended(&read(1.0001 * eps(), shift)), "in band", "{what}");
    }
}
