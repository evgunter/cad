//! **Each blend decision renders its own lever, and offers a tolerance
//! only where one decides its margin passing.**
//!
//! `BlendError::Escalated` carries the closed `BlendDecision` it could
//! not take, and its subject and ending are exhaustive matches over
//! that type (D4 ¶1 (i)), so a blend gate cannot escalate without naming
//! the decision whose levers its reader is handed.
//!
//! Which lever a decision renders is MEASURED: each decision is put
//! through the door's own error value and the rendered text read, never
//! inferred from the match in the source.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Indeterminate, MarginDiag, MissingRecourse, Tol};
use sweep::blend::{BlendDecision, BlendError, BlendSite};

/// Each decision with the lever its refusals lead with.
///
/// Held here as an independent statement of what the door SHOULD say,
/// so a decision rewired to another lever reds
/// [`every_decision_renders_its_own_lever_and_no_other`]. Its
/// completeness is checked against `BlendDecision::ALL`.
const PAIRING: &[(BlendDecision, &str)] = &[
    (BlendDecision::Size, sweep::blend::FILLET3_SIZE_RECOURSE),
    (
        BlendDecision::RadiusHeadroom,
        sweep::blend::FILLET3_RADIUS_RECOURSE,
    ),
    (
        BlendDecision::FaceClearance,
        sweep::blend::FILLET3_CLEARANCE_RECOURSE,
    ),
    (
        BlendDecision::SpineRegularity,
        sweep::blend::FILLET3_SPINE_RECOURSE,
    ),
    (BlendDecision::ChainG1, sweep::blend::FILLET3_CHAIN_RECOURSE),
    (
        BlendDecision::ChainArm,
        sweep::blend::FILLET3_CHAIN_RECOURSE,
    ),
    (
        BlendDecision::ConvexitySign,
        sweep::blend::FILLET3_WEDGE_RECOURSE,
    ),
    (
        BlendDecision::MaterialSide,
        sweep::blend::FILLET3_CHAIN_RECOURSE,
    ),
    (
        BlendDecision::LinkBend,
        sweep::blend::FILLET3_LINK_BEND_RECOURSE,
    ),
    (
        BlendDecision::KnifeEnd,
        sweep::blend::FILLET3_KNIFE_END_RECOURSE,
    ),
    (
        BlendDecision::KnifeRoom,
        sweep::blend::FILLET3_KNIFE_RECOURSE,
    ),
    (
        BlendDecision::BallRoom,
        sweep::blend::FILLET3_BALL_ROOM_RECOURSE,
    ),
    (
        BlendDecision::ChamferRoom,
        sweep::blend::CHAMFER_ROOM_RECOURSE,
    ),
    (
        BlendDecision::ChamferForm,
        sweep::blend::CHAMFER_FORM_RECOURSE,
    ),
    (
        BlendDecision::ContactsApart,
        sweep::blend::GROWTH_CONTACTS_RECOURSE,
    ),
    (
        BlendDecision::SetbackRoom,
        sweep::blend::GROWTH_SETBACK_RECOURSE,
    ),
    (
        BlendDecision::SetbackFold,
        sweep::blend::GROWTH_FOLD_RECOURSE,
    ),
    (
        BlendDecision::RingClearance,
        sweep::blend::FILLET3_RING_RECOURSE,
    ),
    (
        BlendDecision::ContactCapsOnePlane,
        sweep::blend::CONTACT_CAPS_ONE_PLANE_RECOURSE,
    ),
    (
        BlendDecision::SupportCoaxiality,
        sweep::blend::FILLET3_SPINE_KIND_RECOURSE,
    ),
    (
        BlendDecision::ContactArm,
        sweep::blend::FILLET3_CONTACT_ARM_RECOURSE,
    ),
    (
        BlendDecision::ContactWedge,
        sweep::blend::FILLET3_CONTACT_WEDGE_RECOURSE,
    ),
    (BlendDecision::ContactSpan, geom_core::NOT_YET_ENDING),
    (
        BlendDecision::ContactSecondOrder,
        sweep::blend::FILLET3_CONTACT_RECOURSE,
    ),
    (
        BlendDecision::CornerIndependence,
        sweep::blend::FILLET3_CORNER_INDEPENDENCE_RECOURSE,
    ),
    (
        BlendDecision::CapTransverse,
        sweep::blend::FILLET3_CAP_TILT_RECOURSE,
    ),
    (
        BlendDecision::CutOffFeet,
        sweep::blend::FILLET3_CORNER_RECOURSE,
    ),
    (
        BlendDecision::TurnFeetGap,
        sweep::blend::FILLET3_TURN_RECOURSE,
    ),
    (
        BlendDecision::TurnOverrunChord,
        sweep::blend::FILLET3_TURN_RECOURSE,
    ),
    (BlendDecision::TurnFeet, sweep::blend::FILLET3_TURN_RECOURSE),
    (BlendDecision::TurnTrims, sweep::blend::BANDS_APART_RECOURSE),
    (
        BlendDecision::TurnWallsLean,
        sweep::blend::WALLS_LEAN_APART_RECOURSE,
    ),
    (BlendDecision::FaceTrims, sweep::blend::FACE_CLOSES_RECOURSE),
    (
        BlendDecision::MitreSection,
        sweep::blend::FILLET3_TURN_RECOURSE,
    ),
    (
        BlendDecision::CarrierFrame,
        sweep::blend::FILLET3_CARRIER_FRAME_RECOURSE,
    ),
    (
        BlendDecision::EdgeRun,
        sweep::blend::FILLET3_EDGE_RUN_RECOURSE,
    ),
];

