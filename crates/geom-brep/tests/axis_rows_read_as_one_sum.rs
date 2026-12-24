//! **A position and a tilt are decided as one sum.** Each section row
//! that serves a verdict on a position datum (a gap, an axis distance,
//! an apex's stand-off) beside a term its routing row admitted (a tilt
//! levered at the reach, or the apex gap) reads that datum across the
//! consumed region (`decide_across` in `geom_core::k_stats`): the
//! zero side on `|datum| + swing`, each definite side on the datum shrunk
//! toward zero by the swing (the row's `_floor`).
//!
//! Every row poses its geometry so that the swing moves the served
//! object at first order: the tilt in the plane of the offset, the
//! consumed travel nearly the whole lever (the cylinders are a tenth of
//! a metre against a reach of two). So each pose's terms are real:
//!
//! - **split**, `0.9 + 0.9` zero bands: each row alone reads Zero, main
//!   served the tangency, coincidence or circles, and the served object
//!   stands about `1.7` bands off across the region; head escalates;
//! - **inside**, `0.4 + 0.4`: served;
//! - **floor**, a datum `K·zero + 0.3·zero` past the flip beside a swing
//!   of `0.6`: main served the definite side, a consumed point stands
//!   inside the band, and head escalates on the floor; at `K·zero +
//!   0.9·zero` the definite side is served.
//!
//! Where the split sum `1.8` reaches the escalation edge (a run's K at
//! or under 1.8), the far row decides it definite and the floor's Zero
//! escalates through its gate, so the split rows expect that name.

#![allow(clippy::panic, clippy::expect_used)]

use crate::shared::surf::at_apex;
use crate::shared::tol::band;
use geom::{Curve3, Surface};
use geom_brep::intersect::{
    ConeCylinderSection, EqualCylinderSection, PlaneConeSection, PlaneCylinderSection,
    PlaneTorusSection, cone_cylinder_section, cylinder_cylinder_section, plane_cone_section,
    plane_cylinder_section, plane_torus_section,
};
use geom_brep::{
    ExtentBall, OpenConic, Reach, SectionError, TangentLocus, TangentLocusError, tangent_locus,
};
use geom_core::test_support::fixture_lever;
use geom_core::{Band, Point3, Vec3};

/// Each term's share of the zero band where the sum escalates, and where
/// it is served.
const SPLIT: f64 = 0.9;
const INSIDE: f64 = 0.4;
/// A floor pose's swing, and its datum past the escalation edge where
/// the floor escalates and where it is served.
const SWING: f64 = 0.6;
const FLOOR_IN: f64 = 0.3;
const FLOOR_OUT: f64 = 0.9;

/// The cylinders' radius, and the reach's radius about a point a radius
/// off the axis: the tilt's lever is `R + RHO`, its travel `RHO`.
const R: f64 = 0.1;
const RHO: f64 = 2.0;
const LEVER: f64 = R + RHO;

fn zero() -> f64 {
    band().zero()
}

/// The datum of a floor pose, `sign·(K + past)` zero bands.
fn past_edge(sign: f64, past: f64) -> f64 {
    sign * (band().escalate() + past * zero())
}

/// The row a split pose escalates on: the far row while its sum is in
/// the band, else the floor's gate.
fn split_row(row: &str) -> String {
    if 2.0 * SPLIT * zero() < band().escalate() {
        row.to_string()
    } else {
        format!("{row}Floor")
    }
}

fn escalated_on<T: std::fmt::Debug>(
    got: &Result<T, SectionError>,
    row: geom_core::Predicate,
) -> bool {
    matches!(got, Err(SectionError::Escalated(d)) if d.predicate == Some(row))
}

fn witness_escalated_on(
    got: &Result<TangentLocus<f64>, TangentLocusError>,
    row: geom_core::Predicate,
) -> bool {
    matches!(got, Err(TangentLocusError::Escalated(d)) if d.predicate == Some(row))
}

/// The unit vector `cos θ·from + sin θ·toward` (both unit, ⊥).
fn turned(from: Vec3<f64>, toward: Vec3<f64>, theta: f64) -> Vec3<f64> {
    from * theta.cos() + toward * theta.sin()
}

