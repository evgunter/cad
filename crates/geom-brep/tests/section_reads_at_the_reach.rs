//! **The section classifiers read their gap at the reach.** The
//! axis-in-plane rows of `plane_cylinder_section` and the parallel rows
//! of `cylinder_cylinder_section` read their gap at the feet of the
//! consumed extent's centre and lever the tilt from there, so a verdict
//! does not move with where a cylinder's origin is stored or with which
//! operand comes first, and the tangent-locus witness reads the same
//! rows the same way. The cone × cylinder arm reads its pose at the
//! apex, against the cylinder's own axis.

#![allow(clippy::panic)]

use crate::shared::tol::band;
use geom::Surface;
use geom_brep::intersect::{
    ConeCylinderSection, EqualCylinderSection, PlaneCylinderSection, cone_cylinder_section,
    cylinder_cylinder_section, plane_cylinder_section,
};
use geom_brep::{ExtentBall, Reach, SectionError, TangentLocus, tangent_locus};
use geom_core::test_support::fixture_lever;
use geom_core::{Decide, Point3, UnitVec3, Vec3};

/// Where along its axis each cylinder's origin is stored, in metres
/// from the point the fixture names.
const STORED: [f64; 5] = [0.0, 10.0, -10.0, 1000.0, -1000.0];

