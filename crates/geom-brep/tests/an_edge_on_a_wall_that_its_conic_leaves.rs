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
use geom_core::{Interval, Point3, Real, Size, Tol, Vec3};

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
/// samples, just past `ε`, and whose ends are nearly as far under the plane. The
/// circle is a millimetre round, so that its numbers' rounding is under the
/// difference at every `ε`.
#[test]
fn an_arc_past_eps_between_its_samples_is_not_read_on() {
    let r = 1.0 / 1024.0;
    let plane = Surface::Plane { frame: frame() };
    // The arc falls `1.8ε` from its top to its ends, `1.9ε` to the farther.
    let half = (3.6 * eps() / r).sqrt();
    let arc = |top: f64| {
        let centre = Point3::new(0.0, 0.0, top - r);
        Curve3::circle(centre, Vec3::unit_y(), Size::fixture(r), Vec3::unit_z())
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

/// **An arc is on a plane it stays within `ε` of, however long it is and
/// however its height turns along it**: rims of 1 m, each against a plane leaned
/// about a level line of its own and set so that the rim stands as far over it
/// as under. At `0.999ε` each is on the plane, and at `1.001ε` none is. Every
/// circle is off its plane over the turn.
#[test]
fn a_long_arc_on_a_leaned_plane_is_on_it_up_to_eps() {
    let lift = Interval::from_f64;
    let wide = |s: &Surface<f64>| s.fixture_at(Stated(&lift));
    let rim = Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        Size::fixture(1.0),
        Vec3::unit_x(),
    );
    for half in [0.1, 0.3, 0.7, 1.2] {
        for turned in (0..12).map(|k| f64::from(k) * TAU / 12.0) {
            // The height leans along `turned`, and `height(t) = cos(t − turned)`.
            let heights = (0..=4096)
                .map(|k| ((f64::from(k) / 2048.0 - 1.0) * half - turned).cos())
                .fold((f64::MAX, f64::MIN), |(lo, hi), h| (lo.min(h), hi.max(h)));
            let (mean, reach) = (0.5 * (heights.0 + heights.1), 0.5 * (heights.1 - heights.0));
            for (k, want) in [(0.999, "on"), (1.001, "in band")] {
                let lean = k * eps() / reach;
                let along = Vec3::new(turned.cos(), turned.sin(), 0.0);
                let level = Vec3::unit_z().cross(along);
                let normal = Vec3::unit_z() - along * lean;
                let plane = Surface::Plane {
                    frame: Frame::new(
                        Point3::new(0.0, 0.0, -mean * lean),
                        normal * (1.0 / normal.norm()),
                        level,
                    ),
                };
                let what = format!("half {half}, turned {turned}, {k} ε");
                let read = read_incidence(&rim, -half, half, &plane, band());
                assert_eq!(ended(&read), want, "{what}: {read:?}");
                let held = rim.fixture_at(Stated(lift));
                let read = read_incidence(&held, lift(-half), lift(half), &wide(&plane), band());
                assert_eq!(ended(&read), want, "{what}, over intervals: {read:?}");
                let row = chart_pcurve_over(&rim, -half, half, &plane, band())
                    .and_then(|uv| PcurveCache::certify(uv, -half, half, &rim, &plane, band()));
                assert_eq!(row.is_ok(), k < 1.0, "{what}: {:?}", row.err());
            }
        }
    }
}

/// **An edge not shown on its wall is off it only where a point of it is**: a
/// slim elliptic wall's metres are its round image's, so the bound of an edge
/// near its flat side is many times the edge's distance. Half an `ε` off, that
/// bound is past the band and shows nothing, and the edge is in band. A hundred
/// off, the edge is.
#[test]
fn an_edge_whose_bound_is_loose_is_in_band_and_not_off() {
    let wall = Surface::EllipticCylinder {
        frame: frame(),
        section: geom::SectionAxes::fixture(0.03125, 1.0, Tol::witness()),
    };
    let at = Point3::new(0.03125, 0.0, 0.25);
    for (k, want) in [(0.5, "in band"), (100.0, "off")] {
        for (which, carrier) in conics(at, Vec3::unit_x(), Vec3::unit_y(), k * eps())
            .into_iter()
            .enumerate()
        {
            let [t0, t1] = edge(&carrier);
            let read = read_incidence(&carrier, t0, t1, &wall, band());
            assert_eq!(ended(&read), want, "conic {which}, {k} ε off: {read:?}");
        }
    }
}

/// **What a chart's anchor is rounded by is charged to the edge**: a plane held
/// at a point so far off that its place at the edge is not known to `ε`. The
/// edge is computed on it, and is not shown on it.
#[test]
fn an_edge_on_a_plane_held_far_off_is_not_shown_on_it() {
    let normal = Vec3::new(0.48, 0.6, 0.64);
    let along = Vec3::new(0.8, 0.0, -0.6);
    let far = |reach: f64| Surface::Plane {
        frame: Frame::new(Point3::origin() + along * reach, normal, along),
    };
    let carrier = Curve3::circle(Point3::origin() - normal, along, Size::fixture(1.0), normal);
    let [t0, t1] = edge(&carrier);
    let read = |plane| read_incidence(&carrier, t0, t1, &plane, band());
    assert_eq!(ended(&read(far(1.0))), "on");
    let read = read(far(eps() / f64::EPSILON));
    assert_eq!(ended(&read), "in band", "{read:?}");
}