/// The plane `z = 0` and a radius-`R` cylinder along `x` tilted up, its
/// axis through `(0, 0, R + lift)` (the gap row's datum `−lift`), read
/// over the ball of radius `RHO` about the origin: the tilt reads
/// `tilt` at its lever `LEVER`, and lifts the far end of the reach by
/// `tilt·RHO/LEVER`.
fn plane_and_wall(
    tilt: f64,
    lift: f64,
    band: Band,
) -> Result<PlaneCylinderSection<f64>, SectionError> {
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, R + lift),
            turned(Vec3::unit_x(), Vec3::unit_z(), tilt / LEVER),
            Vec3::unit_y(),
        ),
        radius: geom::Radius::fixture(R, geom_core::Tol::witness()),
    };
    let reach = Reach::Ball(ExtentBall::fixture(Point3::origin(), RHO));
    plane_cylinder_section(&plane, &wall, &reach, band)
}

/// **Plane × cylinder.** At `0.9 + 0.9` the wall stands `1.76` bands off
/// the plane at the reach's far end, where main minted the tangent
/// ruling. Both definite sides: a gap `K + 0.3` bands into the wall or
/// clear of it beside a `0.6` swing escalates on the floor (main served
/// the two rulings or nothing), `K + 0.9` serves them.
#[test]
fn plane_cylinder_decides_the_gap_and_the_tilt_as_one_sum() {
    let (z, b) = (zero(), band());
    let got = plane_and_wall(INSIDE * z, INSIDE * z, b);
    assert!(
        matches!(got, Ok(PlaneCylinderSection::TangentLine(_))),
        "inside: the tangent ruling, got {got:?}"
    );
    let got = plane_and_wall(SPLIT * z, SPLIT * z, b);
    assert!(
        escalated_on(
            &got,
            &split_row(geom_brep::SectionPoseRead::PlaneCylinderGap.erased())
        ),
        "split: escalates, got {got:?}"
    );
    for (side, label) in [(-1.0, "into the wall"), (1.0, "clear of it")] {
        let got = plane_and_wall(SWING * z, past_edge(side, FLOOR_IN), b);
        assert!(
            escalated_on(
                &got,
                geom_brep::SectionPoseRead::PlaneCylinderGapFloor.erased()
            ),
            "{label}, K + 0.3 beside 0.6: escalates on the floor, got {got:?}"
        );
        let got = plane_and_wall(SWING * z, past_edge(side, FLOOR_OUT), b);
        let served = if side < 0.0 {
            matches!(got, Ok(PlaneCylinderSection::ParallelLines { .. }))
        } else {
            matches!(got, Ok(PlaneCylinderSection::Empty))
        };
        assert!(served, "{label}, K + 0.9 beside 0.6: served, got {got:?}");
    }
}

/// **A straddle escalates through the floor's gate.** At the run's K a
/// swing the routing row admits (under one band) cannot carry a datum
/// from inside the zero band past the escalation edge, so this row
/// pins its own band, `K = 1.2`, where it can: a datum of `0.7` beside a
/// swing of `0.6` reads `1.3` far (definite) and `0.1` on the floor
/// (Zero), and the pose is neither verdict across the reach.
#[test]
fn a_straddling_reach_escalates_on_the_floor() {
    let z = zero();
    let narrow = Band::new(z, 1.2 * z).expect("a well-ordered band");
    let got = plane_and_wall(0.6 * z, -0.7 * z, narrow);
    assert!(
        escalated_on(
            &got,
            geom_brep::SectionPoseRead::PlaneCylinderGapFloor.erased()
        ),
        "a straddle escalates, got {got:?}"
    );
}

/// Two cylinders along `x`-ish: the first of radius `R` through the
/// origin, the second of radius `r2` through `(0, R + r2 + apart, 0)`,
/// turned in the plane of their offset by the tilt that reads `tilt` at
/// the lever `LEVER`; read over the ball of radius `RHO` about
/// `(0, R, 0)`.
fn two_walls(tilt: f64, apart: f64, r2: f64) -> (Surface<f64>, Surface<f64>, ExtentBall<f64>) {
    let c1 = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
        radius: geom::Radius::fixture(R, geom_core::Tol::witness()),
    };
    let c2 = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, R + r2 + apart, 0.0),
            turned(Vec3::unit_x(), Vec3::unit_y(), tilt / LEVER),
            Vec3::unit_z(),
        ),
        radius: geom::Radius::fixture(r2, geom_core::Tol::witness()),
    };
    (c1, c2, ExtentBall::fixture(Point3::new(0.0, R, 0.0), RHO))
}