/// Whether `text` ends by offering to tighten below `exact`, the
/// deciding tolerance `|m|/K`, told as a bound.
fn offers(text: &str, exact: f64) -> bool {
    geom_core::test_support::offered_tolerance(text)
        .is_some_and(|offered| geom_core::test_support::is_told_offer_of(offered, exact))
}

/// An escalation carrying `name`, its margin inside the run's band.
fn escalation(name: geom_core::Predicate) -> Indeterminate {
    let band = Band::linear(Tol::witness()).expect("the run's band forms");
    Indeterminate {
        margin: MarginDiag::value((band.zero() + band.escalate()) / 2.0),
        band,
        predicate: name,
        terminal_sliver: false,
    }
}

/// Renders the blend door's refusal for `decision` escalating with a
/// payload that names `name`.
fn rendered(decision: BlendDecision, name: geom_core::Predicate) -> String {
    BlendError::Escalated {
        site: BlendSite::Chain,
        decision,
        source: escalation(name),
    }
    .render(geom_brep::recourse::Reading::Build)
}

/// **Each decision renders the lever its own refusals lead with, and no
/// other decision's.**
///
/// Pinned against a table written independently of the match, and held
/// complete against `BlendDecision::ALL`.
#[test]
fn every_decision_renders_its_own_lever_and_no_other() {
    let paired: Vec<BlendDecision> = PAIRING.iter().map(|(d, _)| *d).collect();
    assert_eq!(
        paired,
        BlendDecision::ALL,
        "the pairing table and the closed set disagree"
    );
    for (decision, lever) in PAIRING {
        let text = rendered(*decision, decision.predicate());
        assert!(
            text.contains(lever),
            "{decision:?} should carry its own lever; it renders: {text}"
        );
        for (other_decision, other) in PAIRING {
            assert!(
                other == lever || !text.contains(other),
                "{decision:?} renders the lever {other_decision:?} owns: {text}"
            );
        }
    }
}

/// **The payload's name is data, never routing.**
///
/// An escalation reads by the decision it carries whatever name its
/// payload holds — another decision's, or one the crate never decides —
/// and never renders the gap sentence, which no blend refusal
/// can reach.
#[test]
fn the_payloads_name_does_not_route_the_refusal() {
    let decision = BlendDecision::RadiusHeadroom;
    let own = rendered(decision, decision.predicate());
    for name in [
        BlendDecision::ChainG1.predicate(),
        geom_core::test_support::StandIn::Reading.erased(),
    ] {
        let text = rendered(decision, name);
        assert_eq!(text, own, "the payload's name {name:?} changed the refusal");
        assert!(!text.contains(&MissingRecourse.to_string()), "{text}");
    }
}

