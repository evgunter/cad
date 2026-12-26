//! M2 PR 3 adversarial review — certification-layer attacks
//! (falsification targets 1, 3, 4, 7 of the review spec).
//!
//! Convention: tests named `survives_*` are attacks the implementation
//! correctly resisted, promoted to CI verbatim. Tests named `fixed_*`
//! were the review's `finding_*` pins of defective behavior, FLIPPED by
//! the fix pass to assert the corrected behavior — each keeps its
//! finding lineage in its doc comment.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_6, PI, TAU};
use geom_core::test_support::fixture_lever;

use crate::shared::surf::table;
use crate::shared::tol::{band, eps};
use geom::Curve3;
use geom::Surface;
use geom_brep::recourse::Refused;
use geom_brep::{
    CertCheck, CertifyError, DihedralClass, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec,
    MappedCurve, MappedSource, NewellError, SketchSegment, SurfacePair, classify_dihedral,
    newell_plane,
};
use geom_brep::{ForwardReading, StatedSpan, WindingReading};
use geom_core::{Affine3, Arc2, Point2, Point3, Vec3};

// =====================================================================
// Target 1 — certification aliasing: is the 9-sample schedule enough?
// =====================================================================
//
// Algebra: for a circle carrier certified pointwise against a mapped
// description at N = 9 uniform samples, matching at >= 3 distinct
// points forces carrier circle == description circle AS A SET, and the
// per-sample angular discrepancy must vanish mod tau. With uniform
// samples s = i/8 that means (Delta - theta)·i/8 ≡ 0 (mod tau), i.e.
// Delta = theta + 8·k·tau: ANY carrier interval that winds 8k extra
// full turns aliases the schedule EXACTLY. 9 samples do NOT pin the
// winding number — the counterexample family below. (Lines are safe:
// affine-in-s residuals vanish identically after 2 matches.)

/// FIXED (was `finding_winding_aliased_arc_interval_certifies`): a
/// quarter-arc description against a carrier whose stored interval
/// winds EIGHT extra full turns — every schedule sample lands on the
/// true point (the extra 8·tau contributes i whole turns at sample i),
/// so the 9-sample schedule alone was aliased. The fix (S1): circle
/// carriers enforce the winding bound |t1 − t0| ≤ tau (refused at the
/// minting door as `CertifyError::StatedInterval`), and since the only exact aliases
/// of the uniform schedule are the 8k·tau family, the length bound
/// kills every k ≠ 0 — the pointwise sample matches then pin the
/// winding within the period.
#[test]
fn fixed_winding_aliased_arc_interval_refused() {
    // The quarter arc, counterclockwise, on the unit circle.
    let desc = MappedCurve::whole(MappedSource::PlacedSegment {
        segment: SketchSegment::Arc {
            a: Point2::new(1.0, 0.0),
            b: Point2::new(0.0, 1.0),
            arc: Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: 1.0,
                sweep: FRAC_PI_2,
            },
        },
        place: Affine3::identity(),
    });
    let mk = |t1: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Scaffold(desc),
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )),
        param_start: 0.0,
        param_end: t1,
    };
    let p0 = Point3::new(1.0, 0.0, 0.0);
    let p1 = Point3::new(0.0, 1.0, 0.0);
    // WRONG: 8 extra full windings — the exact schedule alias. Refused
    // by the winding bound, by detection.
    let aliased = mk(FRAC_PI_2 + 8.0 * TAU);
    assert_eq!(
        EdgeCurve::certify(
            aliased,
            p0,
            p1,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .unwrap_err(),
        CertifyError::StatedInterval {
            refused: StatedSpan::Winding(WindingReading::Exceeded),
        }
    );
    // The correct interval still certifies.
    EdgeCurve::certify(
        mk(FRAC_PI_2),
        p0,
        p1,
        |_| Err(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .unwrap();
}

/// FIXED (was `finding_winding_aliased_full_period_certifies`, same
/// family): a one-revolution RevolvedPoint description against a
/// NINE-revolution carrier interval — refused by the winding bound.
#[test]
fn fixed_winding_aliased_full_period_refused() {
    let center = Point3::new(1.0, 2.0, 3.0);
    let p = Point3::new(2.0, 2.0, 3.0);
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
            MappedSource::RevolvedPoint {
                point: Point2::new(2.0, 2.0),
                place: Affine3::translation(Vec3::new(0.0, 0.0, 3.0)),
                axis: geom::Line {
                    origin: center,
                    dir: geom_core::UnitVec3::exact_z(),
                },
                angle: TAU,
            },
        )),
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            center,
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )),
        param_start: 0.0,
        // WRONG: nine revolutions; the description makes one.
        param_end: 9.0 * TAU,
    };
    assert_eq!(
        EdgeCurve::certify(
            spec,
            p,
            p,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .unwrap_err(),
        CertifyError::StatedInterval {
            refused: StatedSpan::Winding(WindingReading::Exceeded),
        }
    );
}