fn pair(
    c1: &Surface<f64>,
    c2: &Surface<f64>,
    ball: ExtentBall<f64>,
) -> Result<EqualCylinderSection<f64>, SectionError> {
    cylinder_cylinder_section(c1, c2, &ball, band())
}

/// **Cylinder × cylinder, and the witness, in either order.** At
/// `0.9 + 0.9` the walls stand `1.76` bands apart at the reach's far end
/// (the section's ruling, midway, `1.3` off the far wall; the witness's,
/// on the first wall, `1.76`), where main minted both. Both definite
/// sides escalate on the floor at `K + 0.3` and serve at `K + 0.9`.
#[test]
fn cylinder_pair_decides_the_gap_and_the_tilt_as_one_sum() {
    let z = zero();
    let orders = |(c1, c2, ball): (Surface<f64>, Surface<f64>, ExtentBall<f64>)| {
        [
            (pair(&c1, &c2, ball), tangent_locus(&c1, &c2, ball, band())),
            (pair(&c2, &c1, ball), tangent_locus(&c2, &c1, ball, band())),
        ]
    };
    for (got, witness) in orders(two_walls(INSIDE * z, INSIDE * z, R)) {
        assert!(
            matches!(got, Ok(EqualCylinderSection::TangentLine(_))),
            "inside: the tangent ruling, got {got:?}"
        );
        assert!(
            matches!(witness, Ok(TangentLocus::Line { .. })),
            "inside: the witness mints, got {witness:?}"
        );
    }
    let row = split_row(geom_brep::CcDecision::ParallelGap.erased());
    for (got, witness) in orders(two_walls(SPLIT * z, SPLIT * z, R)) {
        assert!(escalated_on(&got, &row), "split: escalates, got {got:?}");
        assert!(
            witness_escalated_on(&witness, &row),
            "split: the witness escalates on the same row, got {witness:?}"
        );
    }
    for side in [-1.0, 1.0] {
        for (got, witness) in orders(two_walls(SWING * z, past_edge(side, FLOOR_IN), R)) {
            assert!(
                escalated_on(&got, geom_brep::CcDecision::ParallelGapFloor.erased()),
                "{side}: K + 0.3 beside 0.6 escalates on the floor, got {got:?}"
            );
            assert!(
                witness_escalated_on(&witness, geom_brep::CcDecision::ParallelGapFloor.erased()),
                "{side}: the witness too, got {witness:?}"
            );
        }
        for (got, _) in orders(two_walls(SWING * z, past_edge(side, FLOOR_OUT), R)) {
            let served = if side < 0.0 {
                matches!(got, Ok(EqualCylinderSection::ParallelLines { .. }))
            } else {
                matches!(got, Ok(EqualCylinderSection::Empty))
            };
            assert!(served, "{side}: K + 0.9 beside 0.6 is served, got {got:?}");
        }
    }
}

/// **The coaxial row.** Two radius-`R` cylinders whose axes stand `off`
/// apart, the second turned in the plane of the offset: at `0.9 + 0.9`
/// they stand `1.76` bands apart at the reach's far end, where main
/// called them one surface. `K + 0.3` apart beside `0.6` escalates on
/// the floor (main read them apart and served two rulings); `K + 0.9`
/// serves the rulings.
#[test]
fn cylinder_pair_decides_the_coaxial_offset_and_the_tilt_as_one_sum() {
    let z = zero();
    let coaxial = |tilt: f64, off: f64| {
        let (c1, c2, ball) = two_walls(tilt, off - 2.0 * R, R);
        pair(&c1, &c2, ball)
    };
    let got = coaxial(INSIDE * z, INSIDE * z);
    assert!(
        matches!(got, Err(SectionError::CoincidentSurfaces)),
        "inside: one surface, got {got:?}"
    );
    let got = coaxial(SPLIT * z, SPLIT * z);
    assert!(
        escalated_on(&got, &split_row(geom_brep::CcDecision::Coaxial.erased())),
        "split: escalates, got {got:?}"
    );
    let got = coaxial(SWING * z, past_edge(1.0, FLOOR_IN));
    assert!(
        escalated_on(&got, geom_brep::CcDecision::CoaxialFloor.erased()),
        "K + 0.3 beside 0.6: escalates on the floor, got {got:?}"
    );
    let got = coaxial(SWING * z, past_edge(1.0, FLOOR_OUT));
    assert!(
        matches!(got, Ok(EqualCylinderSection::ParallelLines { .. })),
        "K + 0.9 beside 0.6: apart, two rulings, got {got:?}"
    );
}

