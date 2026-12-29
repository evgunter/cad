//! **BLEND-6 R1 review probes** — the verb-neutral contract, held
//! red-capably over the WHOLE refusal battery, not only the arms the
//! chamfer fixtures reach.
//!
//! The review's mutation pass found that `blend6_verb_vocab.rs`'s
//! purity rows guard exactly the arms its fixtures reach: a shared arm
//! outside that set (`UnsupportedChain` was the witness) can regain a
//! hard `"fillet chain: "` prefix and 1673 sweep+editor-core tests
//! stay green. The contract those rows execute — mod.rs's
//! "Verb-neutral by contract: no arm here names a verb" — is stated
//! over EVERY arm, and `recourse_tests::seeds()` already renders every
//! arm; what was missing is the verb assertion over those renders.
//! Probe 1 supplies it.
//!
//! Probe 2 pins what a fillet caller reads at a nonpositive size: the
//! typed `Size` refusal both doors mint before anything is
//! metered, and the absence of predicate 1's headroom sentence, which
//! is false in both halves at a zero radius and advises reducing it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, BandError, Indeterminate, MarginDiag, Sign, Tol};
use sweep::blend::build::fillet_edges;
use sweep::blend::{
    BlendDecision, BlendError, BlendKind, BlendRefusal, BlendSite, ClassifiedMargin, Convexity,
    KnifeRefusal, OddEdge, PairMiss, UnbuiltEnd,
};
use sweep::test_support::cube;
use topo::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};