/// SURVIVES: the non-aliased wrong carriers of the assignment are all
/// rejected — wrong radius, wrong center, shifted line, and an interval
/// misaligned with s ∈ [0, 1] (endpoint pinning catches it). Windings
/// that are NOT multiples of 8 full turns are rejected too (the
/// schedule only aliases at 8k·tau).
#[test]
fn survives_wrong_carriers_are_rejected() {
    let arc = MappedCurve::whole(MappedSource::PlacedSegment {
        segment: SketchSegment::Arc {
            a: Point2::new(1.0, 0.0),
            b: Point2::new(0.0, 1.0),
            arc: Arc2 {
                centre: Point2::new(0.0, 0.0),
                radius: 1.0,
                sweep: FRAC_PI_2,
            },
        },
        place: Affine3::identity(),
    });
    let p0 = Point3::new(1.0, 0.0, 0.0);
    let p1 = Point3::new(0.0, 1.0, 0.0);
    let base = |carrier, t0: f64, t1: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Scaffold(arc),
        carrier,
        param_start: t0,
        param_end: t1,
    };
    // Wrong radius (center shifted to keep endpoints pinned is not even
    // possible for r != 1 through both endpoints + circular samples;
    // plain wrong radius fails at pinning already).
    let wrong_radius = base(
        geom_brep::StatedCurve::new(Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.5),
            Vec3::unit_x(),
        )),
        0.0,
        FRAC_PI_2,
    );
    assert!(
        EdgeCurve::certify(
            wrong_radius,
            p0,
            p1,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .is_err()
    );
    // Wrong center, radius adjusted so both endpoints still lie on the
    // carrier: center on the perpendicular bisector of the chord.
    // Interior samples leave the described locus -> rejected.
    let c = Point3::new(-0.5, -0.5, 0.0);
    let wrong_center = base(
        geom_brep::StatedCurve::new(Curve3::circle(
            c,
            Vec3::unit_z(),
            geom_core::Size::fixture(c.distance(p0)),
            (p0 - c) / c.distance(p0),
        )),
        0.0,
        // Angle subtended at the false center.
        2.0 * ((p0.distance(p1) / 2.0) / c.distance(p0)).asin(),
    );
    assert!(
        EdgeCurve::certify(
            wrong_center,
            p0,
            p1,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .is_err()
    );
    // A 1-turn (not 8k) extra winding IS caught by the interior samples.
    let one_turn = base(
        geom_brep::StatedCurve::new(Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )),
        0.0,
        FRAC_PI_2 + TAU,
    );
    assert!(
        EdgeCurve::certify(
            one_turn,
            p0,
            p1,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .is_err()
    );
    // Shifted line vs line description.
    let l0 = Point3::origin();
    let l1 = Point3::new(1.0, 0.0, 0.0);
    let mut line = EdgeCurveSpec::line_between(l0, l1);
    line.carrier = geom_brep::StatedCurve::new(Curve3::line(
        Point3::new(0.0, 100.0 * eps(), 0.0),
        geom_core::UnitVec3::exact_x(),
    ));
    assert!(
        EdgeCurve::certify(
            line,
            l0,
            l1,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .is_err()
    );
    // Interval affinely misaligned with s ∈ [0,1]: same correct circle,
    // parameters shifted a quarter turn — endpoint pinning fires.
    let shifted = base(
        geom_brep::StatedCurve::new(Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )),
        FRAC_PI_2,
        PI,
    );
    assert!(matches!(
        EdgeCurve::certify(
            shifted,
            p0,
            p1,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .unwrap_err(),
        CertifyError::ResidualExceeded {
            check: CertCheck::EndpointStart,
            ..
        }
    ));
}

// =====================================================================
// Target 1/4 — Intersection carriers: what does certification pin?
// =====================================================================

/// SURVIVES (baseline): the honest partial rim — a half-circle arc as
/// the Intersection of a cap plane and a cylinder — certifies, and is
/// classified transverse (gradients are exactly perpendicular).
#[test]
fn survives_plane_cylinder_partial_rim_certifies() {
    let (keys, lookup) = table(vec![
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        },
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        },
    ]);
    let p0 = Point3::new(1.0, 0.0, 0.0);
    let p1 = Point3::new(-1.0, 0.0, 0.0);
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(keys[0], keys[1]),
            selector: geom_brep::CurveSelector::Witness(Point3::new(0.0, 1.0, 0.0)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )),
        param_start: 0.0,
        param_end: PI,
    };
    EdgeCurve::certify(
        spec,
        p0,
        p1,
        &lookup,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .unwrap();
}