/// **The internal tangency the witness reads alone.** A radius-`R`
/// cylinder resting inside one of radius `3R` (`|r1 − r2| = 2R`), their
/// axes `2R + apart` apart: at `0.9 + 0.9` the walls stand `1.76` bands
/// off tangency at the reach's far end, where main minted the internal
/// generator. `K + 0.3` past either side escalates on the floor, and
/// `K + 0.9` refuses the tangency on the side it is past.
#[test]
fn the_witness_reads_the_internal_gap_and_the_tilt_as_one_sum() {
    let z = zero();
    let inner = |tilt: f64, apart: f64| {
        let (c1, c2, ball) = two_walls(tilt, apart - 2.0 * R, 3.0 * R);
        tangent_locus(&c1, &c2, ball, band())
    };
    let got = inner(INSIDE * z, INSIDE * z);
    assert!(
        matches!(got, Ok(TangentLocus::Line { .. })),
        "inside: the internal generator, got {got:?}"
    );
    let got = inner(SPLIT * z, SPLIT * z);
    assert!(
        witness_escalated_on(&got, &split_row(geom_brep::LocusRead::InternalGap.erased())),
        "split: escalates, got {got:?}"
    );
    for (side, apart) in [(1.0, false), (-1.0, true)] {
        let got = inner(SWING * z, past_edge(side, FLOOR_IN));
        assert!(
            witness_escalated_on(&got, geom_brep::LocusRead::InternalGapFloor.erased()),
            "{side}: K + 0.3 beside 0.6 escalates on the floor, got {got:?}"
        );
        let got = inner(SWING * z, past_edge(side, FLOOR_OUT));
        assert!(
            matches!(got, Err(TangentLocusError::NotTangent { apart: a, .. }) if a == apart),
            "{side}: K + 0.9 beside 0.6 refuses the tangency, got {got:?}"
        );
    }
}

/// The cone along `x` with its apex at the origin, its half-angle set so
/// that a radius-`R` circle stands at station `0.9`, and a radius-`R`
/// cylinder turned toward `y` by the tilt that reads `tilt` over a unit
/// extent, its axis passing `off` from the apex along `y`.
fn cone_and_wall(tilt: f64, off: f64) -> Result<ConeCylinderSection<f64>, SectionError> {
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
        half_angle: geom::HalfAngle::fixture((R / 0.9).atan()),
    };
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, off, 0.0),
            turned(Vec3::unit_x(), Vec3::unit_y(), tilt),
            Vec3::unit_z(),
        ),
        radius: geom::Radius::fixture(R, geom_core::Tol::witness()),
    };
    cone_cylinder_section(
        &cone,
        &wall,
        ExtentBall::fixture(Point3::origin(), 1.0),
        band(),
    )
}