fn plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// The radius-1 cylinder whose axis passes `through`, along `axis`
/// (unit), its origin stored `along` metres from there.
fn cylinder(through: Point3<f64>, axis: Vec3<f64>, along: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(
            through + axis * along,
            axis,
            Vec3::unit_z().cross(axis).normalize(),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// A tilt of half the zero band off `x`, toward `toward`.
fn tilted(toward: Vec3<f64>) -> Vec3<f64> {
    let theta = 0.5 * band().zero();
    Vec3::unit_x() * theta.cos() + toward * theta.sin()
}

/// **Plane × cylinder, wherever the origin is stored.** A unit cylinder
/// resting on `z = 0` along `x`, tilted half the zero band upward, read
/// over a ball of radius ½ about the touch point at `x = 0`: the tilt
/// levered from the axis's foot (1.5 m) reads `0.75·zero`, the gap at
/// that foot reads one radius, and the section is the tangent ruling at
/// every stored origin. Read at a stored origin 1000 m back, the axis
/// stood `500·zero` low and the section answered `ParallelLines`.
///
/// The witness reads the same rows: it mints in both operand orders.
#[test]
fn plane_cylinder_reads_one_verdict_at_every_stored_origin() {
    let reach = ExtentBall::fixture(Point3::origin(), 0.5);
    let axis = tilted(Vec3::unit_z());
    for along in STORED {
        let cyl = cylinder(Point3::new(0.0, 0.0, 1.0), axis, along);
        match plane_cylinder_section(&plane(), &cyl, &Reach::Ball(reach), band()) {
            Ok(PlaneCylinderSection::TangentLine(geom::Curve3::Line(geom::Line {
                origin,
                ..
            }))) => assert!(
                origin.x.abs() < 1.0 && origin.z.abs() < band().zero(),
                "stored {along} m along: the ruling is stated beside the reach, on the plane: \
                 {origin:?}"
            ),
            other => panic!("stored {along} m along: the section is the tangent ruling: {other:?}"),
        }
        for (label, a, b) in [
            ("plane, cyl", &plane(), &cyl),
            ("cyl, plane", &cyl, &plane()),
        ] {
            match tangent_locus(a, b, reach, band()) {
                Ok(TangentLocus::Line { .. }) => {}
                other => panic!("stored {along} m along, ({label}): the witness mints: {other:?}"),
            }
        }
    }
}

/// **Two parallel cylinders, in either order, wherever either origin
/// is stored.** Radius-1 cylinders with axes 2 apart at `x = 0`, the
/// second tilted half the zero band toward the first, read over a unit
/// ball about the first's axis: the gap between the feet reads 2 and
/// the tilt is levered from the nearer foot (1 m), so the section is the
/// tangent ruling and the witness mints, in both orders and at every
/// stored origin. With the second's origin stored 1000 m along, the
/// stored-origin reading answered differently by order, and the
/// witness, levering from the second operand's foot, escalated in one
/// order and minted in the other.
#[test]
fn equal_cylinders_read_one_verdict_in_either_order_at_every_stored_origin() {
    let reach = ExtentBall::fixture(Point3::origin(), 1.0);
    let toward = tilted(-Vec3::unit_y());
    for along1 in STORED {
        for along2 in STORED {
            let c1 = cylinder(Point3::origin(), Vec3::unit_x(), along1);
            let c2 = cylinder(Point3::new(0.0, 2.0, 0.0), toward, along2);
            for (label, a, b) in [("c1, c2", &c1, &c2), ("c2, c1", &c2, &c1)] {
                let at = format!("stored {along1} m, {along2} m along, ({label})");
                match cylinder_cylinder_section(a, b, &reach, band()) {
                    Ok(EqualCylinderSection::TangentLine(geom::Curve3::Line(geom::Line {
                        origin,
                        ..
                    }))) => {
                        assert!(
                            (origin - Point3::new(0.0, 1.0, 0.0)).norm() < 1e-6,
                            "{at}: the ruling is stated beside the reach: {origin:?}"
                        );
                    }
                    other => panic!("{at}: the section is the tangent ruling: {other:?}"),
                }
                match tangent_locus(a, b, reach, band()) {
                    Ok(TangentLocus::Line { .. }) => {}
                    other => panic!("{at}: the witness mints: {other:?}"),
                }
            }
        }
    }
}

/// **The tilt is levered from the foot nearer the reach, in either
/// order.** The same pair read over a unit ball about a point 5 m from
/// the first axis on the far side from the second: the nearer foot is
/// the first's at 6 m, the second's is at 8 m, and the half-zero tilt
/// reads `3·zero` from either, in band. Both orders escalate on the
/// axis row; neither reads it from a different lever than the other.
#[test]
fn the_tilt_lever_does_not_depend_on_operand_order() {
    let reach = ExtentBall::fixture(Point3::new(0.0, -5.0, 0.0), 1.0);
    let c1 = cylinder(Point3::origin(), Vec3::unit_x(), 1000.0);
    let c2 = cylinder(Point3::new(0.0, 2.0, 0.0), tilted(-Vec3::unit_y()), -1000.0);
    for (label, a, b) in [("c1, c2", &c1, &c2), ("c2, c1", &c2, &c1)] {
        match cylinder_cylinder_section(a, b, &reach, band()) {
            Err(geom_brep::SectionError::Escalated(d)) => assert_eq!(
                d.predicate,
                Some(geom_brep::CcDecision::Parallel.erased()),
                "({label}): the section escalates on the axis row"
            ),
            other => panic!("({label}): the tilt levered across the reach is in band: {other:?}"),
        }
        match tangent_locus(a, b, reach, band()) {
            Err(geom_brep::TangentLocusError::Escalated(d)) => assert_eq!(
                d.predicate,
                Some(geom_brep::CcDecision::Parallel.erased()),
                "({label}): the witness escalates on the same row"
            ),
            other => panic!("({label}): the witness reads the same lever: {other:?}"),
        }
    }
}

/// **The tilt is levered from the NEARER foot, not the farther.** The
/// pair and the ball of [`the_tilt_lever_does_not_depend_on_operand_order`]
/// (feet levers 6 m and 8 m), tilted `zero/7`: from the nearer foot the
/// tilt reads `6/7·zero`, inside the zero band, so the section is the
/// tangent ruling and the witness mints, in both orders. Pivoted on the
/// farther foot it reads `8/7·zero`, in the band, and both escalate.
/// The row above guards the other side: a lever cut to the ball's
/// radius reads its tilt as Zero.
#[test]
fn the_tilt_is_levered_from_the_nearer_foot() {
    let reach = ExtentBall::fixture(Point3::new(0.0, -5.0, 0.0), 1.0);
    let theta = band().zero() / 7.0;
    let toward = Vec3::unit_x() * theta.cos() - Vec3::unit_y() * theta.sin();
    let c1 = cylinder(Point3::origin(), Vec3::unit_x(), 1000.0);
    let c2 = cylinder(Point3::new(0.0, 2.0, 0.0), toward, -1000.0);
    for (label, a, b) in [("c1, c2", &c1, &c2), ("c2, c1", &c2, &c1)] {
        match cylinder_cylinder_section(a, b, &reach, band()) {
            Ok(EqualCylinderSection::TangentLine(_)) => {}
            other => panic!("({label}): from the nearer foot the tilt is Zero: {other:?}"),
        }
        match tangent_locus(a, b, reach, band()) {
            Ok(TangentLocus::Line { .. }) => {}
            other => panic!("({label}): the witness reads the same lever: {other:?}"),
        }
    }
}

/// **A measured lever reaches at least to the pivot's distance from
/// where it was measured.** Two nearly coaxial unit cylinders (axes half
/// a metre apart, the second tilted half the zero band), read at a
/// point 10 m off both axes with a measured length of 1. The pivot, the
/// point's foot on an axis, stands 10 m from where the length was
/// measured, so the lever is 10: the tilt reads `5·zero`, in the band,
/// and both orders escalate. Levered at the bare length, the tilt read
/// Zero and the walls' two rulings were served.
#[test]
fn a_measured_lever_reaches_the_pivots_distance() {
    let reach = Reach::fixture(Point3::new(0.0, -10.0, 0.0), 1.0);
    let c1 = cylinder(Point3::origin(), Vec3::unit_x(), 0.0);
    let c2 = cylinder(Point3::new(0.0, 0.5, 0.0), tilted(Vec3::unit_y()), 0.0);
    for (label, a, b) in [("c1, c2", &c1, &c2), ("c2, c1", &c2, &c1)] {
        match cylinder_cylinder_section(a, b, &reach.ball(), band()) {
            Err(geom_brep::SectionError::Escalated(d)) => assert_eq!(
                d.predicate,
                Some(geom_brep::CcDecision::Parallel.erased()),
                "({label}): the section escalates on the axis row"
            ),
            other => panic!("({label}): the tilt levered at the pivot is in band: {other:?}"),
        }
    }
}

/// **Cone × cylinder is read at the apex, wherever the cylinder's origin
/// is stored.** A half-angle-0.5 cone along `x` with its apex at the
/// origin, and a radius-¼ cylinder whose axis passes through the apex
/// tilted half the zero band toward `y`, read over a unit extent from
/// the apex: the tilt reads `0.5·zero`, the apex stands on the
/// cylinder's axis, and the arm mints its two coaxial circles at
/// `±R·cot α` at every stored origin. Read at a stored origin 1000 m
/// along, the axes stood `500·zero` apart and the arm refused the pose
/// as parallel and off the axis.
#[test]
fn cone_cylinder_reads_one_verdict_at_every_stored_origin() {
    let alpha: f64 = 0.5;
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
        slope: geom::ConeSlope::fixture_half_angle(alpha),
    };
    let axis = tilted(Vec3::unit_y());
    let big_r = 0.25;
    let station = big_r / alpha.tan();
    for along in STORED {
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin() + axis * along, axis, Vec3::unit_z()),
            radius: geom::Radius::fixture(big_r, geom_core::Tol::witness()),
        };
        match cone_cylinder_section(
            &cone,
            &cyl,
            ExtentBall::fixture(Point3::origin(), 1.0),
            band(),
        ) {
            Ok(ConeCylinderSection::CoaxialCircles(circles)) => {
                assert_eq!(circles.len(), 2, "stored {along} m along: both nappes");
                for (c, want) in circles.into_iter().zip([station, -station]) {
                    let geom::Curve3::Circle(the_circle @ geom::Circle { .. }) = c else {
                        panic!("stored {along} m along: a circle");
                    };
                    let carrier_frame = the_circle.frame();
                    let center = carrier_frame.origin();
                    assert!(
                        (center - Point3::new(want, 0.0, 0.0)).norm() < 1e-12,
                        "stored {along} m along: a circle at the station {want}: {center:?}"
                    );
                }
            }
            other => panic!("stored {along} m along: the coaxial circles: {other:?}"),
        }
    }
}