/// FIXED (was `finding_intersection_arc_side_and_winding_unpinned`):
/// with the same endpoints, the carrier taking the COMPLEMENTARY arc
/// and the carrier winding an extra 1.5 turns both certified — every
/// sample lay on both surfaces and the endpoints pinned, so the stored
/// interval's arc/winding was unverified between endpoints. The fixes
/// (S2 + S1 + N1): the witness is now contractually the edge's
/// **mid-parameter point** (`CertCheck::WitnessMidpoint` pins
/// `carrier((t0+t1)/2)` to it), the winding bound caps circle spans at
/// one period, and the forward gate refuses decreasing intervals. For
/// these endpoints the complementary arc is traversable only with a
/// decreasing interval (endpoint pinning forces t0 ≡ 0, t1 ≡ π mod
/// tau), so it dies at the forward gate; the 1.5-winding interval dies
/// at the winding bound; and a complementary-arc witness would die at
/// the mid-parameter pin. Residual freedom after all three: a joint
/// whole-period translation of both ends — geometrically invisible.
#[test]
fn fixed_intersection_arc_side_and_winding_pinned() {
    let (keys, lookup) = table(vec![
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        },
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        },
    ]);
    let p0 = Point3::new(1.0, 0.0, 0.0);
    let p1 = Point3::new(-1.0, 0.0, 0.0);
    let mk = |t1: f64| EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(keys[0], keys[1]),
            selector: geom_brep::CurveSelector::Witness(Point3::new(0.0, 1.0, 0.0)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )),
        param_start: 0.0,
        param_end: t1,
    };
    // The complementary (lower) arc: t runs 0 -> −pi — a decreasing
    // interval, refused by the forward gate (N1).
    assert!(matches!(
        EdgeCurve::certify(
            mk(-PI),
            p0,
            p1,
            &lookup,
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .unwrap_err(),
        CertifyError::StatedInterval {
            refused: StatedSpan::Forward(ForwardReading::Decided(Refused::Negative { .. })),
        }
    ));
    // An extra 1.5 windings: t runs 0 -> 3·pi — over one period,
    // refused by the winding bound (S1).
    assert_eq!(
        EdgeCurve::certify(
            mk(3.0 * PI),
            p0,
            p1,
            &lookup,
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .unwrap_err(),
        CertifyError::StatedInterval {
            refused: StatedSpan::Winding(WindingReading::Exceeded),
        }
    );
    // The honest upper arc (witness at its mid-parameter point (0,1,0))
    // still certifies.
    EdgeCurve::certify(
        mk(PI),
        p0,
        p1,
        &lookup,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .unwrap();
    // And a wrong-arc WITNESS on an otherwise-honest interval is caught
    // by the mid-parameter pin (S2): witness at the lower arc's
    // midpoint, interval traversing the upper arc.
    let mut wrong_side = mk(PI);
    let EdgeDescriptionSpec::Intersection { pair, .. } = wrong_side.description else {
        panic!("mk builds an Intersection description");
    };
    wrong_side.description = EdgeDescriptionSpec::Intersection {
        pair,
        selector: geom_brep::CurveSelector::Witness(Point3::new(0.0, -1.0, 0.0)),
    };
    let refusal = EdgeCurve::certify(
        wrong_side,
        p0,
        p1,
        &lookup,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .unwrap_err();
    assert!(
        matches!(
            refusal,
            CertifyError::ResidualExceeded {
                check: CertCheck::WitnessMidpoint,
                sample: 4,
                ..
            }
        ),
        "{refusal:?}"
    );
}

/// FIXED (was
/// `finding_full_period_rim_intersection_refused_via_zero_chord`, the
/// PR 5 handoff blocker): a FULL-PERIOD rim — the circle where a cap
/// plane meets a cylinder at a genuine right angle, stored as a
/// self-loop edge — was refused as an Intersection because the
/// transversality margin folded in the edge-chord extent, and a closed
/// edge's chord is ZERO (margin 0 -> "definitely Smooth" ->
/// NotTransverse). The fix (B2): the extent arm is now
/// `geom_brep::edge_extent_inf` — for circle carriers
/// `max(chord, r·(1 − cos(Δt/2)))`, which reaches the honest carrier
/// diameter 2r at closure — so the 90° rim classifies Transverse and
/// certifies. The witness sits at the carrier's mid-parameter point
/// (t = π ⇒ (−1, 0, 0)), per the sharpened S2 witness contract.
#[test]
fn fixed_full_period_rim_intersection_certifies() {
    let (keys, lookup) = table(vec![
        Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        },
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        },
    ]);
    let p = Point3::new(1.0, 0.0, 0.0);
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(keys[0], keys[1]),
            // The mid-parameter point of t: 0 → tau is carrier(pi).
            selector: geom_brep::CurveSelector::Witness(Point3::new(-1.0, 0.0, 0.0)),
        },
        carrier: geom_brep::StatedCurve::new(Curve3::circle(
            Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        )),
        param_start: 0.0,
        param_end: TAU,
    };
    EdgeCurve::certify(
        spec,
        p,
        p,
        &lookup,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .unwrap();
}

// =====================================================================
// Target 3 — dihedral lever-arm honesty.
// =====================================================================