/// **Cone × cylinder.** At `0.8 + 0.8` a circle at station `0.9` stands
/// `0.8 + 0.72` bands off the cylinder, where main minted both circles.
/// `K + 0.3` off the axis beside `0.6` escalates on the floor (main
/// routed it to the general rung as parallel and off the axis), and
/// `K + 0.9` routes.
#[test]
fn cone_cylinder_decides_the_offset_and_the_tilt_as_one_sum() {
    let z = zero();
    let got = cone_and_wall(INSIDE * z, INSIDE * z);
    assert!(
        matches!(got, Ok(ConeCylinderSection::CoaxialCircles(_))),
        "inside: the coaxial circles, got {got:?}"
    );
    let row = if 1.6 * z < band().escalate() {
        geom_brep::SectionPoseRead::ConeCylinderCoaxial.erased()
    } else {
        geom_brep::SectionPoseRead::ConeCylinderCoaxialFloor.erased()
    };
    let got = cone_and_wall(0.8 * z, 0.8 * z);
    assert!(escalated_on(&got, row), "0.8 + 0.8: escalates, got {got:?}");
    let got = cone_and_wall(SWING * z, past_edge(1.0, FLOOR_IN));
    assert!(
        escalated_on(
            &got,
            geom_brep::SectionPoseRead::ConeCylinderCoaxialFloor.erased()
        ),
        "K + 0.3 beside 0.6: escalates on the floor, got {got:?}"
    );
    let got = cone_and_wall(SWING * z, past_edge(1.0, FLOOR_OUT));
    assert!(
        matches!(got, Err(SectionError::RoutesToGeneralRung { .. })),
        "K + 0.9 beside 0.6: parallel and off the axis, got {got:?}"
    );
}

/// The ring torus `R = 1`, `r = 4R` about `z` at the origin.
fn torus() -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(1.0, 4.0 * R, geom_core::Tol::witness()),
    }
}

/// **Plane × torus, the cap lane.** A plane `lift` past the tube's crest,
/// its normal tilted off the axis so the tilt reads `tilt` at the
/// largest radius a circle of the section can have, `1 + 4R`: at
/// `0.9 + 0.9` the plane stands `1.8` bands off
/// the crest on one side, where main minted the tangent circle. Both
/// definite sides escalate on the floor at `K + 0.3` and serve at
/// `K + 0.9`.
#[test]
fn plane_torus_decides_the_cap_gap_and_the_tilt_as_one_sum() {
    let z = zero();
    let cap = |tilt: f64, lift: f64| {
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 4.0 * R + lift),
                turned(Vec3::unit_z(), Vec3::unit_x(), tilt / (1.0 + 4.0 * R)),
                Vec3::unit_y(),
            ),
        };
        plane_torus_section(&plane, &torus(), fixture_lever(2.0), band())
    };
    let got = cap(INSIDE * z, INSIDE * z);
    assert!(
        matches!(got, Ok(PlaneTorusSection::TangentCircle(_))),
        "inside: the tangent circle, got {got:?}"
    );
    let got = cap(SPLIT * z, SPLIT * z);
    assert!(
        escalated_on(
            &got,
            &split_row(geom_brep::SectionPoseRead::PlaneTorusCap.erased())
        ),
        "split: escalates, got {got:?}"
    );
    for side in [-1.0, 1.0] {
        let got = cap(SWING * z, past_edge(side, FLOOR_IN));
        assert!(
            escalated_on(
                &got,
                geom_brep::SectionPoseRead::PlaneTorusCapFloor.erased()
            ),
            "{side}: K + 0.3 beside 0.6 escalates on the floor, got {got:?}"
        );
        let got = cap(SWING * z, past_edge(side, FLOOR_OUT));
        let served = if side < 0.0 {
            matches!(got, Ok(PlaneTorusSection::ConcentricCircles { .. }))
        } else {
            matches!(got, Ok(PlaneTorusSection::Empty))
        };
        assert!(served, "{side}: K + 0.9 beside 0.6 is served, got {got:?}");
    }
}

/// A plane parallel-ish to the torus's axis, `d` off its centre along
/// `y`, its normal tilted toward the axis so the tilt reads `tilt` over
/// the extent `lever`.
fn axial_cut(tilt: f64, d: f64, lever: f64) -> Result<PlaneTorusSection<f64>, SectionError> {
    let plane = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, d, 0.0),
            turned(Vec3::unit_y(), Vec3::unit_z(), tilt / lever),
            Vec3::unit_x(),
        ),
    };
    plane_torus_section(&plane, &torus(), fixture_lever(lever), band())
}