/// The plane×cylinder section of the wall of radius `r` about `z` and
/// the plane through `through` of normal `normal`, read over `reach`.
fn wall_cut(
    r: f64,
    through: Point3<f64>,
    normal: Vec3<f64>,
    reach: &Reach<f64>,
) -> Result<PlaneCylinderSection<f64>, geom_brep::SectionError> {
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let cut = Surface::Plane {
        frame: geom::Frame::new(through, normal, Vec3::unit_x()),
    };
    plane_cylinder_section(&cut, &wall, reach, band())
}

fn escalated(got: &Result<PlaneCylinderSection<f64>, geom_brep::SectionError>) -> bool {
    matches!(got, Err(geom_brep::SectionError::Escalated(d)) if d.predicate == Some(geom_brep::SectionPoseRead::PlaneCylinderParallel.erased()))
}

fn bounded(got: &Result<PlaneCylinderSection<f64>, geom_brep::SectionError>) -> bool {
    matches!(
        got,
        Ok(PlaneCylinderSection::Rim(_) | PlaneCylinderSection::TiltedEllipse(_))
    )
}

/// **A tilt's turn across the wall is levered at the face's reach
/// across it.** The unit wall about `z` read at `(1, 0, 0)` over a face
/// that reaches nothing along the axis and `x = 1` across the wall
/// (`Reach::Face`), cut by planes through the `x` axis (no gap, so the
/// hinge stands on the foot) whose normals lean `β` off `y` toward `z`.
/// The plane turns about the hinge by `β`, which moves the face by
/// `(1 − cos β)·x`:
/// - the plane `z = 0` and planes tilted 30° and 60° off it are bounded
///   cuts, where a lever along the axis alone reads Zero and mints
///   rulings;
/// - `(1 − cos β)·x = 1.5·Kε` is definite (an ellipse): at half the
///   reach across it reads `0.75·Kε` and escalates;
/// - `(1 − cos β)·x = 0.6·Kε` escalates: at twice the reach across it
///   reads `1.2·Kε` and serves an ellipse.
#[test]
fn a_tilts_turn_across_the_wall_is_levered_at_the_faces_reach_across() {
    let at = Point3::new(1.0, 0.0, 0.0);
    let reach = Reach::of_face(at, (UnitVec3::exact_z(), (0.0, 0.0)), fixture_lever(1.0));
    let leaning = |c: f64| Vec3::new(0.0, (1.0 - c * c).sqrt(), c);
    for degrees in [90.0_f64, 60.0, 30.0] {
        let got = wall_cut(1.0, at, leaning(degrees.to_radians().sin()), &reach);
        assert!(bounded(&got), "{degrees}°: a bounded cut, got {got:?}");
    }
    let kk = band().escalate();
    // `1 − cos β = m` at `sin β = √(m·(2 − m))`.
    let sine = |m: f64| (m * (2.0 - m)).sqrt();
    let definite = wall_cut(1.0, at, leaning(sine(1.5 * kk)), &reach);
    assert!(
        bounded(&definite),
        "1.5·Kε across the wall: an ellipse, got {definite:?}"
    );
    let in_band = wall_cut(1.0, at, leaning(sine(0.6 * kk)), &reach);
    assert!(
        escalated(&in_band),
        "0.6·Kε across the wall: in the band, got {in_band:?}"
    );
}