/// (b) SURVIVES: exact tangency never reads Transverse; a true corner
/// at a healthy arm never reads Smooth. (Re-run under the CI epsilon
/// matrix — thresholds here are run-scaled.)
#[test]
fn survives_exact_tangency_and_true_corner_classify_definitely() {
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    // Cylinder resting on the plane: exact tangency along the contact
    // generator through the origin.
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 2.0), Vec3::unit_y(), Vec3::unit_x()),
        radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
    };
    assert_eq!(
        classify_dihedral(
            &plane,
            &cyl,
            Point3::origin(),
            geom_brep::ReachBounds::exact(fixture_lever(10.0)),
            band()
        )
        .map(|d| d.class())
        .unwrap(),
        DihedralClass::Smooth
    );
    // True corner: perpendicular planes at arm 1.
    let wall = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
    };
    assert_eq!(
        classify_dihedral(
            &plane,
            &wall,
            Point3::origin(),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band()
        )
        .map(|d| d.class())
        .unwrap(),
        DihedralClass::Transverse
    );
}

/// (a) FIXED (was
/// `finding_sub_epsilon_cone_arm_reads_definitely_smooth`): near the
/// cone apex the arms collapse; a collapsed lever arm used to map
/// every angle into the Zero band, so a ~60-degree transverse wedge at
/// rho <= eps read **definitely Smooth**. The fix (B2): the
/// collapsed-arm gate — `classify_dihedral` decides the arm first
/// (predicate "dihedral_arm") and a coincident-with-zero arm ESCALATES
/// (Indeterminate), never classifies definitely.
#[test]
fn fixed_sub_epsilon_cone_arm_escalates() {
    let cone = Surface::Cone {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        slope: geom::ConeSlope::fixture_half_angle(FRAC_PI_6),
    };
    let tan_a = FRAC_PI_6.tan();
    // A cone point at radial distance rho from the axis (on the locus).
    let at = |rho: f64| Point3::new(rho, 0.0, rho / tan_a);
    let plane_through = |p: Point3<f64>| Surface::Plane {
        frame: geom::Frame::new(p, Vec3::unit_z(), Vec3::unit_x()),
    };
    // Healthy arm: definitely transverse (sin theta = cos alpha ~ 0.87).
    let p = at(1.0);
    assert_eq!(
        classify_dihedral(
            &cone,
            &plane_through(p),
            p,
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band()
        )
        .map(|d| d.class())
        .unwrap(),
        DihedralClass::Transverse
    );
    // In-band arm: honest escalation, as before.
    let p = at(3.0 * eps());
    assert!(
        classify_dihedral(
            &cone,
            &plane_through(p),
            p,
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band()
        )
        .map(|d| d.class())
        .is_err()
    );
    // Collapsed arm: now an honest escalation naming the arm gate —
    // never a definite classification. It quotes the wedge the arm
    // meters (PR 3513's fifth fix pass), under that reading's own name.
    let p = at(0.5 * eps());
    let err = classify_dihedral(
        &cone,
        &plane_through(p),
        p,
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
    )
    .map(|d| d.class())
    .unwrap_err();
    assert_eq!(
        (err.rung(), err.diag().predicate),
        (geom_brep::WedgeRung::Arm, Some(sub_eps_arm_quotes()))
    );
}

/// The reading a sub-ε arm's escalation quotes: the wedge it meters,
/// where the arm offers a tolerance to decide both; its own name where
/// that tolerance, half ε over K, lies at or below `EPS_MIN` and is
/// withheld (D4 ¶4), as at CI's 1e-12 row.
fn sub_eps_arm_quotes() -> geom_core::Predicate {
    let b = band();
    if b.offer_deciding(0.5 * eps()).is_some() {
        geom_brep::WedgeRead::ArmWedge.erased()
    } else {
        geom_brep::WedgeRead::Arm.erased()
    }
}

/// (c) FIXED (was `finding_sub_epsilon_chord_true_corner_reads_smooth`):
/// a true right-angle corner on a sub-epsilon (or exactly zero) extent
/// used to read definitely Smooth. Now the collapsed-arm gate
/// escalates both cases — "arm too small to say" is an escalation,
/// never a classification (B2). (Closed edges no longer reach this
/// gate through their chord at all: certification and tier 3 pass the
/// honest carrier-derived extent — see
/// `fixed_full_period_rim_intersection_certifies`.)
#[test]
fn fixed_sub_epsilon_extent_true_corner_escalates() {
    let floor = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let wall = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
    };
    // The arm gate escalates, quoting the wedge it meters where that is
    // nonzero and the arm offers a tolerance, and its own decided zero
    // where the arm is exactly zero.
    let err = classify_dihedral(
        &floor,
        &wall,
        Point3::origin(),
        geom_brep::ReachBounds::exact(fixture_lever(0.5 * eps())),
        band(),
    )
    .map(|d| d.class())
    .unwrap_err();
    assert_eq!(
        (err.rung(), err.diag().predicate),
        (geom_brep::WedgeRung::Arm, Some(sub_eps_arm_quotes())),
        "sub-eps extent"
    );
    let err = classify_dihedral(
        &floor,
        &wall,
        Point3::origin(),
        geom_brep::ReachBounds::exact(fixture_lever(0.0)),
        band(),
    )
    .map(|d| d.class())
    .unwrap_err();
    assert_eq!(
        (err.rung(), err.diag().predicate),
        (
            geom_brep::WedgeRung::Arm,
            Some(geom_brep::WedgeRead::Arm.erased())
        ),
        "zero extent"
    );
}