/// **Plane × torus, the axis-in-plane lane.** A meridian circle is
/// minted about a centre `d` off the plane, and its points lean off it
/// by up to `r` times the tilt more: `geom_brep::SectionPoseRead::PlaneTorusAxisGap` decides the
/// sum. Levered at the tube radius, the tilt's lean reads its own
/// bands: at `0.9 + 0.9` main served circles `1.8` bands off the cut,
/// and head escalates; `0.4 + 0.4` is served. A plane `K + 0.3` off the
/// axis beside a `0.6` lean escalates on the floor (main served the
/// circles), and `K + 0.9` off is decided off it. The two-oval row
/// is summed: an oval plane `K + 0.3` short of the inner equator beside
/// a `0.6` tilt over the extent 2 escalates on the floor (main minted
/// the two ovals), and `K + 0.9` short mints them.
#[test]
fn plane_torus_axis_in_plane_reads_each_row_as_it_moves() {
    let z = zero();
    let tube = 4.0 * R;
    let got = axial_cut(SPLIT * z, SPLIT * z, tube);
    assert!(
        escalated_on(
            &got,
            &split_row(geom_brep::SectionPoseRead::PlaneTorusAxisGap.erased())
        ),
        "split: escalates, got {got:?}"
    );
    let got = axial_cut(INSIDE * z, INSIDE * z, tube);
    assert!(
        matches!(got, Ok(PlaneTorusSection::MeridianCircles { .. })),
        "inside: the meridian circles, got {got:?}"
    );
    let got = axial_cut(SWING * z, past_edge(1.0, FLOOR_IN), tube);
    assert!(
        escalated_on(
            &got,
            geom_brep::SectionPoseRead::PlaneTorusAxisGapFloor.erased()
        ),
        "K + 0.3 off the axis beside 0.6: escalates on the floor, got {got:?}"
    );
    let got = axial_cut(SWING * z, past_edge(1.0, FLOOR_OUT), tube);
    assert!(
        !matches!(got, Ok(PlaneTorusSection::MeridianCircles { .. }))
            && !escalated_on(&got, geom_brep::SectionPoseRead::PlaneTorusAxisGap.erased())
            && !escalated_on(
                &got,
                geom_brep::SectionPoseRead::PlaneTorusAxisGapFloor.erased()
            ),
        "K + 0.9 off the axis beside 0.6: decided off it, got {got:?}"
    );
    let short_of_equator = |past: f64| (1.0 - 4.0 * R) - past_edge(1.0, past);
    let got = axial_cut(SWING * z, short_of_equator(FLOOR_IN), 2.0);
    assert!(
        escalated_on(&got, geom::SpiricSite::PlaneTorusTwoOvalsFloor.erased()),
        "K + 0.3 beside 0.6: escalates on the floor, got {got:?}"
    );
    let got = axial_cut(SWING * z, short_of_equator(FLOOR_OUT), 2.0);
    assert!(
        matches!(got, Ok(PlaneTorusSection::SpiricOvals { .. })),
        "K + 0.9 beside 0.6: the two ovals, got {got:?}"
    );
}

/// The plane through the axis at height `h`, its normal turned off `z`
/// toward `x` so its tilt reads `tilt` at `1 + 4R`, stored with its
/// origin `s` off the axis along its own slope.
fn stored_off_axis(tilt: f64, h: f64, s: f64) -> Surface<f64> {
    let theta = tilt / (1.0 + 4.0 * R);
    let along = Vec3::new(theta.cos(), 0.0, -theta.sin());
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, h) + along * s,
            turned(Vec3::unit_z(), Vec3::unit_x(), theta),
            Vec3::unit_y(),
        ),
    }
}