/// **A tangent cut is levered from its rulings' hinge.** A wall of radius
/// `r = 10¹²·ε` (1 km at the witness ε) read at `(r, 0, 0)` over a face
/// `e = 10⁴·ε` long (its lone ruling, 10 µm), and the plane through that
/// point tilted so the axis meets it at `sin β = k·ε/e`. The face leaves
/// the plane by at most `k·ε`, but the rulings the axis-in-plane lane
/// mints stand on the hinge through the foot's projection along the
/// plane's normal, `r·sin β` up the axis and `r·(1 − cos² β)` in from the
/// wall: the cut there is not the face's ruling, and levered from the
/// vertex's foot alone the lane read the gap at `r·cos β` and minted two
/// rulings `r·sin β` off the face (5–9.5 cm at the witness ε). Levered
/// from the hinge's station the tilt reads `r·sin² β = 10⁴·k²·ε`,
/// definite, and the cut is the exact ellipse. A tilt whose `r·sin² β`
/// is `0.6·Kε` escalates.
#[test]
fn a_tangent_cut_is_levered_from_its_rulings_hinge() {
    let eps = band().zero();
    let (r, e) = (1e12 * eps, 1e4 * eps);
    let at = Point3::new(r, 0.0, 0.0);
    let reach = Reach::of_face(at, (UnitVec3::exact_z(), (0.0, e)), fixture_lever(e));
    let tilted = |c: f64| Vec3::new((1.0 - c * c).sqrt(), 0.0, c);
    for k in [0.5, 0.95] {
        let got = wall_cut(r, at, tilted(k * band().zero() / e), &reach);
        assert!(bounded(&got), "k = {k}: the exact ellipse, got {got:?}");
    }
    let got = wall_cut(r, at, tilted((0.6 * band().escalate() / r).sqrt()), &reach);
    assert!(
        escalated(&got),
        "0.6·Kε at the hinge: in the band, got {got:?}"
    );
}

