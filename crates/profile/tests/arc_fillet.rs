//! **The §2c arc-carrier fillet family** on line×arc, arc×line and
//! arc×arc corners: `fillet_arc`, `arc_fillet` and `arc_fillet_arc`,
//! whose corner is never named — it is DERIVED as the two authored
//! carriers' intersection, and each side is anchored by a real on-path
//! point (the entry anchor, the incoming ray's origin, the arrival
//! spec's `p`, or `Start`).
//!
//! The suite covers M5 S2's four acceptance groups in the algebra's
//! own vocabulary: one fixture per corner class
//! (each verifying that the constructed tangencies verify clean and the
//! loop closes and validates), the refusal rows of the taxonomy as
//! [`PathError`] variants, the definitely/exactly/in-band trio of every
//! named predicate the resolution fires, and the #100 bracket demo
//! shape re-expressed with an arc leg.
//!
//! Two shapes recur, because the surface has exactly two ways to end an
//! ARC arrival: `Center { .., p: Start }` closes the loop along the
//! arrival carrier (so a loop whose fillet arrives on an arc is authored
//! ROTATED, plain part first, fillet last), and an interior `Center`
//! anchor leaves the tip ON that carrier for the next fused verb. A
//! straight arrival keeps the ordinary binders (`.toward(..).to(p)`),
//! so an arc×line corner authors forward from the entry.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use geom_core::test_support::told;

use common::{profile, segment_bits, tol};
use geom_core::Tol;
use geom_core::{Arc2, Point2};
use profile::path::{CornerReason, CornerWindow, PathNoCornerReason};
use profile::{
    ArcSweep, Center, ConstructedLoop, ConstructedProfile, FILLET_NO_CORNER_RECOURSE,
    FilletLegCarrier, NoCornerReason, Open, PathError, Profile, SketchPlane, Start,
};
use profile::{FilletLeg, OverrunLegs};

/// √3 — the y coordinate of the crossing points of the unit-spaced
/// radius-2 circles used by the arc×arc fixtures.
fn s3() -> f64 {
    3.0f64.sqrt()
}

/// The named predicate an escalation came from (panics with the actual
/// error when it is not an escalation).
fn escalated_predicate(err: &PathError<f64>) -> geom_core::Predicate {
    match err {
        PathError::Escalated { source, .. } => {
            source.predicate.unwrap_or(geom_core::UNNAMED_PREDICATE)
        }
        other => panic!("expected an escalation, got {other:?}"),
    }
}

/// Every constructed joint of `lp` must survive validation (a
/// construction is verified, never trusted). The algebra's joints are
/// asserted in the *authoring* indexing; validation re-indexes into
/// canonical order, so only the count survives the comparison there —
/// what matters is that both verify (a contradicted one is a hard
/// refusal) and that validation decides no other joint tangent.
fn validates_with_constructed_joints(lp: ConstructedLoop<f64>, expected: &[usize]) -> Profile<f64> {
    assert_eq!(lp.constructed_joints(), expected, "constructed joints");
    let vp = ConstructedProfile::new(SketchPlane::xy(), vec![lp.clone()])
        .validate(tol())
        .expect("the fillet-authored loop must validate");
    assert_eq!(
        vp.regions()[0].outer().tangent_joints().len(),
        expected.len()
    );
    assert!(
        vp.regions()[0].outer().decided_joints().is_empty(),
        "nothing decided"
    );
    profile(vec![lp.into_loop()])
}

// ------------------------------------------- fixtures, per corner class

/// **line×arc, internal tangency** (the fillet curves the same way as
/// the arc side): a quarter disc whose straight/circular corner is
/// rounded with r = 1/2. The fillet's center sits inside the arrival
/// circle, so its offset carrier is the radius R − r circle.
///
/// The arrival is an ARC, so the loop is authored rotated: entry at
/// (0, 2), the straight run down to the origin, the incoming ray east,
/// and the fillet CLOSES along the circle about the origin — the
/// derived corner is (2, 0), where that ray meets that circle.
/// Vertex chain: (0,2) → (0,0) → T1 → T2 ⤾.
fn line_arc_internal(radius: f64) -> Result<ConstructedLoop<f64>, PathError<f64>> {
    Open.at(Point2::new(0.0, 2.0))
        .line_to(Point2::new(0.0, 0.0), Tol::witness())?
        .toward(2.0, 0.0, Tol::witness())?
        .fillet_arc(
            radius,
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            Tol::witness(),
        )
        .map(|closed| closed.loop_)
}