/// **A collapsed spline meter refuses as the meter's decision**, not as
/// an unreadable span margin. A degree-2 net along the z axis (the
/// intersection of the planes x = 0 and y = 0) that stalls at its end —
/// its last two control points coincide — has a speed floor of exactly
/// zero, and one that turns back on itself a floor below zero: neither
/// has a metre scale for its stored interval. Each carries the meter's
/// own verdict and ends alike, in its lever and that a floor reached
/// otherwise is the meter's limit, and never in the poisoned-margin
/// note; a poisoned net
/// keeps the note, under the meter's own check.
#[test]
fn a_collapsed_spline_meter_refuses_as_the_meter_decision() {
    use std::sync::Arc;

    use geom::NurbsCurve3;
    use geom_brep::certify::NOT_A_SAMPLE;
    use geom_brep::keys::SurfaceKey;
    use geom_brep::recourse::Reading;
    use geom_core::spline::KnotVector;
    const LEVER: &str = "Recourse: move the geometry so this spline edge runs steadily forward, \
                         never stalling or turning back";
    let net = |degree: usize, control: &[f64]| {
        let n = control.len();
        let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
        assert_eq!(knots.len(), n + degree + 1, "a single-span clamped net");
        let knots = KnotVector::clamped(knots, degree).expect("knots");
        let control = control.iter().map(|&z| Point3::new(0.0, 0.0, z)).collect();
        let net = NurbsCurve3::new(knots, control, vec![1.0; n]).expect("the net builds");
        Curve3::Nurbs(Arc::new(net))
    };
    let certify = |carrier: Curve3<f64>| {
        let mut arena: slotmap::SlotMap<SurfaceKey, Surface<f64>> = slotmap::SlotMap::with_key();
        let s1 = arena.insert(Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
        });
        let s2 = arena.insert(Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_y(), Vec3::unit_x()),
        });
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(carrier.eval(0.5)),
            },
            carrier: geom_brep::StatedCurve::new(carrier.clone()),
            param_start: 0.0,
            param_end: 1.0,
        };
        let (start, end) = (carrier.eval(0.0), carrier.eval(1.0));
        EdgeCurve::certify(
            spec,
            start,
            end,
            |k| arena.get(k).cloned().ok_or(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified(),
        )
        .unwrap_err()
    };
    for (name, control, zero) in [
        ("stalls", [0.0, 1.0, 1.0], true),
        ("turns back", [0.0, 1.0, 0.5], false),
    ] {
        let err = certify(net(2, &control));
        match err {
            CertifyError::SpanMeterCollapsed {
                verdict: Refused::Zero(_),
            } => assert!(zero, "{name}: {err:?}"),
            CertifyError::SpanMeterCollapsed {
                verdict: Refused::Negative { .. },
            } => assert!(!zero, "{name}: {err:?}"),
            other => panic!("{name}: the meter must refuse as its own decision: {other:?}"),
        }
        assert_eq!(
            err.decision().map(|(check, _)| check),
            Some(CertCheck::ParamSpanMeter),
            "{name}"
        );
        let text = err.render(Reading::Build);
        assert!(!text.contains("unreadable"), "{name}: {text}");
        let want = format!(
            "{LEVER}; if it does neither, the speed floor has reached its limit, which is worth \
             reporting"
        );
        assert!(text.ends_with(&want), "{name}: {text}");
    }
    // A net whose control points all coincide has no chord to project
    // on: its floor is poison, which stays undecided under the meter's
    // own check and keeps the note.
    let err = certify(net(1, &[1.0, 1.0]));
    assert!(
        matches!(
            err,
            CertifyError::Escalated {
                check: CertCheck::ParamSpanMeter,
                sample: NOT_A_SAMPLE,
                ..
            }
        ),
        "{err:?}"
    );
    let text = err.render(Reading::Build);
    assert!(
        text.ends_with(&format!("{LEVER}; {}", geom_core::UNREADABLE_MARGIN_NOTE)),
        "{text}"
    );
}