/// **A tangent cut turns about its rulings' hinge, not the foot.** The
/// unit wall about `z` read at `(1, 0, 0)` over a face `10·ε` long (its
/// lone ruling), cut by the plane through that point tilted to
/// `sin β = c`, `c² = 0.6·ε`. The hinge stands `r·c` up the axis from
/// the foot and on the plane, so the face moves by `c` times its axial
/// distance from the hinge's station, `r·c² = 0.6·ε`, and the turn moves
/// it by next to nothing; beside the gap the plane reads at the foot,
/// `r·(1 − cos β) = 0.3·ε`, the sum is Zero, the tangent ruling. Turned
/// about the foot, which stands `r` across the wall from the face, the
/// turn read `(1 − cos β)·r = 0.3·ε` more and escalated a cut whose
/// face it holds within the band.
#[test]
fn a_tangent_cut_turns_about_its_rulings_hinge_not_its_foot() {
    let eps = band().zero();
    let at = Point3::new(1.0, 0.0, 0.0);
    let e = 10.0 * eps;
    let reach = Reach::of_face(at, (UnitVec3::exact_z(), (0.0, e)), fixture_lever(e));
    let c = (0.6 * eps).sqrt();
    let got = wall_cut(1.0, at, Vec3::new((1.0 - c * c).sqrt(), 0.0, c), &reach);
    assert!(
        matches!(got, Ok(PlaneCylinderSection::TangentLine(_))),
        "the tangent ruling, got {got:?}"
    );
}

/// Metres per unit of the rows below: a region's lever, its window and
/// its stations scale together, the band does not.
const SCALES: [f64; 3] = [1e-2, 1.0, 10.0];