/// **line×arc, external tangency** (the fillet curves the other way
/// from the arc side): the derived corner at (2, 0) turns right onto a
/// circle centered at (3, 0), so the fillet's offset carrier is the
/// radius R + r circle. Rotated the same way as its internal twin.
/// Vertex chain: (3,-1) → (3,-2) → (0,-2) → (0,0) → T1 → T2 ⤾.
fn line_arc_external(radius: f64) -> Result<ConstructedLoop<f64>, PathError<f64>> {
    Open.at(Point2::new(3.0, -1.0))
        .line_to(Point2::new(3.0, -2.0), Tol::witness())?
        .line_to(Point2::new(0.0, -2.0), Tol::witness())?
        .line_to(Point2::new(0.0, 0.0), Tol::witness())?
        .toward(2.0, 0.0, Tol::witness())?
        .fillet_arc(
            radius,
            Center {
                c: Point2::new(3.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            Tol::witness(),
        )
        .map(|closed| closed.loop_)
}

/// **arc×line**: the incoming side is the circular one (a concave notch
/// on the radius-2 circle about the origin), the arrival straight — so
/// the entry fused verb authors the arc side ON its carrier at (0, 2)
/// and the ordinary far-end anchor ends the straight side at (4, 0).
/// The derived corner is (2, 0). Vertex chain:
/// (0,2) → T1 → T2 → (4,0) → (4,3) → (-1,3) ⤾.
fn arc_line(radius: f64) -> Result<ConstructedLoop<f64>, PathError<f64>> {
    Open.arc_fillet(
        Center {
            c: Point2::new(0.0, 0.0),
            winding: ArcSweep::Cw,
            p: Point2::new(0.0, 2.0),
        },
        radius,
        Tol::witness(),
    )?
    .toward(1.0, 0.0, Tol::witness())?
    .to(Point2::new(4.0, 0.0), Tol::witness())?
    .line_to(Point2::new(4.0, 3.0), Tol::witness())?
    .line_to(Point2::new(-1.0, 3.0), Tol::witness())?
    .line_to(Start, Tol::witness())
    .map(|closed| closed.loop_)
}

/// **arc×arc, both tangencies internal**: the vesica of the two
/// radius-2 circles about (±1, 0), with its top corner (0, √3) rounded
/// and the loop closed by the STRAIGHT diameter between the two
/// anchors — the sharp-after-arc-arrival shape the §2c dissolution
/// restored: the arrival lands on an ordinary directed point at
/// (-1, 0), and `line_to(Start)` is the sharp seam. Both sides wind
/// counterclockwise, so σ·τ = +1 on both and both offset carriers are
/// R − r circles. Authored coordinates are the raw-builder fixture's,
/// verbatim.
fn arc_arc_internal(radius: f64) -> Result<ConstructedLoop<f64>, PathError<f64>> {
    Open.arc_fillet_arc(
        Center {
            c: Point2::new(-1.0, 0.0),
            winding: ArcSweep::Ccw,
            p: Point2::new(1.0, 0.0),
        },
        radius,
        Center {
            c: Point2::new(1.0, 0.0),
            winding: ArcSweep::Ccw,
            p: Point2::new(-1.0, 0.0),
        },
        Tol::witness(),
    )?
    .line_to(Start, Tol::witness())
    .map(|closed| closed.loop_)
}

/// **arc×arc, one internal + one external**: the same crossing circles,
/// but the outgoing leg winds the other way, so the fillet is external
/// to the first carrier (R + r) and internal to the second (R − r).
fn arc_arc_mixed(radius: f64) -> Result<ConstructedLoop<f64>, PathError<f64>> {
    Open.arc_fillet_arc(
        Center {
            c: Point2::new(-1.0, 0.0),
            winding: ArcSweep::Ccw,
            p: Point2::new(1.0, 0.0),
        },
        radius,
        Center {
            c: Point2::new(1.0, 0.0),
            winding: ArcSweep::Cw,
            p: Point2::new(3.0, 0.0),
        },
        Tol::witness(),
    )?
    .line_to(Start, Tol::witness())
    .map(|closed| closed.loop_)
}

/// The line×arc corner at the radius that consumes BOTH sides exactly
/// (r = 1): no lead-in piece, no lead-out piece, no declarations — the
/// fillet arc alone, closed straight. A half disc.
fn exact_fit_line_arc() -> ConstructedLoop<f64> {
    line_arc_internal(1.0).expect("the exact-fit radius constructs")
}

#[test]
fn line_arc_internal_validates_with_constructed_tangency() {
    let lp = line_arc_internal(0.5).expect("the fillet fits");
    // (0,2) → (0,0) → T1 on y = 0 → fillet arc → T2 on the circle ⤾.
    assert_eq!(lp.vertices().len(), 4);
    // T1 = (√2, 0) exactly: x² = (2−r)² − r² = 2 at r = 1/2.
    assert!((lp.vertices()[2].x - 2.0f64.sqrt()).abs() < 1e-15);
    assert_eq!(lp.vertices()[2].y, 0.0);
    // T2 sits on the arrival carrier to rounding — tangency by
    // construction.
    let t2 = lp.vertices()[3];
    // The claim is that T2 lies on the carrier, so measure THAT — the
    // radial residual — and not its square. |t|² − R² is 2R times the
    // radial error, so on this R = 2 carrier the squared form silently
    // asserts a quarter-ulp bound that no correctly-rounded construction
    // can meet. The residual below is 1 ulp of 2.0.
    assert!(
        (t2.x.hypot(t2.y) - 2.0).abs() <= 2.0 * f64::EPSILON,
        "T2 off the carrier by {:e}",
        (t2.x.hypot(t2.y) - 2.0).abs()
    );
    validates_with_constructed_joints(lp, &[2, 3]);
}

/// **A short run out on the arrival circle is the fillet's run out**:
/// the line×arc internal corner with its entry moved `turn` radians
/// past T2 along the radius-2 arrival circle, so the closing arc — the
/// fused verb's run out — spans a chord of about `2·turn` meters. However
/// short, that arc lies on the arrival circle, so it builds and is named
/// the fillet step's `RunOut`; the fused `fillet_arc` has no `Leg` to
/// name it instead. Below a turn of about ε/2 the corner refuses as a
/// tangent seam, and inside the band it escalates on
/// `profile::Gate::PathJunctionTurn`, so each turn is floored at Kε.
#[test]
fn a_short_closing_run_out_on_the_arrival_circle_is_named_the_run_out() {
    use profile::{Piece, PieceRole};
    let t2 = line_arc_internal(0.5).expect("the fillet fits").vertices()[3];
    let past_t2 = t2.y.atan2(t2.x);
    let floor = tol().k() * tol().eps();
    let mut turns = [1e-7_f64, 3e-8, 1e-8].map(|t| t.max(floor)).to_vec();
    turns.dedup();
    for turn in turns {
        let entry = Point2::new(2.0 * (past_t2 + turn).cos(), 2.0 * (past_t2 + turn).sin());
        let closed = Open
            .at(entry)
            .line_to(Point2::new(0.0, 0.0), Tol::witness())
            .and_then(|o| o.toward(2.0, 0.0, Tol::witness()))
            .and_then(|o| {
                o.fillet_arc(
                    0.5,
                    Center {
                        c: Point2::new(0.0, 0.0),
                        winding: ArcSweep::Ccw,
                        p: Start,
                    },
                    Tol::witness(),
                )
            })
            .unwrap_or_else(|e| panic!("entry {turn:e} rad past T2: {e:?}"));
        let pieces = &closed.structure.pieces;
        assert_eq!(
            pieces.last().copied(),
            Some(Piece {
                step: 3,
                role: PieceRole::RunOut,
            }),
            "entry {turn:e} rad past T2: {pieces:?}"
        );
        common::pinned(closed);
    }
}

#[test]
fn line_arc_external_validates_with_constructed_tangency() {
    let lp = line_arc_external(0.5).expect("the fillet fits");
    assert_eq!(lp.vertices().len(), 6);
    let t2 = lp.vertices()[5];
    // On the arrival side's carrier (center (3,0), R = 1).
    assert!(((t2.x - 3.0).powi(2) + t2.y.powi(2) - 1.0).abs() < 1e-15);
    validates_with_constructed_joints(lp, &[4, 5]);
}

#[test]
fn arc_line_validates_with_constructed_tangency() {
    let lp = arc_line(0.5).expect("the fillet fits");
    assert_eq!(lp.vertices().len(), 6);
    let t1 = lp.vertices()[1];
    // T1 on the incoming side's carrier (origin, R = 2).
    assert!((t1.x.powi(2) + t1.y.powi(2) - 4.0).abs() < 1e-15);
    // T2 on the straight arrival side y = 0.
    assert!(lp.vertices()[2].y.abs() < 1e-15);
    validates_with_constructed_joints(lp, &[1, 2]);
}

#[test]
fn arc_arc_internal_validates_with_constructed_tangency() {
    let lp = arc_arc_internal(0.5).expect("the fillet fits");
    let t1 = lp.vertices()[1];
    let t2 = lp.vertices()[2];
    assert!(((t1.x + 1.0).powi(2) + t1.y.powi(2) - 4.0).abs() < 1e-14);
    assert!(((t2.x - 1.0).powi(2) + t2.y.powi(2) - 4.0).abs() < 1e-14);
    validates_with_constructed_joints(lp, &[1, 2]);
}

#[test]
fn arc_arc_mixed_validates_with_constructed_tangency() {
    let lp = arc_arc_mixed(0.5).expect("the fillet fits");
    let t1 = lp.vertices()[1];
    let t2 = lp.vertices()[2];
    assert!(((t1.x + 1.0).powi(2) + t1.y.powi(2) - 4.0).abs() < 1e-14);
    assert!(((t2.x - 1.0).powi(2) + t2.y.powi(2) - 4.0).abs() < 1e-14);
    validates_with_constructed_joints(lp, &[1, 2]);
}

// ------------------------------------- the #100 bracket regression anchor

/// The #100 demo bracket with its incoming side re-expressed as a
/// shallow arc (carrier: center (2, −2), R = √10, through both the
/// entry (3, 1) and the derived corner (1, 1)) — the same L with the
/// same r = 1/2 inner fillet, authored through the arc-carrier door.
///
/// The straight arrival lets the loop be authored forward from the arc
/// side's own anchor: entry ON the carrier at (3, 1), fillet, the
/// arrival side ending at (1, 3), then the plain run back to the seam.
#[test]
fn bracket_with_an_arc_leg_validates_and_declares() {
    let lp = Open
        .arc_fillet(
            Center {
                c: Point2::new(2.0, -2.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(3.0, 1.0),
            },
            0.5,
            Tol::witness(),
        )
        .expect("the arc-carrier bracket fillet fits")
        .toward(0.0, 1.0, Tol::witness())
        .unwrap()
        .to(Point2::new(1.0, 3.0), Tol::witness())
        .unwrap()
        .line_to(Point2::new(0.0, 3.0), Tol::witness())
        .unwrap()
        .line_to(Point2::new(0.0, 0.0), Tol::witness())
        .unwrap()
        .line_to(Point2::new(3.0, 0.0), Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap()
        .loop_;
    // Same chain shape as the straight-leg bracket, rotated onto the
    // arc side's anchor: (3,1), T1, T2, (1,3), (0,3), (0,0), (3,0).
    assert_eq!(lp.vertices().len(), 7);
    // T2 sits on the straight arrival side x = 1, above the corner.
    assert_eq!(lp.vertices()[2].x, 1.0);
    assert!(lp.vertices()[2].y > 1.0);
    // T1 sits on the incoming side's carrier.
    let t1 = lp.vertices()[1];
    assert!(((t1.x - 2.0).powi(2) + (t1.y + 2.0).powi(2) - 10.0).abs() < 1e-14);
    validates_with_constructed_joints(lp, &[1, 2]);
}

// ------------------------------------------------- the refusal taxonomy

#[test]
fn oversized_radius_on_an_arc_side_names_the_carrier_and_angular_margin() {
    // The arrival arc side is only 10° long; r = 1/2 sets the tangent
    // point back further than that, so the trim would eat the anchor.
    let short = 10.0f64.to_radians();
    let err = Open
        .at(Point2::new(0.0, 0.0))
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(2.0 * short.cos(), 2.0 * short.sin()),
            },
            Tol::witness(),
        )
        .expect_err("the short arc side must refuse");
    // WHICH corner: the ray leaves the arrival carrier's own centre, so
    // its two crossings are (±2, 0) and only the one ahead is reached.
    crate::common::assert_corners(&err, &[(2.0, 0.0)], "the crossing ahead of the ray");
    let hit = crate::common::corners(&err)
        .iter()
        .find_map(|c| match &c.reason {
            CornerReason::AnchorOutsideTrimmedExtent { legs, overrun, .. } => {
                Some((legs.clone(), *overrun))
            }
            _ => None,
        });
    let Some((legs, overrun)) = hit else {
        panic!("expected an anchor-fit entry, got {err:?}")
    };
    assert_eq!(
        overrun,
        OverrunLegs::One(FilletLeg::Outgoing),
        "the arrival overruns: {legs:?}"
    );
    let FilletLegCarrier::Arc {
        radius,
        angular_margin,
    } = &legs[1].carrier
    else {
        panic!("the arrival is the arc side: {legs:?}")
    };
    let (setback, available) = (told(&legs[1].setback), told(&legs[1].available));
    let (radius, angular_margin) = (told(radius), told(angular_margin));
    assert!((radius - 2.0).abs() < 1e-15, "carrier radius {radius}");
    assert!(angular_margin < 0.0, "angular margin {angular_margin}");
    assert!(setback > available, "{setback} vs {available}");
    // The angular margin is the arc-length margin over R.
    assert!((angular_margin - (available - setback) / 2.0).abs() < 1e-15);
}

#[test]
fn oversized_radius_on_a_straight_side_still_names_the_straight_carrier() {
    // Same corner class, but the STRAIGHT side is the short one: its
    // ray origin sits 1/10 short of the derived corner.
    let err = Open
        .at(Point2::new(1.9, 0.0))
        .toward(1.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(0.0, 2.0),
            },
            Tol::witness(),
        )
        .expect_err("the short straight side must refuse");
    // WHICH corner: the ray starts at (1.9, 0) inside the R = 2
    // carrier, so the crossing behind it is window-discarded and the
    // one ahead, (2, 0), is the whole envelope.
    crate::common::assert_corners(&err, &[(2.0, 0.0)], "the crossing ahead of the ray");
    let hit = crate::common::corners(&err)
        .iter()
        .find_map(|c| match &c.reason {
            CornerReason::AnchorOutsideTrimmedExtent { legs, overrun, .. } => {
                Some((legs.clone(), *overrun))
            }
            _ => None,
        });
    let Some((legs, overrun)) = hit else {
        panic!("expected an anchor-fit entry, got {err:?}")
    };
    assert_eq!(
        overrun,
        OverrunLegs::One(FilletLeg::Incoming),
        "the ray overruns: {legs:?}"
    );
    assert_eq!(legs[0].carrier, FilletLegCarrier::Line);
}

#[test]
fn radius_too_large_for_the_corner_has_no_tangent_circle() {
    // The offset line y = r and the offset circle of radius 2 − r meet
    // only while r ≤ 1; beyond that no circle of radius r is tangent to
    // both carriers anywhere. The constructor door's own vocabulary is
    // carried through rather than flattened.
    let err = line_arc_internal(1.5).expect_err("no tangent circle exists");
    let PathError::NoCornerOfPair { radius, .. } = &err else {
        panic!("expected a NoCornerOfPair envelope, got {err:?}")
    };
    assert_eq!(radius.as_given(), Some(1.5));
    crate::common::assert_corners(&err, &[(2.0, 0.0)], "the reachable crossing");
    assert!(
        matches!(
            crate::common::corners(&err)[0].reason,
            CornerReason::NoTangentCircle(NoCornerReason::OffsetCarriersDisjoint)
        ),
        "that corner reports the disjoint offset carriers, got {err:?}"
    );
}

#[test]
fn a_negative_radius_is_refused_by_the_sign_gate_at_the_verb() {
    // r = 0 degenerates the arc and r < 0 mirrors the tangent points
    // past the corner: either way the constructed-tangent construction the
    // fillet promises does not exist, so the radius is classified
    // through the funnel at the fillet verb itself, before an arrival
    // can be authored against it.
    match line_arc_external(-0.5).expect_err("a negative radius must refuse") {
        PathError::NonpositiveFilletRadius { radius } => {
            assert_eq!(radius.as_given(), Some(-0.5));
        }
        other => panic!("expected NonpositiveFilletRadius, got {other:?}"),
    }
}

/// **A radius larger than BOTH leg carriers is the enclosing class, and
/// it refuses as that class.** The corner is the origin, where a
/// radius-1 carrier about (0, −1) meets a radius-1/2 carrier about
/// (1/2, 0). Both sides wind counterclockwise, so the path arrives
/// travelling −x and leaves travelling −y (a left turn, σ = +1). A
/// radius-2 fillet is larger than *both* carriers, so both offset radii
/// go negative (ρ₁ = −1, ρ₂ = −3/2): every circle of that radius tangent
/// to either carrier on this turn side contains the carrier whole, and
/// the corner sits on both carriers, so no such circle can touch the
/// corner it would round. `crates/profile/README.md` rules that
/// class permanently out, and the door names it before a candidate
/// centre exists.
///
/// This row used to be the arc×arc witness for
/// `NoCornerSideCandidate` — the offset circles do meet here, twice, and
/// both tangent circles reach their sides past the corner. That reading
/// was true and less useful: it described where the candidates landed
/// rather than why the request could never be served. The reason it
/// named keeps its home in the construction; what it has lost is its
/// ONLY witness in the workspace, and four searches across three lanes
/// found no replacement — issue #1280 carries them, their blind spots,
/// and the question of whether the reason has a producer at all.
#[test]
fn an_arc_arc_radius_larger_than_both_carriers_refuses_as_the_enclosing_class() {
    // Anchors one radian along each carrier, so both sides have real
    // extent and the arm/turn gates pass cleanly.
    let along = |cx: f64, cy: f64, r: f64, delta: f64| {
        let a = f64::atan2(-cy, -cx) + delta;
        Point2::new(cx + r * a.cos(), cy + r * a.sin())
    };
    let arc_arc_at = |r: f64| {
        Open.arc_fillet_arc(
            Center {
                c: Point2::new(0.0, -1.0),
                winding: ArcSweep::Ccw,
                p: along(0.0, -1.0, 1.0, -1.0),
            },
            r,
            Center {
                c: Point2::new(0.5, 0.0),
                winding: ArcSweep::Ccw,
                p: along(0.5, 0.0, 0.5, 1.0),
            },
            Tol::witness(),
        )
    };
    let err = arc_arc_at(2.0)
        .expect_err("a radius that swallows both carriers cannot round their corner");
    let PathError::NoCornerOfPair { radius, .. } = &err else {
        panic!("expected a NoCornerOfPair envelope, got {err:?}")
    };
    // WHICH corner: the two unit-scale carriers cross twice, and the
    // enclosing entry is the crossing the anchors bracket.
    crate::common::assert_corners(&err, &[(0.0, 0.0)], "the bracketed crossing");
    let enclosing = crate::common::corners(&err)
        .iter()
        .find_map(|c| match &c.reason {
            CornerReason::EnclosesLegCarrier {
                side,
                carrier_radius,
                offset_radius,
                largest_tangent_radius,
            } => Some((
                *side,
                told(carrier_radius),
                told(offset_radius),
                largest_tangent_radius.as_ref().map(told),
            )),
            _ => None,
        });
    match enclosing {
        Some((side, carrier_radius, offset_radius, largest_tangent_radius)) => {
            // BOTH carriers are swallowed here, and the bound named is
            // the tighter of the two: naming the incoming R = 1 would
            // endorse radii from 0.99 down to 0.51 that all re-refuse
            // with this same variant, now naming 0.5.
            assert_eq!(side, None, "both carriers are swallowed at r = 2");
            assert!(
                (carrier_radius - 0.5).abs() < 1e-15,
                "the tightest carrier is R = 1/2, got {carrier_radius}"
            );
            assert!(
                (offset_radius + 1.5).abs() < 1e-15,
                "rho = R - sigma*tau*r = 1/2 - 2 = -3/2, got {offset_radius}"
            );
            assert_eq!(radius.as_given(), Some(2.0));
            // The endorsed radius is the largest circle tangent to both
            // carriers here — (R1 + R2 - d)/2 with the centres
            // d = |(1/2, 1)| apart — and it BUILDS, which is what makes
            // the sentence a recourse rather than a direction.
            let d = 0.5f64.hypot(1.0);
            let bound = largest_tangent_radius.expect("an arc x arc corner defines the bound");
            assert!(
                (bound - (1.0 + 0.5 - d) / 2.0).abs() < 1e-15,
                "the endorsed bound {bound} is not the corner's largest tangent radius"
            );
            assert!(
                bound < carrier_radius,
                "the endorsed bound {bound} must sit below the class bound {carrier_radius}"
            );
            crate::common::below_the_bound(bound, arc_arc_at)
                .expect("the endorsed radius must build");
        }
        None => panic!("expected an enclosing entry, got {err:?}"),
    }
    // The refusal renders the constructor door's own sentence: what it
    // would swallow, and a radius that exists.
    let rendered = err.to_string();
    assert!(rendered.contains("SWALLOW"), "situation: {rendered}");
    assert!(
        rendered.contains("largest circle tangent to both has radius 0.190983"),
        "recourse: {rendered}"
    );
    // ...and it renders that number for a person, not as a round-tripped
    // f64 debug form.
    assert!(
        !rendered.contains("0.19098300562505255"),
        "the sentence renders debug floats: {rendered}"
    );
}

/// The picked fillet circle of a 3-vertex vesica chain (entry, T1, T2),
/// recovered through validation's segment classification: the one
/// radius-`r` arc. Returns (center, radius) and asserts both declared
/// joints verified on the way.
fn picked_fillet_circle(lp: ConstructedLoop<f64>, r: f64) -> (Point2<f64>, f64) {
    let p = validates_with_constructed_joints(lp, &[1, 2]);
    let vp = p.validate(tol()).expect("validates");
    vp.regions()[0]
        .outer()
        .segments()
        .iter()
        .find_map(|s| match s.kind {
            profile::SegmentKind::Arc {
                arc: Arc2 { centre, radius, .. },
                ..
            } if (radius - r).abs() < 1e-12 => Some((centre, radius)),
            _ => None,
        })
        .expect("the fillet arc classifies at its authored radius")
}

/// The vesica of the two radius-2 circles about (±1, 0), authored as ONE
/// fused act: entry ON the `centre_in` lobe's carrier at `entry`, a
/// fillet of radius `r`, and an arrival that closes back along the lobe
/// about (1, 0). Both carriers pass through the entry anchor by
/// construction, so the crossing AT that anchor is derived and then
/// discarded by the advance gate — the surviving corner is the far
/// crossing, which is never authored.
fn vesica_lens(
    entry: Point2<f64>,
    centre_in: Point2<f64>,
    w: ArcSweep,
    r: f64,
) -> ConstructedLoop<f64> {
    Open.arc_fillet_arc(
        Center {
            c: centre_in,
            winding: w,
            p: entry,
        },
        r,
        Center {
            c: Point2::new(1.0, 0.0),
            winding: w,
            p: Start,
        },
        Tol::witness(),
    )
    .expect("the lens constructs")
    .loop_
}

/// The S8 ruling flips the M5 S2 refusal: with both sides long enough
/// to contain both tangent circles the corner at (0, √3) PICKS the
/// candidate nearest it — the top pocket — instead of refusing
/// `AmbiguousFilletBranch` (retired). Exact tangency asserted; both
/// junctions declared and verified.
#[test]
fn two_corner_side_candidates_pick_the_near_one() {
    let lp = vesica_lens(
        Point2::new(0.0, -s3()),
        Point2::new(-1.0, 0.0),
        ArcSweep::Ccw,
        0.5,
    );
    // entry, T1, T2: trimmed incoming run, fillet arc, closing run.
    assert_eq!(lp.vertices().len(), 3);
    let t1 = lp.vertices()[1];
    let t2 = lp.vertices()[2];
    // Tangent points exactly on their carriers (tangency by
    // construction), and in the TOP pocket — the near candidate's.
    assert!(((t1.x + 1.0).powi(2) + t1.y.powi(2) - 4.0).abs() < 1e-14);
    assert!(((t2.x - 1.0).powi(2) + t2.y.powi(2) - 4.0).abs() < 1e-14);
    assert!(t1.y > 0.0 && t2.y > 0.0, "far pocket picked: {lp:?}");
    // The picked center is the near root of the offset circles (radius
    // 2 − r about (±1, 0)): (0, +√(1.5² − 1)) — its mirror below the
    // waist was the old refusal's other center.
    let (center, _) = picked_fillet_circle(lp, 0.5);
    assert!(center.x.abs() < 1e-14, "center {center:?}");
    assert!(
        (center.y - 1.25f64.sqrt()).abs() < 1e-14,
        "center {center:?}"
    );
}

/// The ruling's premise, pinned (S8 §2): the far tangent circle is
/// always deliberately authorable as the NEAR fillet of the OTHER
/// corner. Entering at (0, √3) and winding the other way derives the
/// crossing at (0, −√3) as the corner, and yields the circle that was
/// the far candidate of the original corner — the recovered center is
/// asserted to agree with (0, −√(1.5² − 1)) to 1e-14, and the tangent
/// points to lie on their carriers to 1e-14 (the same closed form up to
/// rounding, not bit-identity: the two authorings mirror the
/// arithmetic, which f64 does not commute with exactly).
#[test]
fn the_far_pocket_is_authored_as_the_other_corners_near_fillet() {
    let lp = vesica_lens(
        Point2::new(0.0, s3()),
        Point2::new(-1.0, 0.0),
        ArcSweep::Cw,
        0.5,
    );
    assert_eq!(lp.vertices().len(), 3);
    let t1 = lp.vertices()[1];
    let t2 = lp.vertices()[2];
    assert!(((t1.x + 1.0).powi(2) + t1.y.powi(2) - 4.0).abs() < 1e-14);
    assert!(((t2.x - 1.0).powi(2) + t2.y.powi(2) - 4.0).abs() < 1e-14);
    assert!(t1.y < 0.0 && t2.y < 0.0, "wrong pocket: {lp:?}");
    let (center, _) = picked_fillet_circle(lp, 0.5);
    assert!(center.x.abs() < 1e-14, "center {center:?}");
    assert!(
        (center.y + 1.25f64.sqrt()).abs() < 1e-14,
        "expected the original corner's far candidate, got {center:?}"
    );
}

/// S8 rung-3 pin at the fused door: the symmetric lens is the
/// configuration whose candidate-swapping symmetry class motivates the
/// documented enumeration-order residual, and the whole selection must
/// be bit-deterministic run to run (the interval-lane twin asserts the
/// same pick from the other lane).
#[test]
fn symmetric_lens_pick_is_bit_deterministic_across_runs() {
    let build = || {
        vesica_lens(
            Point2::new(0.0, -s3()),
            Point2::new(-1.0, 0.0),
            ArcSweep::Ccw,
            0.5,
        )
    };
    let a = build();
    let b = build();
    assert_eq!(a.constructed_joints(), b.constructed_joints());
    assert_eq!(a.vertices().len(), b.vertices().len());
    for (va, vb) in a.vertices().iter().zip(b.vertices()) {
        assert_eq!(va.x.to_bits(), vb.x.to_bits());
        assert_eq!(va.y.to_bits(), vb.y.to_bits());
    }
    for (sa, sb) in a.segments().iter().zip(b.segments()) {
        assert_eq!(segment_bits(&sa.segment()), segment_bits(&sb.segment()));
    }
}

/// The hairline-asymmetric lens (S8 review MINOR-1). The corner is
/// DERIVED here, so the ulp of asymmetry is authored where the algebra
/// admits one — on a carrier CENTRE, which moves the derived corner off
/// the vesica's mirror axis by the same order. What is pinned is each
/// lane's OWN determinism — bit-identical output across runs and a
/// definite pocket committed to — NOT cross-lane agreement: a setback
/// gap below the interval channel's enclosure width may legally resolve
/// to the other pocket at Interval, and per the ruling both candidates
/// are valid fillets of the authored carriers. THE INTERVAL TWIN IS
/// GONE and the claim now rests on this lane alone: the fused door
/// derives its corners, a lens' carriers cross at BOTH tips, so the
/// entry anchor is itself a candidate whose zero advance straddles the
/// `signed_swept` fold on an enclosure — the Interval lane escalates
/// before any pick exists to pin
/// (`interval_lane::vesica_near_pick_escalates_at_interval_on_the_coincident_candidate`
/// pins that escalation, by predicate).
#[test]
fn ulp_perturbed_lens_pick_is_deterministic_within_the_lane() {
    let build = || {
        vesica_lens(
            Point2::new(0.0, -s3()),
            Point2::new(-1.0 + f64::EPSILON, 0.0),
            ArcSweep::Ccw,
            0.5,
        )
    };
    let a = build();
    let b = build();
    assert_eq!(a.constructed_joints(), b.constructed_joints());
    assert_eq!(a.vertices().len(), b.vertices().len());
    for (va, vb) in a.vertices().iter().zip(b.vertices()) {
        assert_eq!(va.x.to_bits(), vb.x.to_bits());
        assert_eq!(va.y.to_bits(), vb.y.to_bits());
    }
    for (sa, sb) in a.segments().iter().zip(b.segments()) {
        assert_eq!(segment_bits(&sa.segment()), segment_bits(&sb.segment()));
    }
    // One pocket was definitely committed to (which one is the lane's
    // own business).
    assert!(a.vertices()[1].y.abs() > 0.5);
}

#[test]
fn an_already_tangent_corner_asks_for_the_tangent_construction_instead() {
    // The line y = 0 is tangent to the circle about (2,2) at (2,0):
    // the carriers touch, so there is no corner to cut. One refusal for
    // the whole tangent/anti-tangent class — a doubled-back contact is
    // the same "no corner exists" story, not a second arm.
    let err = Open
        .at(Point2::new(0.0, 0.0))
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(2.0, 2.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(4.0, 2.0),
            },
            Tol::witness(),
        )
        .expect_err("a tangent corner must refuse");
    match &err {
        PathError::NoCornerForFillet { reason, radius } => {
            assert!(
                matches!(reason, PathNoCornerReason::CarriersTangent),
                "{reason:?}"
            );
            assert_eq!(radius.as_given(), Some(0.5));
        }
        other => panic!("expected NoCornerForFillet, got {other:?}"),
    }
    // The recourse is the structural tangency, not a wider fillet, and it
    // draws the same arc from the point where the carriers touch.
    assert!(
        err.to_string()
            .contains("leave the fillet out and continue smoothly (`tangent`)"),
        "recourse: {err}"
    );
    Open.at(Point2::new(0.0, 0.0))
        .line_to(Point2::new(2.0, 0.0), Tol::witness())
        .unwrap()
        .tangent()
        .arc_to(
            Center {
                c: Point2::new(2.0, 2.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(4.0, 2.0),
            },
            Tol::witness(),
        )
        .expect("the smooth joint draws");
}

/// The same refusal of a seam's fillet, whose arc touches the first side
/// at the start: the arc closes there once it arrives tangent.
#[test]
fn a_seam_fillet_between_touching_carriers_arrives_tangent_instead() {
    let tip = || {
        Open.at(Point2::new(0.0, 0.0))
            .line_to(Point2::new(2.0, 0.0), Tol::witness())
            .and_then(|tip| tip.line_to(Point2::new(2.0, 3.0), Tol::witness()))
            .and_then(|tip| tip.line_to(Point2::new(0.0, 2.0), Tol::witness()))
            .expect("the legs before the arc")
    };
    let about = Point2::new(0.0, 1.0);
    let err = tip()
        .arc_fillet(
            Center {
                c: about,
                winding: ArcSweep::Ccw,
                p: Point2::new(-1.0, 1.0),
            },
            0.1,
            Tol::witness(),
        )
        .expect("the arc side")
        .to(Start, Tol::witness())
        .expect_err("the arc touches the first side");
    assert!(
        err.to_string()
            .contains("at the seam end at Start, arriving tangent (`arrives_tangent`)"),
        "{err}"
    );
    tip()
        .arc_to(
            Center {
                c: about,
                winding: ArcSweep::Ccw,
                p: Start.arrives_tangent(),
            },
            Tol::witness(),
        )
        .expect("the smooth seam closes");
}

#[test]
fn a_side_with_no_extent_is_refused_before_any_angle_is_classified() {
    // The incoming ray STARTS at the derived corner, so the corner is
    // not ahead of the side being authored and there is no lever arm to
    // meter the turn at (D4 ¶1).
    let err = Open
        .at(Point2::new(2.0, 0.0))
        .toward(1.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(0.0, 2.0),
            },
            Tol::witness(),
        )
        .expect_err("a zero-extent side must refuse");
    let PathError::NoCornerOfPair { radius, .. } = &err else {
        panic!("expected a NoCornerOfPair envelope, got {err:?}")
    };
    assert_eq!(radius.as_given(), Some(0.5));
    // WHICH corners: the ray starts ON the R = 2 carrier at (2, 0) and
    // heads out of it, so BOTH crossings are behind its origin and both
    // are listed — the window channel answers, and it answers in full.
    crate::common::assert_corners(
        &err,
        &[(2.0, 0.0), (-2.0, 0.0)],
        "both crossings, behind the ray's own start",
    );
    for c in crate::common::corners(&err) {
        assert!(
            matches!(
                c.reason,
                CornerReason::OutsideAnchors(CornerWindow::BehindIncomingRay)
            ),
            "each entry sits behind the incoming ray's start, got {err:?}"
        );
    }
}