/// (c) SURVIVES: huge edges on tight features — the curvature arm caps
/// the chord, so a long edge on a tight cylinder still escalates through
/// the honest small arm rather than classifying off the huge chord.
#[test]
fn survives_curvature_arm_caps_huge_chord() {
    // A cylinder of radius three times the band's escalation edge (a
    // radius its witness holds) against a plane tilted from tangency by
    // an angle whose sine puts `sin θ · r` at the band's middle: in the
    // band over the curvature arm `r`, and far past it over the
    // kilometre chord, which would be a false definite.
    let b = band();
    let r = 3.0 * b.escalate();
    let sin = f64::midpoint(b.zero(), b.escalate()) / r;
    let cyl = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, r), Vec3::unit_y(), Vec3::unit_x()),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let tilted = Surface::Plane {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(sin, 0.0, (1.0 - sin * sin).sqrt()),
            Vec3::unit_y(),
        ),
    };
    assert!(
        sin * 1000.0 > b.escalate(),
        "the control: the wedge over the chord alone is past the band"
    );
    assert!(
        classify_dihedral(
            &tilted,
            &cyl,
            Point3::origin(),
            geom_brep::ReachBounds::exact(fixture_lever(1000.0)),
            b
        )
        .map(|d| d.class())
        .is_err(),
        "tight curvature arm must dominate a huge chord"
    );
}

// =====================================================================
// Target 4 — stored-interval reconciliation.
// =====================================================================

/// FIXED (was `finding_reversed_interval_certifies`): a DECREASING
/// parameter interval certified when description and carrier were
/// arranged consistently, violating the ratified he_plus-forward
/// increasing-parameter convention. The fix (N1): the forward span
/// gate, refused at this minting door as its caller's
/// (`CertifyError::StatedInterval`), a typed error, since the convention
/// is ratified.
#[test]
fn fixed_reversed_interval_refused() {
    let p0 = Point3::origin();
    let p1 = Point3::new(1.0, 0.0, 0.0);
    let spec = EdgeCurveSpec {
        // Description runs p1 -> p0 over s in [0,1].
        description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
            MappedSource::ExtrudedPoint {
                point: Point2::new(0.0, 0.0),
                place: Affine3::translation(p1 - Point3::origin()),
                vec: p0 - p1,
            },
        )),
        // Carrier parameterized from p0, walked BACKWARD: t: 1 -> 0.
        carrier: geom_brep::StatedCurve::new(Curve3::line(p0, geom_core::UnitVec3::exact_x())),
        param_start: 1.0,
        param_end: 0.0,
    };
    assert!(matches!(
        EdgeCurve::certify(
            spec,
            p1,
            p0,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .unwrap_err(),
        CertifyError::StatedInterval {
            refused: StatedSpan::Forward(ForwardReading::Decided(Refused::Negative { .. })),
        }
    ));
}

/// FIXED (was `finding_zero_length_edge_certifies`): a ZERO-LENGTH
/// edge — coincident endpoints, degenerate interval (t0 == t1),
/// constant description — certified (all nine samples coincide), and
/// its dihedral margin was vacuously zero. The call (N2): REFUSE at
/// certification, through the same forward span gate as N1 (a
/// degenerate span is indistinguishable from a reversed one at the
/// gate, and no M2 construction needs zero-length edges — seed states
/// are edge-free `mvfs` products, coincident-endpoint chords already
/// refused as poison, a self-loop's circle carries the full period).
#[test]
fn fixed_zero_length_edge_refused() {
    let p = Point3::new(2.0, -1.0, 5.0);
    let spec = EdgeCurveSpec {
        description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
            MappedSource::ExtrudedPoint {
                point: Point2::new(0.0, 0.0),
                place: Affine3::translation(p - Point3::origin()),
                vec: Vec3::zero(),
            },
        )),
        carrier: geom_brep::StatedCurve::new(Curve3::line(p, geom_core::UnitVec3::exact_x())),
        param_start: 0.0,
        param_end: 0.0,
    };
    assert_eq!(
        EdgeCurve::certify(
            spec,
            p,
            p,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .unwrap_err(),
        CertifyError::StatedInterval {
            refused: StatedSpan::Forward(ForwardReading::Decided(Refused::Zero(
                geom_brep::recourse::Classified {
                    margin: geom_core::MarginDiag::value(0.0),
                    band: band(),
                    predicate: geom_core::test_support::StandIn::Reading.erased()
                }
            ))),
        }
    );
}

/// The unit circle about `p + x̂`, normal `ẑ`, as a whole turn from `p`
/// round to it.
fn unit_circle_from<T: geom_core::Decide>(p: Point3<T>) -> EdgeCurveSpec<T> {
    let circle = geom::Circle::new(
        geom::Frame::of_motion(
            &geom_core::RigidMotion::half_turn_z().with_origin(p + geom_core::Vec3::unit_x()),
        ),
        geom_core::Size::one(),
    );
    let turn = circle.period().length();
    EdgeCurveSpec::arc_of_circle(
        geom_brep::StatedCurve::new(Curve3::Circle(circle)),
        T::zero(),
        turn,
    )
    .unwrap()
}