/// The cone about `x` with its apex at the origin whose radius-`½` circle
/// stands at `station`, and the radius-`½` wall whose axis passes `off`
/// from the apex along `y`, turned by `theta` toward `y`, read over the
/// ball of `radius` about `(x, y, 0)`: every length but `off` in units of
/// `m`. Answers whether a circle is listed at `+station` and at
/// `−station`, each checked to stand there.
fn stations_listed<T: Decide>(
    m: f64,
    station: f64,
    (off, theta): (f64, f64),
    ((x, y), radius): ((f64, f64), f64),
) -> Result<[bool; 2], SectionError> {
    let v = |v: Vec3<f64>| v.map(T::from_f64);
    let p = |x: f64, y: f64| Point3::new(x, y, 0.0).map(T::from_f64);
    let cone = Surface::Cone {
        frame: geom::Frame::new(p(0.0, 0.0), v(Vec3::unit_x()), v(Vec3::unit_y())),
        slope: geom::ConeSlope::fixture_half_angle(T::from_f64((0.5 / station).atan())),
    };
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(
            p(0.0, off),
            v(Vec3::new(theta.cos(), theta.sin(), 0.0)),
            v(Vec3::unit_z()),
        ),
        radius: geom::Radius::fixture_at(0.5 * m, geom_core::Tol::witness()),
    };
    let region = ExtentBall::fixture(p(x * m, y * m), T::from_f64(radius * m));
    let ConeCylinderSection::CoaxialCircles(circles) =
        cone_cylinder_section(&cone, &wall, region, band())?;
    let stands_at = |circle: &geom::Curve3<T>, side: f64| {
        let geom::Curve3::Circle(circle) = circle else {
            panic!("a circle: {circle:?}")
        };
        let off = circle.frame().origin().x - T::from_f64(side * station * m);
        matches!(
            off.sign_within(band()),
            Ok(geom_core::Decided {
                sign: geom_core::Sign::Zero,
                ..
            })
        )
    };
    let listed = [1.0, -1.0].map(|side| circles.iter().any(|c| stands_at(c, side)));
    assert_eq!(
        listed.iter().filter(|&&l| l).count(),
        circles.len(),
        "each circle at its nappe's station: {circles:?}"
    );
    Ok(listed)
}

/// **A coaxial circle stands where the region's own window along the
/// cone's axis reaches it, on its own nappe.** The circles stand at `±1`,
/// the region a ball read at `f64` and at `Interval`, at three scales:
///
/// - `20` off the axis, its window short of both stations: neither, though
///   the ball's far side from the apex is `20` away;
/// - over one station alone, on the axis and off it: that nappe's circle;
/// - over both, off the axis: both;
/// - ending at the `+1` plane: that circle.
///
/// Red where the station is held to the far side's distance (both listed
/// in the first two), and where `|R·cot α|` stands for both nappes.
#[test]
fn a_coaxial_circle_stands_where_the_window_reaches_its_nappe() {
    fn rows<T: Decide>() {
        for m in SCALES {
            for (what, region, want) in [
                (
                    "off the axis, short of both",
                    ((0.1, 20.0), 0.5),
                    [false, false],
                ),
                ("over +1", ((1.0, 0.0), 0.5), [true, false]),
                ("over -1", ((-1.0, 0.0), 0.5), [false, true]),
                ("off the axis over +1", ((1.0, 20.0), 0.5), [true, false]),
                ("off the axis over -1", ((-1.0, 20.0), 0.5), [false, true]),
                ("off the axis over both", ((0.0, 20.0), 1.5), [true, true]),
                ("ending at +1", ((0.5, 0.0), 0.5), [true, false]),
            ] {
                let got = stations_listed::<T>(m, 1.0, (0.0, 0.0), region);
                assert!(
                    matches!(got, Ok(listed) if listed == want),
                    "scale {m}, {what}: want {want:?}, got {got:?}"
                );
            }
        }
    }
    rows::<f64>();
    rows::<geom_core::Interval>();
}

/// **A circle is left out only where the region is clear of the section
/// beside it.** The region holds `+1` and ends `short` of `−1`, on a cone of
/// `cot α = 2`: axes up to the zero band apart carry the section two zeros
/// along the axis from the circle, so the mirror circle is left out where
/// the region is decided farther than that, and listed otherwise:
///
/// - in band of that distance, `2` zeros and half the escalation short:
///   listed, and the circle the region holds is not refused for it;
/// - `1` zero past the escalation short: listed still. Red where the
///   station alone is read, which leaves it out;
/// - `2` zeros and one and a half escalations short: left out.
#[test]
fn a_circle_is_left_out_only_where_the_region_is_clear_of_the_section() {
    fn rows<T: Decide>() {
        let (zero, escalate) = (band().zero(), band().escalate());
        for m in SCALES {
            for (short, mirror) in [
                (0.0, true),
                (2.0 * zero + 0.5 * escalate, true),
                (zero + escalate, true),
                (2.0 * zero + 1.5 * escalate, false),
            ] {
                let region = ((0.5, 0.0), 1.5 - short / m);
                let got = stations_listed::<T>(m, 1.0, (0.0, 0.0), region);
                assert!(
                    matches!(got, Ok(listed) if listed == [true, mirror]),
                    "scale {m}, {:.1} zeros short: got {got:?}",
                    short / zero
                );
            }
        }
    }
    rows::<f64>();
    rows::<geom_core::Interval>();
}