#[test]
fn an_arc_side_with_no_extent_is_refused_the_same_way() {
    // The straight row above collapses the incoming ray onto the
    // corner; these two collapse an ARC side the two ways the algebra
    // can see — an incoming ray that leaves the arrival carrier no
    // reachable corner, and an arrival anchored at its own carrier's
    // CENTRE (a carrier with no radius, whose tangent direction is
    // poison). Both must come out as typed refusals, never a panic and
    // never a classification taken on a collapsed lever arm.
    let empty_sweep = Open
        .at(Point2::new(0.0, 0.0))
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                // The ray STARTS at the arrival carrier's centre, so
                // neither crossing is admitted: the far one is not
                // behind the arrival anchor and the near one is behind
                // the ray's own origin (the row reads both windows).
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(2.0, 0.0),
            },
            Tol::witness(),
        )
        .expect_err("an empty arrival extent must refuse");
    let PathError::NoCornerOfPair { radius, .. } = &empty_sweep else {
        panic!("expected a NoCornerOfPair envelope, got {empty_sweep:?}")
    };
    assert_eq!(radius.as_given(), Some(0.5));
    // WHICH corners: the ray leaves the arrival carrier's own centre,
    // so the crossings are (±2, 0) and the windows discard both.
    crate::common::assert_corners(
        &empty_sweep,
        &[(2.0, 0.0), (-2.0, 0.0)],
        "both crossings of the ray with its own centre's carrier",
    );
    // And each entry names its OWN window, which is not the same window
    // on the two crossings: the far one is not behind the arrival
    // anchor, the near one is behind the ray's start.
    let windows: Vec<CornerWindow> = crate::common::corners(&empty_sweep)
        .iter()
        .map(|c| match c.reason {
            CornerReason::OutsideAnchors(w) => w,
            _ => panic!("every entry is a window refusal here, got {empty_sweep:?}"),
        })
        .collect();
    assert_eq!(
        windows,
        [
            CornerWindow::BehindArrivalAnchor,
            CornerWindow::BehindIncomingRay
        ],
        "got {empty_sweep:?}"
    );
    // The two corners name different levers, so the pair names each
    // beside its ordinal: the author's corner is theirs to say.
    let said = empty_sweep.to_string();
    assert!(
        said.ends_with(
            "Recourse: at the first corner, anchor the arrival side beyond it, within half a \
             turn on an arc; at the second, start the incoming side short of it"
        ),
        "the arc door names each window corner's lever: {said}"
    );
    // Following the first corner's lever: the arrival anchored an eighth
    // of a turn past (2, 0) rounds it. Three quarters of a turn past
    // reads as a quarter turn behind, which the qualifier says.
    let arrival_at = |p: Point2<f64>| {
        Open.at(Point2::new(0.0, 0.0))
            .toward(2.0, 0.0, Tol::witness())
            .unwrap()
            .fillet_arc(
                0.5,
                Center {
                    c: Point2::new(0.0, 0.0),
                    winding: ArcSweep::Ccw,
                    p,
                },
                Tol::witness(),
            )
    };
    let root_two = core::f64::consts::SQRT_2;
    assert!(
        arrival_at(Point2::new(root_two, root_two)).is_ok(),
        "an arrival anchored beyond (2, 0) within half a turn rounds it"
    );
    let three_quarters = arrival_at(Point2::new(0.0, -2.0))
        .expect_err("an arrival three quarters of a turn past (2, 0) is behind it");
    assert!(
        crate::common::corners(&three_quarters).iter().any(|c| {
            (c.at.x - 2.0).abs() < 1e-9
                && c.at.y.abs() < 1e-9
                && matches!(
                    c.reason,
                    CornerReason::OutsideAnchors(CornerWindow::BehindArrivalAnchor)
                )
        }),
        "got {three_quarters:?}"
    );
    let zero_radius = Open
        .at(Point2::new(0.0, 0.0))
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                // The carrier's centre IS its anchor: R = 0, so the
                // winding selects no tangent.
                c: Point2::new(2.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(2.0, 0.0),
            },
            Tol::witness(),
        )
        .expect_err("a zero-radius arrival carrier must refuse");
    match zero_radius {
        PathError::DegenerateArcCenter { radius } => assert_eq!(told(&radius), 0.0),
        other => panic!("expected DegenerateArcCenter, got {other:?}"),
    }
}