/// **Plane × torus, the cap lane, wherever the plane's origin is
/// stored.** The circles are read where the plane crosses the axis, so a
/// tilt just inside the band (`0.9` of it at `1 + 4R`) is served circles
/// within the band of the cut and of the torus with the plane's origin
/// on the axis or 5 m, 50 m or 500 m off it (main read the depth at the
/// stored origin, and minted circles that far times the tilt off the
/// cut). A plane crossing the axis `K + 0.9` bands above the tube's
/// crest past its tilt's own `0.9`, its origin stored 200 m down its
/// slope, where it reads well
/// inside the tube, cuts nothing (main served it the concentric
/// circles).
#[test]
fn plane_torus_reads_the_cap_where_the_plane_crosses_the_axis() {
    let z = zero();
    let (big_r, r) = (1.0, 4.0 * R);
    for s in [0.0, 5.0, 50.0, 500.0] {
        let plane = stored_off_axis(SPLIT * z, 0.5 * r, s);
        let got = plane_torus_section(&plane, &torus(), fixture_lever(2.0), band());
        let Ok(PlaneTorusSection::ConcentricCircles { c1, c2 }) = got else {
            panic!("{s} m off: the concentric circles, got {got:?}");
        };
        let Surface::Plane { frame, .. } = plane else {
            unreachable!()
        };
        let (origin, normal) = (frame.origin(), frame.axis());
        for c in [c1, c2] {
            for k in 0..360 {
                let p = c.eval(f64::from(k) * core::f64::consts::TAU / 360.0);
                let off_plane = (p - origin).dot(normal).abs();
                let off_torus = ((p.x.hypot(p.y) - big_r).hypot(p.z) - r).abs();
                assert!(
                    off_plane <= z && off_torus <= z,
                    "{s} m off: a circle point stands {off_plane:e} off the cut and \
                     {off_torus:e} off the torus, against the band's {z:e}"
                );
            }
        }
    }
    let plane = stored_off_axis(SPLIT * z, r + past_edge(1.0, FLOOR_OUT) + SPLIT * z, 200.0);
    let got = plane_torus_section(&plane, &torus(), fixture_lever(2.0), band());
    assert!(
        matches!(got, Ok(PlaneTorusSection::Empty)),
        "a plane over the crest, stored 200 m off: nothing, got {got:?}"
    );
}

/// **Plane × cone's apex lane.** The cone of half-angle ½ along `z` with
/// its apex at the origin, and a plane `gap` off the apex whose normal
/// leans off the tangent-generator pose so the discriminant reads
/// `lean` over a unit extent: at `0.9 + 0.9` the tangent generator
/// stands `1.8` bands off the plane at the extent, where main minted it.
/// `K + 0.3` either side beside a `0.6` gap escalates on the floor (main
/// served the line pair or the apex point). At `K + 0.9` the `0.6` gap
/// cuts, on the dipping side, a hyperbola whose far branch starts
/// `0.6/(K + 0.9)` of the extent from the apex, far past the band, so it
/// is served the hyperbola and not the line pair; on the clearing
/// side, an ellipse reaching as far, served and not the apex point.
#[test]
fn plane_cone_decides_the_apex_gap_and_the_discriminant_as_one_sum() {
    let z = zero();
    let alpha: f64 = 0.5;
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let at = |gap: f64, lean: f64| {
        let beta = core::f64::consts::FRAC_PI_2 - alpha + lean;
        let normal = turned(Vec3::unit_z(), Vec3::unit_x(), beta);
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin() + normal * gap, normal, Vec3::unit_y()),
        };
        plane_cone_section(&plane, &cone, &at_apex(&cone, 1.0), band())
    };
    let got = at(INSIDE * z, INSIDE * z);
    assert!(
        matches!(got, Ok(PlaneConeSection::ApexTangentLine(Curve3::Line(_)))),
        "inside: the tangent generator, got {got:?}"
    );
    let got = at(SPLIT * z, SPLIT * z);
    assert!(
        escalated_on(
            &got,
            &split_row(geom_brep::SectionPoseRead::PlaneConeApexSection.erased())
        ),
        "split: escalates, got {got:?}"
    );
    for side in [-1.0, 1.0] {
        let got = at(SWING * z, past_edge(side, FLOOR_IN));
        assert!(
            escalated_on(
                &got,
                geom_brep::SectionPoseRead::PlaneConeApexSectionFloor.erased()
            ),
            "{side}: K + 0.3 beside 0.6 escalates on the floor, got {got:?}"
        );
        let got = at(SWING * z, past_edge(side, FLOOR_OUT));
        let served = if side > 0.0 {
            matches!(&got, Ok(PlaneConeSection::OpenConic(s)) if s.conic() == OpenConic::Hyperbola)
        } else {
            matches!(got, Ok(PlaneConeSection::TiltedEllipse(_)))
        };
        assert!(
            served,
            "{side}: K + 0.9 beside 0.6 is the conic it cuts, got {got:?}"
        );
    }
}