/// One value of every `BlendError` variant, in declaration order —
/// the same shape as `recourse_tests::seeds()` (which is `#[cfg(test)]`
/// inside the crate and not importable here; a divergence shows up as
/// an arm this list misses when the enum grows, exactly as it does for
/// the in-crate list).
fn seeds() -> Vec<BlendError> {
    let band = Band::new(1e-9, 1e-6).expect("a band");
    let decided = |predicate, m: f64, sign| ClassifiedMargin {
        predicate,
        reading: MarginDiag::value(m),
        band,
        sign,
    };
    vec![
        BlendError::Band(BandError::Empty {
            zero: 1.0,
            escalate: 0.5,
        }),
        BlendError::ChainNotConnected {
            edge: EdgeKey::default(),
        },
        BlendError::RadiusHeadroom {
            face: FaceKey::default(),
            margin: decided(
                BlendDecision::RadiusHeadroom.erased(),
                -1e-3,
                Sign::Negative,
            ),
            radius: 0.5,
        },
        BlendError::FaceClearanceUncertified {
            face: FaceKey::default(),
            margin: decided(BlendDecision::FaceClearance.erased(), -1e-3, Sign::Negative),
            gap: MarginDiag::value(0.2),
            fit: None,
            cross_chain: false,
        },
        BlendError::FaceClearanceUncertified {
            face: FaceKey::default(),
            margin: decided(BlendDecision::FaceClearance.erased(), -1e-3, Sign::Negative),
            gap: MarginDiag::value(0.2),
            fit: None,
            cross_chain: true,
        },
        BlendError::WedgeUnsettled {
            edge: EdgeKey::default(),
            wedge: sweep::blend::UnsettledWedge::Lamina,
        },
        BlendError::KnifeEdge {
            meet: sweep::blend::Meet::Edge(EdgeKey::default()),
            margin: decided(BlendDecision::KnifeRoom.erased(), -1e-3, Sign::Negative),
            refusal: KnifeRefusal::NoRoom { radius: 1.2 },
        },
        BlendError::BallDoesNotFit {
            meet: sweep::blend::Meet::Edge(EdgeKey::default()),
            margin: decided(BlendDecision::BallRoom.erased(), -0.2, Sign::Negative),
            radius: 0.6,
        },
        BlendError::SetbackDoesNotFit {
            meet: sweep::blend::Meet::Edge(EdgeKey::default()),
            margin: decided(BlendDecision::ChamferRoom.erased(), -0.2, Sign::Negative),
            setback: 0.6,
        },
        BlendError::Ungrown(Box::new(sweep::blend::Ungrown {
            meet: sweep::blend::Meet::Edge(EdgeKey::default()),
            kind: sweep::blend::BlendKind::Fillet,
            size: 0.4,
            at: geom_core::Point3::new(0.0, 0.6, 0.0),
            why: sweep::blend::UngrownWhy::Folds {
                margin: decided(
                    BlendDecision::SpineRegularity.erased(),
                    -1e-3,
                    Sign::Negative,
                ),
            },
        })),
        BlendError::SpineIrregular {
            margin: decided(
                BlendDecision::SpineRegularity.erased(),
                -1e-3,
                Sign::Negative,
            ),
            radius: 0.5,
        },
        BlendError::ChainNotG1 {
            vertex: VertexKey::default(),
            margin: decided(BlendDecision::ChainG1.erased(), 1e-3, Sign::Positive),
            arm: MarginDiag::value(0.5),
        },
        BlendError::ConvexitySignFlip {
            edge: EdgeKey::default(),
            margin: decided(geom_brep::WedgeRead::Sign.erased(), -1e-3, Sign::Negative),
            chain: Convexity::Convex,
        },
        BlendError::UnbuiltEnd(UnbuiltEnd::Valence {
            vertex: VertexKey::default(),
            valence: 4,
        }),
        BlendError::UnbuiltEnd(UnbuiltEnd::Seam {
            vertex: VertexKey::default(),
        }),
        BlendError::UnbuiltEnd(UnbuiltEnd::DependentNormals {
            vertex: VertexKey::default(),
            margin: None,
        }),
        BlendError::UnbuiltEnd(UnbuiltEnd::DependentNormals {
            vertex: VertexKey::default(),
            margin: Some(decided(
                BlendDecision::CornerIndependence.erased(),
                1e-12,
                Sign::Zero,
            )),
        }),
        BlendError::UnbuiltEnd(UnbuiltEnd::Indeterminate {
            vertex: VertexKey::default(),
        }),
        BlendError::UnbuiltEnd(UnbuiltEnd::CurvedEndFace {
            vertex: VertexKey::default(),
        }),
        BlendError::UnbuiltEnd(UnbuiltEnd::FootInsideAFace {
            vertex: VertexKey::default(),
        }),
        BlendError::UnbuiltEnd(UnbuiltEnd::FeetCross {
            edge: EdgeKey::default(),
            margin: decided(BlendDecision::CutOffFeet.erased(), -1e-3, Sign::Negative),
        }),
        BlendError::UnbuiltEnd(UnbuiltEnd::RunOut {
            vertex: VertexKey::default(),
            unrequested: EdgeKey::default(),
            odd: None,
        }),
        BlendError::UnbuiltEnd(UnbuiltEnd::RunOut {
            vertex: VertexKey::default(),
            unrequested: EdgeKey::default(),
            odd: Some(OddEdge {
                edge: EdgeKey::default(),
                convexity: Convexity::Concave,
            }),
        }),
        BlendError::ObliqueMixedCorner {
            vertex: VertexKey::default(),
            odd: EdgeKey::default(),
            margin: decided(BlendDecision::CapTransverse.erased(), 1e-3, Sign::Positive),
        },
        BlendError::SpineUnsupported {
            meet: sweep::blend::Meet::Edge(EdgeKey::default()),
            supports: "a support pair with no analytic arm",
            miss: PairMiss::Kinds,
        },
        BlendError::SpineUnsupported {
            meet: sweep::blend::Meet::Edge(EdgeKey::default()),
            supports: "a curved support pair off one axis",
            miss: PairMiss::NotCoaxial(decided(
                BlendDecision::SupportCoaxiality.erased(),
                1e-3,
                Sign::Positive,
            )),
        },
        BlendError::ChamferArmUnsupported {
            meet: sweep::blend::Meet::Edge(EdgeKey::default()),
            supports: "non-(plane–plane)",
            miss: PairMiss::Kinds,
        },
        BlendError::ChamferArmUnsupported {
            meet: sweep::blend::Meet::Edge(EdgeKey::default()),
            supports: "non-(plane–plane)",
            miss: PairMiss::NotCoaxial(decided(
                BlendDecision::SupportCoaxiality.erased(),
                1e-3,
                Sign::Positive,
            )),
        },
        BlendError::Escalated {
            site: BlendSite::Chain,
            decision: BlendDecision::RingClearance,
            source: Indeterminate {
                margin: MarginDiag::value(0.0),
                band,
                predicate: BlendDecision::RingClearance.erased(),
                terminal_sliver: false,
            },
        },
        BlendError::Escalated {
            site: BlendSite::Chain,
            decision: BlendDecision::RadiusHeadroom,
            source: Indeterminate {
                margin: MarginDiag::value(0.0),
                band,
                predicate: BlendDecision::RadiusHeadroom.erased(),
                terminal_sliver: false,
            },
        },
        BlendError::Escalated {
            site: BlendSite::Link {
                meet: sweep::blend::Meet::Edge(EdgeKey::default()),
                crescent: sweep::blend::Crescent::First,
            },
            decision: BlendDecision::RingClearance,
            source: Indeterminate {
                margin: MarginDiag::value(0.0),
                band,
                predicate: BlendDecision::RingClearance.erased(),
                terminal_sliver: false,
            },
        },
        BlendError::Escalated {
            site: BlendSite::Joint {
                vertex: VertexKey::default(),
            },
            decision: BlendDecision::ChainG1,
            source: Indeterminate {
                margin: MarginDiag::value(0.0),
                band,
                predicate: BlendDecision::ChainG1.erased(),
                terminal_sliver: false,
            },
        },
        BlendError::Repeated {
            meet: sweep::blend::Meet::Edge(EdgeKey::default()),
        },
        BlendError::Size {
            refusal: sweep::blend::BlendSizeRefusal::Size(geom_core::SizeRefusal::NaN),
        },
        BlendError::UnsupportedChain {
            edge: EdgeKey::default(),
            detail: "a chain shape that is not built",
        },
        BlendError::UnsupportedGeometry {
            at: EntityId::Face(FaceKey::default()),
            detail: "a stored shape the closed forms do not cover",
        },
        BlendError::BodyNotIntact {
            at: EntityId::HalfEdge(HalfEdgeKey::default()),
            breach: sweep::blend::Breach::Unresolved,
            detail: "a reference the plan followed",
        },
        BlendError::BodyNotIntact {
            at: EntityId::HalfEdge(HalfEdgeKey::default()),
            breach: sweep::blend::Breach::Unwalked,
            detail: "a cycle the plan walked",
        },
        BlendError::BodyNotIntact {
            at: EntityId::HalfEdge(HalfEdgeKey::default()),
            breach: sweep::blend::Breach::Disagrees,
            detail: "a corner the verdict classified",
        },
        BlendError::RingClearance {
            face: FaceKey::default(),
            chain: sweep::blend::Convexity::Convex,
            margin: decided(BlendDecision::RingClearance.erased(), -1e-3, Sign::Negative),
            bounded: false,
        },
        BlendError::Op {
            site: "strut mev",
            source: Box::new(topo::EulerOpError::DescriptionNotAdjacent {
                edge: topo::EdgeSubject::Minted,
            }),
        },
    ]
}