/// **An arrival carrier whose radius underflowed out of the format.**
/// The anchor sits `1e-200` from its centre: the displacement is a
/// perfectly good `(0, 1e-200)` naming a perfectly good tangent, but its
/// components square below `f64`'s subnormal floor, so `norm_squared`
/// flushes and the radius is EXACTLY zero.
///
/// Measured at the merge base, this refused
/// `PathError::DegenerateArcCenter { radius: 0.0 }`, with the sentence
/// "the authored centre is within tolerance of an endpoint (radius 0
/// m)" — **bit-identical, payload and prose, to the row above**, which
/// authors the centre AS the anchor. Two different facts about the
/// input and one indistinguishable refusal, whose recourse (move the
/// anchor off the centre, or lower the tolerance) cannot work: the
/// squared norm is zero at every ε.
///
/// It now refuses [`PathError::UnderflowedDirection`], which carries the
/// displacement's components rather than the zero they measured to, and
/// offers the only recourse that reaches it.
#[test]
fn an_underflowed_arrival_carrier_is_refused_by_its_own_name() {
    let underflowed = Open
        .at(Point2::new(0.0, 0.0))
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(2.0, 0.0),
                winding: ArcSweep::Ccw,
                // Exact in binary: 2.0 - 2.0 = 0 and 1e-200 - 0 = 1e-200,
                // so the displacement really is (0, 1e-200).
                p: Point2::new(2.0, 1e-200),
            },
            Tol::witness(),
        )
        .expect_err("an underflowed arrival carrier refuses");
    match &underflowed {
        // The payload is the direction the format lost, not the zero it
        // measured to: that is what makes the two rows distinguishable.
        PathError::UnderflowedDirection { dx, dy } => {
            assert_eq!((told(dx), told(dy)), (0.0, 1e-200));
        }
        other => panic!("expected UnderflowedDirection, got {other:?}"),
    }
    let msg = underflowed.to_string();
    assert!(msg.contains("underflowed out of the format"), "{msg}");
    assert!(msg.contains(geom_core::RANGE_RECOURSE), "{msg}");
    // Neither the wrong cause nor the recourse that cannot work.
    assert!(
        !msg.contains("the authored centre is within tolerance of an endpoint"),
        "{msg}"
    );
    assert!(!msg.contains("within tolerance of zero"), "{msg}");
    // And the components survive the shortening: a rendering that
    // printed `(0, 0)` here would report the very collapse the arm
    // exists to deny.
    assert!(msg.contains("1e-200"), "{msg}");

    // The row above still refuses the other way: a carrier whose centre
    // IS its anchor really has no radius, and it keeps its own arm.
    let zero = Open
        .at(Point2::new(0.0, 0.0))
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(2.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(2.0, 0.0),
            },
            Tol::witness(),
        )
        .expect_err("a zero-radius arrival carrier refuses");
    assert!(
        matches!(zero, PathError::DegenerateArcCenter { .. }),
        "{zero:?}"
    );
}