/// SURVIVES: full-period MAPPED edges are total and certify with their
/// stored (0, tau) interval, and a
/// vertices-disagreeing interval fails loudly at endpoint pinning.
#[test]
fn survives_full_period_mapped_and_endpoint_pinning() {
    let p = Point3::new(-2.0, 0.5, 7.0);
    let spec = unit_circle_from(p);
    EdgeCurve::certify(
        spec,
        p,
        p,
        |_| Err(geom_brep::SurfaceMiss::Stale),
        geom_brep::ReachBounds::exact(fixture_lever(1.0)),
        band(),
        geom_brep::NurbsLane::certified(),
    )
    .unwrap();
    // Same spec, but the edge's vertices sit elsewhere: pinning fires.
    let q = Point3::new(-2.0, 0.5, 8.0);
    let spec = unit_circle_from(p);
    assert!(matches!(
        EdgeCurve::certify(
            spec,
            q,
            q,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(1.0)),
            band(),
            geom_brep::NurbsLane::certified()
        )
        .unwrap_err(),
        CertifyError::ResidualExceeded {
            check: CertCheck::EndpointStart,
            ..
        }
    ));
}

// =====================================================================
// Target 7 — Newell honesty.
// =====================================================================

/// SURVIVES: the translate-to-origin pin at 1e8 offset (re-verified
/// independently of the in-crate test), and exact collinearity
/// escalates rather than producing a garbage plane.
#[test]
fn survives_newell_far_offset_and_collinear_escalation() {
    let off = Point3::new(1.0e8 + 0.25, 1.0e8 + 0.5, 1.0e8 + 0.125);
    let u = Vec3::new(1.0, 0.0, 0.5);
    let v = Vec3::new(0.0, 1.0, -0.25);
    let true_n = u.cross(v).normalize();
    let corner = |a: f64, b: f64| off + u * a + v * b;
    let pts = [
        corner(0.0, 0.0),
        corner(1.0, 0.0),
        corner(1.0, 2.0),
        corner(0.0, 2.0),
    ];
    let Surface::Plane { frame, .. } = newell_plane(&pts, pts[1] - pts[0], band()).unwrap() else {
        panic!("plane");
    };
    let normal = frame.axis();
    assert!(normal.cross(true_n).norm() < 1e-14);
    // Collinear chain: escalation, not a garbage certified plane.
    let line = [
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(2.0, 0.0, 0.0),
        Point3::new(3.0, 0.0, 0.0),
    ];
    assert!(matches!(
        newell_plane(&line, line[1] - line[0], band()).unwrap_err(),
        NewellError::Escalated { .. }
    ));
}

/// FIXED-BY-DOCUMENTATION (was
/// `finding_near_collinear_normal_is_noise_determined_but_certified`,
/// N3): NEAR-collinear loops whose lifts stay under eps are certified
/// with a noise-determined normal — two inputs differing by 0.2·eps
/// get near-OPPOSITE certified normals. The residual contract ("every
/// vertex within eps of the plane") is honestly met; the normal's
/// DIRECTION is inherently under-determined by such data (exact
/// collinearity escalates; the near-collinear band cannot). The N3
/// resolution: no behavior change — the under-determination is now
/// documented on `newell_plane`'s module docs ("What certification
/// does NOT pin"), and this test PINS the documented behavior.
#[test]
fn fixed_n3_near_collinear_normal_documented_under_determination() {
    let d = 0.1 * eps();
    let chain = |sign: f64| {
        [
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, sign * d, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(1.0, -sign * d, d),
        ]
    };
    let normal = |pts: &[Point3<f64>]| {
        let Surface::Plane {
            frame: carrier_frame,
            ..
        } = newell_plane(pts, pts[1] - pts[0], band()).unwrap()
        else {
            panic!("plane");
        };

        carrier_frame.axis()
    };
    let n_pos = normal(&chain(1.0));
    let n_neg = normal(&chain(-1.0));
    assert!(
        n_pos.dot(n_neg) < 0.5,
        "documented under-determination (newell docs): sub-eps perturbation \
         swings the certified normal (dot = {})",
        n_pos.dot(n_neg)
    );
}