/// **A circle listed past the window is held to the wall where it
/// stands.** On the narrowest cone its guard passes over a unit reach
/// (`sin α` at `1.1` of the escalation), a region over `[0, 1]` lists the
/// circle at `1.08`, eight hundredths past it. The wall's axis meets the
/// apex and leans off the cone's: by `0.8` of the zero band over the reach
/// the circle stands `0.86` off the wall and is served; by `0.97` it
/// stands `1.05` off, and the pose escalates. Red where the swing is read
/// over the region's window alone, which serves both.
#[test]
fn a_circle_past_the_window_is_held_to_the_wall_at_its_own_station() {
    fn rows<T: Decide>() {
        let zero = band().zero();
        let m = 2.0 * 1.08 * 1.1 * band().escalate();
        let region = ((0.5 / m, 0.0), 0.5 / m);
        let at = |lean: f64| stations_listed::<T>(m, 1.08 / m, (0.0, lean * zero), region);
        let got = at(0.8);
        assert!(matches!(got, Ok([true, false])), "0.86 off: got {got:?}");
        let got = at(0.97);
        assert!(
            matches!(&got, Err(SectionError::Escalated(d))
                if d.predicate.is_some_and(|p| p.name().starts_with(geom_brep::SectionPoseRead::ConeCylinderCoaxial.key()))),
            "1.05 off: got {got:?}"
        );
    }
    rows::<f64>();
    rows::<geom_core::Interval>();
}

/// **The swing reads both ends of the window.** The wall's axis passes
/// `0.3` of the zero band off the apex and leans `0.95` over the reach, so
/// it crosses the cone's near one end of the window `[−1, 1]` and stands
/// `1.25` off at the other: the pose escalates whichever end that is, and
/// whichever way the wall's axis is named. Red where the greatest distance
/// is read at either end alone.
#[test]
fn the_swing_reads_both_ends_of_the_window() {
    fn rows<T: Decide>() {
        let zero = band().zero();
        for lean in [0.95 * zero, -0.95 * zero] {
            for turn in [0.0, core::f64::consts::PI] {
                let got =
                    stations_listed::<T>(1.0, 0.9, (0.3 * zero, lean + turn), ((0.0, 0.0), 1.0));
                assert!(
                    matches!(&got, Err(SectionError::Escalated(d))
                        if d.predicate.is_some_and(|p| p.name().starts_with(geom_brep::SectionPoseRead::ConeCylinderCoaxial.key()))),
                    "lean {lean:e}, turned {turn}: 1.25 zeros at an end, got {got:?}"
                );
            }
        }
    }
    rows::<f64>();
    rows::<geom_core::Interval>();
}