// ------------------------ the definitely / exactly / in-band predicate trios
//
// The exact-order predicate `profile::Gate::FilletLegReach` has no in-band row at
// `f64` by construction — no representable `f64` lies strictly inside
// the hairline band. `profile::Gate::FilletLegFit` reads the run on the linear band;
// its in-band rows are `fillet_run_fit.rs`'s. Everything else has all
// three rows here.
//
// The algebra gates the DERIVED corner before it reaches the shared
// construction, so two of the constructor door's gates are shadowed by
// an earlier one that meters the same quantity: an in-band incoming
// extent escalates at `profile::Gate::PathCornerAdvance` (never at
// `profile::Gate::FilletCornerArm`), and an in-band near-tangency escalates at
// `profile::Gate::PathCarrierMeet` (never at `profile::Gate::FilletCornerTurn`) — the carriers
// have to MEET before there is a corner whose turn could be metered.

/// ε-relative offsets: `5·ε` sits strictly inside the run's ambiguity
/// band (ε, K·ε) at the default K = 10.
fn in_band() -> f64 {
    5.0 * tol().eps()
}

#[test]
fn corner_advance_trio() {
    // definitely: every fixture above classifies the advance positive.
    assert!(line_arc_internal(0.5).is_ok());
    // exactly zero: the zero-extent row above (`BehindIncomingRay`).
    // in-band: a ray origin 5ε short of the derived corner.
    let tiny = in_band();
    let err = Open
        .at(Point2::new(2.0 - tiny, 0.0))
        .toward(1.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(0.0, 2.0),
            },
            Tol::witness(),
        )
        .expect_err("an in-band advance must escalate");
    assert_eq!(
        escalated_predicate(&err),
        profile::Gate::PathCornerAdvance.erased()
    );
    // The two-tolerance discipline: the escalation renders the shared
    // sub-ε_input recourse, one situation, one sentence. Named, not
    // restated: a copied sentence agrees with itself.
    assert!(
        err.to_string().contains(geom_core::COINCIDENCE_RECOURSE),
        "recourse: {err}"
    );
}