// =====================================================================
// Interval lane (target 3d): the f64::MAX plane-arm fix and poison
// hygiene, at the certified interval scalar.
// =====================================================================
mod interval_lane {
    use super::*;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real};

    use crate::shared::point::{p3, v3};

    /// Regression for the fixed bug: plane-adjacent dihedrals must NOT
    /// poison through the curvature-arm min fold (from_f64(MAX) is a
    /// valid singleton; from_f64(inf) was NaI). Both the transverse and
    /// the smooth outcome must be definite in the interval lane.
    #[test]
    fn survives_interval_plane_dihedral_is_definite() {
        let floor: Surface<Interval> = Surface::Plane {
            frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        };
        let wall: Surface<Interval> = Surface::Plane {
            frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(1.0, 0.0, 0.0), v3(0.0, 1.0, 0.0)),
        };
        let c = classify_dihedral(
            &floor,
            &wall,
            p3(0.0, 0.0, 0.0),
            geom_brep::ReachBounds::exact(fixture_lever(Interval::from_f64(1.0))),
            band(),
        )
        .map(|d| d.class())
        .unwrap();
        assert_eq!(c, DihedralClass::Transverse);
        // Coplanar pair: definite Smooth (no poison, no escalation).
        let coplanar: Surface<Interval> = Surface::Plane {
            frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(0.0, 1.0, 0.0)),
        };
        let c = classify_dihedral(
            &floor,
            &coplanar,
            p3(0.0, 0.0, 0.0),
            geom_brep::ReachBounds::exact(fixture_lever(Interval::from_f64(1.0))),
            band(),
        )
        .map(|d| d.class())
        .unwrap();
        assert_eq!(c, DihedralClass::Smooth);
    }

    /// Plane-plane mapped-line certification runs clean end to end in
    /// the interval lane (no NaI leaks anywhere in the schedule).
    #[test]
    fn survives_interval_line_certification() {
        let p0: Point3<Interval> = p3(0.0, 0.0, 0.0);
        let p1 = p3(1.0, 0.0, 0.0);
        let spec = EdgeCurveSpec::line_between(p0, p1);
        let c = EdgeCurve::certify(
            spec,
            p0,
            p1,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(geom_core::Real::from_f64(1.0))),
            band(),
            geom_brep::NurbsLane::certified(),
        )
        .unwrap();
        let r = c.certificate().max_residual;
        assert!(r.hi().is_finite(), "no poison in the certificate: {r:?}");
    }

    /// FIXED (was
    /// `finding_interval_winding_alias_refused_only_by_the_poison`):
    /// the interval lane used to refuse the 9-revolution alias only via
    /// the blanket norm-sqrt-clamp refusal (every inexact distance
    /// enclosure degraded to Trv). With that refusal fixed (B1: tight
    /// per-component squares in `norm_squared`), the alias must STILL
    /// be refused — and now it is, by DETECTION: the circle winding
    /// bound classifies `(tau − 9·tau)·r` definitely negative through
    /// a clean (Com-decorated) enclosure and returns the typed
    /// `StatedInterval` past a full turn, not an escalation.
    #[test]
    fn fixed_interval_winding_alias_refused_by_detection() {
        let center = p3(1.0, 2.0, 3.0);
        let p = p3(2.0, 2.0, 3.0);
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
                MappedSource::RevolvedPoint {
                    point: Point2::new(Interval::from_f64(2.0), Interval::from_f64(2.0)),
                    place: Affine3::translation(v3(0.0, 0.0, 3.0)),
                    axis: geom::Line {
                        origin: center,
                        dir: geom_core::UnitVec3::exact_z(),
                    },
                    angle: Interval::from_f64(core::f64::consts::TAU),
                },
            )),
            carrier: geom_brep::StatedCurve::new(Curve3::circle(
                center,
                v3(0.0, 0.0, 1.0),
                geom_core::Size::fixture(Interval::from_f64(1.0)),
                v3(1.0, 0.0, 0.0),
            )),
            param_start: Interval::from_f64(0.0),
            param_end: Interval::from_f64(9.0 * core::f64::consts::TAU),
        };
        let err = EdgeCurve::certify(
            spec,
            p,
            p,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(geom_core::Real::from_f64(1.0))),
            band(),
            geom_brep::NurbsLane::certified(),
        )
        .unwrap_err();
        assert_eq!(
            err,
            CertifyError::StatedInterval {
                refused: StatedSpan::Winding(WindingReading::Exceeded),
            },
            "the fixed lane must refuse the alias by detection, not by a blanket Trv refusal"
        );
    }

    /// FIXED (was
    /// `finding_interval_scaffolding_self_loop_circle_uncertifiable`,
    /// BLOCKER B1): a whole-turn circle closing at its start was
    /// uncertifiable at the interval scalar: `carrier(tau)` does not
    /// reproduce the anchor's singleton exactly, the difference
    /// enclosure straddles zero, and `norm`'s old `sqrt(dot(v, v))`
    /// squared the straddle through plain interval `Mul` (negative
    /// lo), so the sqrt clamped, degraded the decoration to Trv, and
    /// every decision downstream was refused. The fix: `norm_squared`
    /// sums tight per-component squares (`powi(2)` — the interval
    /// backend's dedicated integer power),
    /// whose enclosures are `[0, hi]` with decoration preserved, so
    /// the sqrt never clamps and the endpoint residual classifies
    /// Zero through a clean enclosure. A whole turn now certifies at
    /// Interval.
    #[test]
    fn fixed_interval_whole_turn_circle_certifies() {
        let p = Point3::new(
            Interval::from_f64(7.0),
            Interval::from_f64(7.0),
            Interval::from_f64(7.0),
        );
        let spec = unit_circle_from(p);
        let curve = EdgeCurve::certify(
            spec,
            p,
            p,
            |_| Err(geom_brep::SurfaceMiss::Stale),
            geom_brep::ReachBounds::exact(fixture_lever(geom_core::Real::from_f64(1.0))),
            band(),
            geom_brep::NurbsLane::certified(),
        )
        .unwrap();
        let r = curve.certificate().max_residual;
        assert!(r.hi().is_finite(), "clean certificate, no poison: {r:?}");
    }
}