/// **The axes' swing is read over the window, and the angles at the far
/// side.** The wall passes `0.8` of the zero band off the apex.
///
/// - A ball `20` off the axis, over the station `1`: a tilt that reads
///   `0.7` of the band at the ball's far side moves the axes by a
///   twentieth of that over the window, so the wall is coaxial. Read over
///   the far side's length the sum is `1.5` bands, and escalates.
/// - A ball at station `20` on the axis, its circle there: the same tilt
///   moves the axes by `0.7` at that window, and the sum escalates. Read
///   over the ball's radius alone it would mint a circle `1.5` bands off.
/// - Off the axis again, a tilt that reads three bands at the far side
///   escalates on the tilt row, though over the window it reads `0.2`.
/// - Off the axis, a half-angle whose sine reads `30` bands at the far
///   side passes its guard, and its circles stand off the region; over the
///   window it would read under two, in band.
#[test]
fn the_swing_is_read_over_the_window_and_the_angles_at_the_far_side() {
    fn rows<T: Decide>() {
        let zero = band().zero();
        let row = |got: &Result<[bool; 2], SectionError>, name: &str| {
            matches!(got, Err(SectionError::Escalated(d))
                if d.predicate.is_some_and(|p| p.name().starts_with(name)))
        };
        let far = (1.0_f64 + 400.0).sqrt() + 0.5;
        for m in SCALES {
            let off_axis = ((1.0, 20.0), 0.5);
            let tilted = |bands: f64, lever: f64| (0.8 * zero, bands * zero / (lever * m));
            let got = stations_listed::<T>(m, 1.0, tilted(0.7, far), off_axis);
            assert!(
                matches!(got, Ok([true, false])),
                "scale {m}: coaxial over the window, got {got:?}"
            );
            let got = stations_listed::<T>(m, 20.0, tilted(0.7, 20.5), ((20.0, 0.0), 0.5));
            // `geom_brep::SectionPoseRead::ConeCylinderCoaxialFloor` where the sum is past the band's edge.
            assert!(
                row(&got, geom_brep::SectionPoseRead::ConeCylinderCoaxial.key()),
                "scale {m}: 1.5 bands at the station, got {got:?}"
            );
            if 3.0 * zero < band().escalate() {
                let got = stations_listed::<T>(m, 1.0, tilted(3.0, far), off_axis);
                assert!(
                    row(&got, geom_brep::SectionPoseRead::ConeCylinderParallel.key()),
                    "scale {m}: the tilt is levered at the far side, got {got:?}"
                );
            }
            let station = far * m / (60.0 * zero);
            let got = stations_listed::<T>(m, station, (0.0, 0.0), off_axis);
            assert!(
                matches!(got, Ok([false, false])),
                "scale {m}: the sine is levered at the far side, got {got:?}"
            );
        }
    }
    rows::<f64>();
    rows::<geom_core::Interval>();
}

/// **Two parallel walls' gap swings over the region's window along the
/// axes.** Unit walls about `x` whose axes stand `2` and `0.8` of the zero
/// band apart, read over a unit ball `20` off the axes on the far side, the
/// second tilted `0.7` of the band at the nearer foot's lever (`21`): over
/// the ball's window the axes part by a twentieth of that, so the walls
/// touch along one ruling, in either order. Read over the lever's length
/// the sum is `1.5` bands, and both orders escalate. A ball about the
/// axes reaching `21` along them escalates in both, the row's other side.
#[test]
fn a_parallel_pairs_swing_is_read_over_the_window() {
    fn rows<T: Decide>() {
        let zero = band().zero();
        let theta = 0.7 * zero / 21.0;
        let wall = |y: f64, theta: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, y, 0.0).map(T::from_f64),
                Vec3::new(theta.cos(), theta.sin(), 0.0).map(T::from_f64),
                Vec3::unit_z().map(T::from_f64),
            ),
            radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
        };
        let (c1, c2) = (wall(0.0, 0.0), wall(2.0 + 0.8 * zero, theta));
        let ball = |y: f64, r: f64| {
            ExtentBall::fixture(Point3::new(0.0, y, 0.0).map(T::from_f64), T::from_f64(r))
        };
        for (label, a, b) in [("c1, c2", &c1, &c2), ("c2, c1", &c2, &c1)] {
            let got = cylinder_cylinder_section(a, b, &ball(-20.0, 1.0), band());
            assert!(
                matches!(got, Ok(EqualCylinderSection::TangentLine(_))),
                "({label}): a touch over the window, got {got:?}"
            );
            let got = cylinder_cylinder_section(a, b, &ball(0.0, 21.0), band());
            assert!(
                matches!(&got, Err(SectionError::Escalated(d))
                    if d.predicate.is_some_and(|p| p.name().starts_with(geom_brep::CcDecision::ParallelGap.key()))),
                "({label}): a window 21 either way swings the gap, got {got:?}"
            );
        }
    }
    rows::<f64>();
    rows::<geom_core::Interval>();
}