#[test]
fn carrier_meet_trio() {
    // definitely: the fixtures — ray and circle cross transversally.
    // exactly zero: the tangent-carrier row (`CarriersTangent`).
    // in-band: push the circle δ toward the ray so the two meet by a
    // margin R − |offset| = δ inside (ε, K·ε).
    let delta = in_band();
    let err = Open
        .at(Point2::new(0.0, 0.0))
        .toward(2.0, 0.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.5,
            Center {
                c: Point2::new(2.0, 2.0 - delta),
                winding: ArcSweep::Ccw,
                p: Point2::new(4.0, 2.0 - delta),
            },
            Tol::witness(),
        )
        .expect_err("a hairline-crossing carrier pair must escalate");
    assert_eq!(
        escalated_predicate(&err),
        profile::Gate::PathCarrierMeet.erased()
    );
    assert!(
        err.to_string().contains(geom_core::COINCIDENCE_RECOURSE),
        "recourse: {err}"
    );
}

#[test]
fn fillet_offset_line_circle_trio() {
    // definitely: r = 1/2 leaves margin (2 − r) − r = 1.
    assert!(line_arc_internal(0.5).is_ok());
    // exactly zero: r = 1 makes the offset carriers tangent — ONE
    // candidate, and it is an exact fit on both sides, so the chain is
    // the entry, the authored ray origin, and the fillet arc closing
    // over both (a half disc).
    let lp = exact_fit_line_arc();
    assert_eq!(lp.vertices().len(), 2, "no lead-in, no lead-out: {lp:?}");
    profile(vec![lp.into_loop()])
        .validate(tol())
        .expect("the exact-offset fillet validates");
    // in-band: (2 − r) − r = 5ε.
    let err = line_arc_internal(0.5f64.mul_add(-in_band(), 1.0))
        .expect_err("an in-band offset clearance must escalate");
    assert_eq!(
        escalated_predicate(&err),
        profile::Gate::FilletOffsetLineCircle.erased()
    );
    // A fillet gate's in-band verdict renders the corner-existence
    // recourse, not the shared coincidence one: the caller asked for a
    // fillet and authored no joint, so the lever is the radius.
    assert!(
        err.to_string().contains(FILLET_NO_CORNER_RECOURSE),
        "recourse: {err}"
    );
}