/// Whether a seeded arm is allowed to speak a verb's word mid-text —
/// the PR's own dispositions: ball facts keep ball language
/// (`RadiusHeadroom`, `SpineIrregular`, a knife or a rim with no room
/// for the ball, and an escalation routed to a ball predicate's
/// recourse), the
/// chamfer's own arm speaks as the chamfer (`ChamferArmUnsupported`).
/// The recourse constants the chain, geometry and seam-vertex arms
/// carry name no verb: the chamfer reaches each of them over its
/// plane–cylinder rims, so a clause conditioned on a verb would have a
/// chamfer refusal speak as the fillet.
fn verb_words_allowed(err: &BlendError) -> bool {
    match err {
        BlendError::RadiusHeadroom { .. }
        | BlendError::SpineIrregular { .. }
        | BlendError::KnifeEdge { .. }
        | BlendError::BallDoesNotFit { .. }
        | BlendError::SetbackDoesNotFit { .. }
        | BlendError::Ungrown(_)
        | BlendError::ChamferArmUnsupported { .. } => true,
        BlendError::Escalated { source, .. } => matches!(
            source.decided::<BlendDecision>(),
            Some(
                BlendDecision::RadiusHeadroom
                    | BlendDecision::SpineRegularity
                    | BlendDecision::KnifeRoom
                    | BlendDecision::BallRoom
                    | BlendDecision::ChamferRoom
                    | BlendDecision::SetbackRoom
                    | BlendDecision::ChamferForm
            )
        ),
        _ => false,
    }
}