/// Every in-band reading either lane reports, on both sides of zero,
/// with whether it is negative.
fn in_band_readings() -> Vec<(MarginDiag, bool)> {
    let b = Band::linear(Tol::witness()).expect("the run's band forms");
    let mid = (b.zero() + b.escalate()) / 2.0;
    vec![
        (MarginDiag::value(mid), false),
        (MarginDiag::value(-mid), true),
        (MarginDiag::enclosure(mid * 0.9, mid), false),
        (MarginDiag::enclosure(-mid, -mid * 0.9), true),
    ]
}

/// The decisions no smaller tolerance can truthfully be offered for:
/// those that pass only at zero (a refused margin is a miss, D4 ¶1
/// (i)), the contact edge's first-order wedge among them; the contact
/// edge's arm, whose deciding tolerance decides the wedge it meters
/// transverse unless that wedge reads zero; the contact edge's span, a
/// limit of the kernel no tolerance moves; the mitre's section, which
/// relays three readings, two passing only at zero; and a new edge's run,
/// which a box holds both ways round at any tolerance.
const NO_TOLERANCE: &[BlendDecision] = &[
    BlendDecision::ChainG1,
    BlendDecision::SupportCoaxiality,
    BlendDecision::ContactArm,
    BlendDecision::ContactWedge,
    BlendDecision::ContactSpan,
    BlendDecision::CapTransverse,
    BlendDecision::ContactCapsOnePlane,
    BlendDecision::TurnFeetGap,
    BlendDecision::TurnOverrunChord,
    BlendDecision::TurnFeet,
    BlendDecision::TurnWallsLean,
    BlendDecision::MitreSection,
    BlendDecision::EdgeRun,
];

/// The decisions that pass on a negative sign as well as a positive one:
/// the convexity sign on either side, the material side either way, a
/// knife's end either way (a cusp or a slit), the way a chamfer round an
/// axis leans, and the second-order separation of a contact edge or a link
/// on any definite sign.
const TWO_SIDED: &[BlendDecision] = &[
    BlendDecision::ConvexitySign,
    BlendDecision::MaterialSide,
    BlendDecision::KnifeEnd,
    BlendDecision::ChamferForm,
    BlendDecision::ContactSecondOrder,
    BlendDecision::LinkBend,
];

/// **No tolerance is offered where none decides the margin passing**,
/// on any in-band reading, whatever name its payload carries.
#[test]
fn a_decision_no_tolerance_decides_passing_is_offered_none() {
    for decision in NO_TOLERANCE {
        for (m, _) in in_band_readings() {
            for name in [decision.predicate(), geom_brep::WedgeRead::Wedge.erased()] {
                let text = BlendError::Escalated {
                    site: BlendSite::Chain,
                    decision: *decision,
                    source: Indeterminate {
                        margin: m,
                        ..escalation(name)
                    },
                }
                .render(geom_brep::recourse::Reading::Build);
                assert!(!text.contains("tighten"), "{decision:?} {m}: {text}");
                assert!(text.contains(decision.lever()), "{decision:?} {m}: {text}");
            }
        }
    }
}

/// **Each sized decision's pass set, read on both sides of zero**: an
/// in-band reading is offered the tolerance exactly where the decision
/// passes on that reading's sign, and never where it passes only at
/// zero.
#[test]
fn an_in_band_reading_is_offered_the_tolerance_exactly_where_its_sign_passes() {
    for &decision in BlendDecision::ALL {
        for (m, negative) in in_band_readings() {
            let text = BlendError::Escalated {
                site: BlendSite::Chain,
                decision,
                source: Indeterminate {
                    margin: m,
                    ..escalation(decision.predicate())
                },
            }
            .render(geom_brep::recourse::Reading::Build);
            // At the least ε an in-band margin's offer, below ε itself, is
            // under ε_min and withheld (D4 ¶4).
            let want = !NO_TOLERANCE.contains(&decision)
                && (!negative || TWO_SIDED.contains(&decision))
                && Tol::witness().eps() > test_utils::least_eps();
            assert_eq!(
                text.contains("tighten the tolerance below "),
                want,
                "{decision:?} {m}: {text}"
            );
        }
    }
}