#[test]
fn fillet_offset_circles_external_trio() {
    // definitely: r = 1/2 on the both-internal vesica corner leaves
    // (2 − r) + (2 − r) − 2 = 1.
    assert!(arc_arc_internal(0.5).is_ok());
    // exactly zero: r = 1 makes the two offset circles externally
    // tangent — one candidate, exact fit on both legs.
    let lp = arc_arc_internal(1.0).expect("the tangent-offset case constructs");
    assert_eq!(lp.vertices().len(), 2, "no lead-in, no lead-out: {lp:?}");
    profile(vec![lp.into_loop()])
        .validate(tol())
        .expect("the exact-offset arc×arc fillet validates");
    // in-band.
    let err = arc_arc_internal(0.5f64.mul_add(-in_band(), 1.0))
        .expect_err("an in-band external clearance must escalate");
    assert_eq!(
        escalated_predicate(&err),
        profile::Gate::FilletOffsetCirclesExternal.erased()
    );
}

#[test]
fn fillet_offset_circles_internal_trio() {
    // The mixed corner offsets to R + r and R − r, so the INTERNAL
    // clearance d − |ρ₁ − ρ₂| = 2 − 2r is the one that closes.
    assert!(arc_arc_mixed(0.5).is_ok());
    let lp = arc_arc_mixed(1.0).expect("the tangent-offset case constructs");
    assert_eq!(lp.vertices().len(), 2, "no lead-in, no lead-out: {lp:?}");
    profile(vec![lp.into_loop()])
        .validate(tol())
        .expect("the internally-tangent-offset fillet validates");
    let err = arc_arc_mixed(0.5f64.mul_add(-in_band(), 1.0))
        .expect_err("an in-band internal clearance must escalate");
    assert_eq!(
        escalated_predicate(&err),
        profile::Gate::FilletOffsetCirclesInternal.erased()
    );
}

#[test]
fn fillet_leg_fit_trio_definite_and_exact() {
    // definitely negative: the oversized-radius rows above.
    // definitely positive: every validating fixture.
    // exactly zero: r = 1 on the line×arc corner consumes the straight
    // side and the arc side EXACTLY — neither trimmed piece is emitted
    // and neither tangent point is declared (the same three-way rule the
    // straight-side resolution documents).
    let lp = exact_fit_line_arc();
    assert_eq!(lp.vertices().len(), 2);
    assert!(
        lp.constructed_joints().is_empty(),
        "{:?}",
        lp.constructed_joints()
    );
    // The entry anchor and the ray's origin survive verbatim; the fillet
    // arc springs off the origin and closes on the entry.
    assert!((lp.vertices()[0].y - 2.0).abs() < 1e-15);
    assert_eq!(lp.vertices()[0].x, 0.0);
    assert_eq!(lp.vertices()[1].x, 0.0);
    assert_eq!(lp.vertices()[1].y, 0.0);
}