/// **Probe 1a — no arm renders a verb PREFIX, over the whole battery.**
///
/// The composed refusal must render each door's verb exactly once for
/// EVERY seeded arm, and the inner text must not open with either
/// verb's word — which is the exact regression shape issue 917 fixed
/// (`"fillet assembly: …"`, `"fillet chain: …"` inside the shared
/// Display). The shipped suite holds this only on the arms its chamfer
/// fixtures reach; this row holds it on all of them, so re-inserting
/// the old prefix on ANY shared arm goes red here.
#[test]
fn no_arm_renders_a_verb_prefix_over_the_whole_battery() {
    for seed in seeds() {
        let inner = seed.render(geom_brep::recourse::Reading::Build);
        assert!(
            !inner.starts_with("fillet") && !inner.starts_with("chamfer"),
            "an inner Display must not open with a verb (the door supplies it): {inner}"
        );
        for verb in [BlendKind::Fillet, BlendKind::Chamfer] {
            let composed = BlendRefusal {
                verb,
                error: seed.clone(),
            }
            .render(geom_brep::recourse::Reading::Build);
            let prefix = format!("{verb}: ");
            assert!(
                composed.starts_with(&prefix),
                "the composed refusal opens with its door's verb: {composed}"
            );
            assert_eq!(
                composed.matches(&prefix).count(),
                1,
                "the verb prefix renders exactly once on every arm: {composed}"
            );
        }
    }
}

/// **Probe 1b — mid-text verb words appear only where a disposition
/// covers them.** Outside the allowlisted arms (ball facts, the
/// chamfer's own arm, the conditioned per-verb clauses), an arm's
/// rendered text carries neither verb's word at all.
#[test]
fn verb_words_appear_only_where_a_disposition_covers_them() {
    for seed in seeds() {
        if verb_words_allowed(&seed) {
            continue;
        }
        let text = seed.render(geom_brep::recourse::Reading::Build);
        assert!(
            !text.contains("fillet") && !text.contains("chamfer"),
            "a shared arm with no per-verb disposition must be verb-free: {seed:?} — {text}"
        );
    }
}

/// **Probe 2 — what a fillet caller actually reads at a nonpositive
/// radius**, executed. The fillet door refuses `Size`
/// before anything is metered, the way the chamfer door does: whether
/// the caller handed in a positive number is a fact about the REQUEST,
/// so a zero, a negative or a poisoned radius is named as invalid
/// input rather than levered into a margin. The false-fact half is
/// pinned too — the sentence must NOT be predicate 1's "radius 0 m
/// exceeds the curvature headroom … reduce the fillet radius", which
/// is false in both halves at zero and is advice with nowhere to go
/// from there.
#[test]
fn a_nonpositive_radius_fillet_refuses_as_invalid_input() {
    let t = Tol::witness();
    let body = sweep::test_support::finished("body", cube::<f64>(1.0, t), t);
    let edges: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    for radius in [0.0, -0.1, f64::NAN] {
        let err = fillet_edges(&body, &edges, radius, t)
            .expect_err("a nonpositive radius must not mint a body");
        assert!(
            matches!(err.error, BlendError::Size { .. }),
            "a nonpositive radius names the request, not the geometry, at r = {radius}: {err:?}"
        );
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert!(
            !text.contains("curvature headroom") && !text.contains("reduce the fillet radius"),
            "the refusal must not assert a headroom fact about the body: {text}"
        );
        assert!(
            text.starts_with("fillet: "),
            "the verb still crosses at the door: {text}"
        );
    }
}