/// **`BlendDecision::ChainArm` tells one story on its band-decided arms**
/// (D4 ¶1 (iv)): a junction arm decided zero ends as an in-band one
/// does — the chain lever and the tolerance its own reading gives — and
/// neither reads as an unreadable margin. The ending is pinned whole,
/// and its offer followed: below the offered tolerance the same
/// tangent junction passes. An offer at or below `EPS_MIN` is withheld
/// (D4 ¶4), as the decided zero's is at CI's 1e-12 row, and the floor's
/// sentence ends the refusal there.
#[test]
fn a_decided_zero_chain_arm_ends_as_its_in_band_sibling_does() {
    use sweep::blend::chain_g1;
    let b = Band::linear(Tol::witness()).expect("the run's band forms");
    let k = b.k();
    let v = topo::VertexKey::default();
    let x = geom_core::Vec3::new(1.0, 0.0, 0.0);
    let mid = (b.zero() + b.escalate()) / 2.0;
    let short = b.zero() / 2.0;
    for (arm, what) in [(mid, "in band"), (short, "decided zero")] {
        let lever = || geom_core::test_support::fixture_lever(arm);
        let err = chain_g1(x, x, lever(), v, b).unwrap_err();
        assert!(
            matches!(
                err,
                BlendError::Escalated {
                    decision: BlendDecision::ChainArm,
                    ..
                }
            ),
            "{what}: {err:?}"
        );
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert!(
            !text.contains(geom_core::UNREADABLE_MARGIN_NOTE),
            "{what}: a short link is the caller's geometry: {text}"
        );
        let ending = geom_core::MarginDiag::value(arm).sized_recourse(
            b,
            geom_core::SizedWords {
                lever: sweep::blend::FILLET3_CHAIN_RECOURSE,
                size: "link length",
                passes: geom_core::SizedPass::Positive,
                no_size: None,
                unreadable: geom_core::UNREADABLE_MARGIN_NOTE,
                refused: geom_core::RefusedReading::AsShown,
            },
        );
        assert!(text.ends_with(&ending), "{what}: {text}");
        // Follow the offer, where there is one: below it the junction
        // passes.
        let Some(offered) = b.offer_deciding(arm) else {
            continue;
        };
        let tighter = Band::new(offered / 2.0, offered / 2.0 * k).expect("a tighter band");
        chain_g1(x, x, lever(), v, tighter).unwrap_or_else(|e| {
            panic!(
                "{what}: below the offer the junction passes: {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
    }
}

/// **The convexity sign's tolerance offer names its margin as a length**:
/// the dihedral's sine levered by the arm, "wedge opening", in metres.
#[test]
fn the_convexity_sign_offer_names_the_wedge_opening() {
    // At the least ε the offer (its words and value) stands down; the lever runs.
    let tightens = !test_utils::the_offer_stands_down(
        geom_core::Tol::witness().eps(),
        "the_convexity_sign_offer_names_the_wedge_opening",
    );
    let b = Band::linear(Tol::witness()).expect("the run's band forms");
    let mid = (b.zero() + b.escalate()) / 2.0;
    let text = BlendError::Escalated {
        site: BlendSite::Chain,
        decision: BlendDecision::ConvexitySign,
        source: escalation(BlendDecision::ConvexitySign.predicate()),
    }
    .render(geom_brep::recourse::Reading::Build);
    assert!(
        text.contains(&format!(
            "Recourse: {}",
            sweep::blend::FILLET3_WEDGE_RECOURSE
        )),
        "{text}"
    );
    if tightens {
        assert!(
            text.contains(&format!(
                "Recourse: {}, or, if this wedge opening is intended, tighten the tolerance below ",
                sweep::blend::FILLET3_WEDGE_RECOURSE,
            )) && offers(&text, mid / b.k()),
            "{text}"
        );
    } else {
        assert!(!text.contains("tighten the tolerance"), "{text}");
    }
}

/// **The material side's offer names the margin it carries**: the
/// pairing's own, over the folded arm, is a length; the wedge the
/// pairing re-quotes where its offer would leave the smooth verdict in
/// band (`geom_brep::WedgeRead::PairingWedge`) is a wedge opening, which a smaller
/// tolerance decides positive.
#[test]
fn the_material_side_offer_names_the_margin_it_carries() {
    // At the least ε the offers (their words and values) stand down; the lever runs.
    let tightens = !test_utils::the_offer_stands_down(
        geom_core::Tol::witness().eps(),
        "the_material_side_offer_names_the_margin_it_carries",
    );
    let b = Band::linear(Tol::witness()).expect("the run's band forms");
    let mid = (b.zero() + b.escalate()) / 2.0;
    let below = mid / b.k();
    for (name, size) in [
        (BlendDecision::MaterialSide.predicate(), "length"),
        (geom_brep::WedgeRead::PairingWedge.erased(), "wedge opening"),
    ] {
        let text = rendered(BlendDecision::MaterialSide, name);
        assert!(
            text.contains(&format!(
                "Recourse: {}",
                BlendDecision::MaterialSide.lever()
            )),
            "{name}: {text}"
        );
        if tightens {
            assert!(
                text.contains(&format!(
                    "Recourse: {}, or, if this {size} is intended, tighten the tolerance below ",
                    BlendDecision::MaterialSide.lever(),
                )) && offers(&text, below),
                "{name}: {text}"
            );
        } else {
            assert!(!text.contains("tighten the tolerance"), "{name}: {text}");
        }
    }
}

/// **`split_edge`'s in-band interiority reads whole through the blend's
/// operator door**, on a constructed value (no blend fixture reaches
/// the band): the decision as its subject, one recourse the blend can
/// take — the geometry, and the tolerance the positive margin gives —
/// and no declaration, which a blend does not take. The split's and
/// the Boolean's doors have their rows in `topo`
/// (`boolean::refusal_routes`).
#[test]
fn the_split_param_escalation_reads_whole_through_the_blend_door() {
    use test_utils::refusal::{recourse_markers, stage_prefixes, subjectless_escalations};
    // At the least ε only the tolerance the positive margin gives stands down.
    let tightens = !test_utils::the_offer_stands_down(
        geom_core::Tol::witness().eps(),
        "the_split_param_escalation_reads_whole_through_the_blend_door",
    );
    let text = BlendError::Op {
        site: "meridian split",
        source: Box::new(topo::EulerOpError::SplitParamEscalated {
            edge: topo::EdgeKey::default(),
            diag: escalation(geom_brep::SpanRead::EndChord.erased()),
        }),
    }
    .render(geom_brep::recourse::Reading::Build);
    assert_eq!(recourse_markers(&text), 1, "{text}");
    assert!(subjectless_escalations(&text).is_empty(), "{text}");
    assert!(stage_prefixes(&text, &[]).is_empty(), "{text}");
    let band = Band::linear(Tol::witness()).expect("the run's band forms");
    let below = (band.zero() + band.escalate()) / 2.0 / band.k();
    assert!(
        text.contains("whether a crossing lands strictly inside its edge is undecided: margin ")
            && text.contains(
                "Recourse: move the geometry so the crossing lands clearly away from the edge's \
                 ends"
            )
            && !text.contains("declare"),
        "{text}"
    );
    if tightens {
        assert!(
            text.contains(
                "clearly away from the edge's ends, or, if this distance from the edge's end is \
                 intended, tighten the tolerance below "
            ) && offers(&text, below),
            "{text}"
        );
    } else {
        assert!(!text.contains("tighten the tolerance"), "{text}");
    }
}