#[test]
fn a_zero_radius_fillet_is_refused_at_the_verb() {
    // `profile::Gate::FilletLegReach`'s definite rows are the negative-radius row and
    // the arc×arc no-corner-side row. Its exactly-zero row — both
    // tangent points ON the corner — is no longer reachable from the
    // surface: r = 0 names no fillet arc, and the funnel gate
    // (`profile::Gate::PathFilletRadius`) classifies it at the verb, before a corner
    // is ever derived. A degenerate arc is refused where it is
    // authored, not downstream at validation.
    match line_arc_internal(0.0).expect_err("r = 0 must refuse at the verb") {
        PathError::NonpositiveFilletRadius { radius } => {
            assert_eq!(radius.as_given(), Some(0.0));
        }
        other => panic!("expected NonpositiveFilletRadius, got {other:?}"),
    }
}

/// **The extraction's bit-identity pin** (LIB-G2 §2). The candidate loop
/// and selection live in the shared, `Bounds`-free `arc_fillet_trims`
/// seam, with the S8 pick applied at the algebra's door — the
/// `line_line_fillet_trims` pattern one level up. The extraction is
/// behavior-preserving, and "preserving" here means BITWISE: the
/// literals below were captured from the pre-extraction build and must
/// keep reproducing exactly, for every corner class the seam carries.
///
/// A failure here is not a tolerance question. It means the shared seam
/// re-derived a quantity the shipped construction derived differently,
/// and every downstream differential fixture (the algebra's included)
/// rests on these bits.
///
/// The fused verbs emit the same vertices in a ROTATED order wherever
/// the arrival is an arc (the arrival run is the closing segment), so
/// the pinned rows below are the captured tuples rotated onto each
/// fixture's authoring origin — the same (x, y, bulge) triples, in the
/// order the chain now emits them.
///
/// The literals are the bits the chain emits; a change that moves them
/// says in its PR which moved and why.
///
/// A vertex's `(x, y, sweep)` raw f64 bits, the sweep its leaving
/// segment stores (`0` for a line, which stores none) — the channel the
/// pin below compares on, because "bit-identical" is the actual claim.
type VertexBits = (u64, u64, u64);

/// One pinned corner class: its name, the loop it builds, and the bits
/// the pre-extraction build produced.
type PinnedCase<'a> = (&'a str, ConstructedLoop<f64>, &'a [VertexBits]);

#[test]
fn the_extracted_seam_reproduces_every_corner_class_bitwise() {
    let dump = |lp: &ConstructedLoop<f64>| -> Vec<VertexBits> {
        lp.vertices()
            .iter()
            .zip(lp.segments())
            .map(|(v, s)| {
                let sweep = match s.segment() {
                    profile::Segment::Line => 0,
                    profile::Segment::Arc(arc) => arc.sweep.to_bits(),
                    profile::Segment::Ellipse(_) => profile::test_support::no_ellipse_arc(),
                };
                (v.x.to_bits(), v.y.to_bits(), sweep)
            })
            .collect()
    };
    let cases: [PinnedCase; 5] = [
        (
            "line_arc_internal",
            line_arc_internal(0.5).expect("fits"),
            &[
                (0, 4611686018427387904, 0),
                (0, 0, 0),
                (4609047870845172685, 0, 4611283546303459675),
                (
                    4611170888069347941,
                    4604180019048437076,
                    4608222567545891028,
                ),
            ],
        ),
        (
            "line_arc_external",
            line_arc_external(0.5).expect("fits"),
            &[
                (4613937818241073152, 13830554455654793216, 0),
                (4613937818241073152, 13835058055282163712, 0),
                (0, 13835058055282163712, 0),
                (0, 0, 0),
                (4609820566382232627, 0, 13831594604400666837),
                (
                    4611814801016897895,
                    13823048456275842388,
                    4608222567545891028,
                ),
            ],
        ),
        (
            "arc_line",
            arc_line(0.5).expect("fits"),
            &[
                (0, 4611686018427387904, 13832218258322411728),
                (
                    4611504036046923850,
                    4600877379321698714,
                    4608846221467635921,
                ),
                (4612698179346440494, 0, 0),
                (4616189618054758400, 0, 0),
                (4616189618054758400, 4613937818241073152, 0),
                (13830554455654793216, 4613937818241073152, 0),
            ],
        ),
        (
            "arc_arc_internal",
            arc_arc_internal(0.25).expect("fits"),
            &[
                (4607182418800017408, 0, 4606845105924273753),
                (
                    4594314991293244560,
                    4610070593513891235,
                    4608157408297706455,
                ),
                (
                    13817687028148020368,
                    4610070593513891235,
                    4606845105924273753,
                ),
                (13830554455654793216, 0, 0),
            ],
        ),
        (
            "arc_arc_mixed",
            arc_arc_mixed(0.25).expect("fits"),
            &[
                (4607182418800017408, 0, 4605750892648001874),
                (
                    4599676419421066580,
                    4609392389112809012,
                    13835333029979180124,
                ),
                (
                    4601392076421969628,
                    4611310551952855326,
                    13834430019434068510,
                ),
                (4613937818241073152, 0, 0),
            ],
        ),
    ];

    for (name, lp, want) in &cases {
        assert_eq!(
            &dump(lp)[..],
            *want,
            "{name}: the extracted seam moved a bit"
        );
    }
}

/// **A fused incoming's start tangent is the arc's, derived another
/// way.** The leg arrives at the arc's start along a tangent computed
/// independently of the door — for `Bulge`, the angle `atan2(chord) −
/// θ/2` with `θ = 4·atan(b)`; for `Center`, the radius at the start
/// turned a quarter in the winding's sense — so the junction is
/// tangent, and the door must refuse it as one. A start tangent turned
/// the wrong way, or by the wrong fraction of the sweep, reads a
/// definite turn there instead.
#[test]
fn a_fused_incomings_start_tangent_is_the_arcs() {
    let t = Tol::witness();
    let at = Point2::new(1.0, 2.0);
    let arriving = |dir: (f64, f64)| {
        Open.at(Point2::new(at.x - 3.0 * dir.0, at.y - 3.0 * dir.1))
            .toward(dir.0, dir.1, t)
            .expect("the arriving director")
            .line(3.0, t)
            .expect("the leg into the arc's start")
    };
    let mut wrong = Vec::new();
    for (p, b) in [(Point2::new(4.0, 3.0), 0.5), (Point2::new(-1.0, 4.0), -0.3)] {
        let d = p - at;
        let start = d.y.atan2(d.x) - 2.0 * f64::atan(b);
        let got = arriving((start.cos(), start.sin()))
            .arc_fillet(profile::Bulge { p, b }, 0.25, t)
            .map(|_| ());
        if !matches!(got, Err(PathError::JunctionTurnWithinTolerance { .. })) {
            wrong.push(format!("Bulge to {p:?}, b = {b}: {got:?}"));
        }
    }
    for (c, winding, p) in [
        (Point2::new(1.0, 0.0), ArcSweep::Ccw, Point2::new(3.0, 0.0)),
        (Point2::new(2.0, 2.0), ArcSweep::Cw, Point2::new(2.0, 1.0)),
    ] {
        let v = at - c;
        let r = (v.x * v.x + v.y * v.y).sqrt();
        let s = if matches!(winding, ArcSweep::Ccw) {
            1.0
        } else {
            -1.0
        };
        let got = arriving((-s * v.y / r, s * v.x / r))
            .arc_fillet(profile::Center { c, winding, p }, 0.25, t)
            .map(|_| ());
        if !matches!(got, Err(PathError::JunctionTurnWithinTolerance { .. })) {
            wrong.push(format!("Center {c:?} {winding:?} to {p:?}: {got:?}"));
        }
    }
    assert!(
        wrong.is_empty(),
        "each start tangent is the arc's: {wrong:#?}"
    );
}
