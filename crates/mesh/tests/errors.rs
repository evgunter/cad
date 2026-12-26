//! Error paths: absurd δ (zero/negative/poisoned/infinite), refused
//! `Nurbs` surfaces, and the resolution-overflow guard.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::*;
use geom_core::Tol;
use mesh::{TessellateError, tessellate};
use test_utils::f6::assert_f6_every_variant;

#[test]
fn zero_delta_is_refused() {
    let body = l_prism();
    match tessellate(&body, 0.0, Tol::witness()) {
        Err(TessellateError::InvalidChordalTolerance { value }) => assert_eq!(value, 0.0),
        other => panic!(
            "expected InvalidChordalTolerance, got {:?}",
            other.map(|_| ())
        ),
    }
}

#[test]
fn negative_delta_is_refused() {
    let body = l_prism();
    match tessellate(&body, -0.5, Tol::witness()) {
        Err(TessellateError::InvalidChordalTolerance { value }) => assert_eq!(value, -0.5),
        other => panic!(
            "expected InvalidChordalTolerance, got {:?}",
            other.map(|_| ())
        ),
    }
}

#[test]
fn poisoned_delta_is_refused() {
    let body = l_prism();
    match tessellate(&body, f64::NAN, Tol::witness()) {
        Err(TessellateError::InvalidChordalTolerance { value }) => assert!(value.is_nan()),
        other => panic!(
            "expected InvalidChordalTolerance, got {:?}",
            other.map(|_| ())
        ),
    }
}

#[test]
fn infinite_delta_is_refused() {
    let body = l_prism();
    match tessellate(&body, f64::INFINITY, Tol::witness()) {
        Err(TessellateError::InvalidChordalTolerance { value }) => {
            assert_eq!(value, f64::INFINITY);
        }
        other => panic!(
            "expected InvalidChordalTolerance, got {:?}",
            other.map(|_| ())
        ),
    }
}

#[test]
fn absurdly_fine_delta_overflows_typed() {
    // A denormal δ is finite and positive but demands ~10^162 chords
    // per circle — refused before allocating.
    let body = ball();
    match tessellate(&body, 5e-324, Tol::witness()) {
        Err(TessellateError::ResolutionOverflow { count }) => assert!(count > 16_777_216.0),
        other => panic!("expected ResolutionOverflow, got {:?}", other.map(|_| ())),
    }
}

test_utils::f6_variants! {
    /// `TessellateError`'s census: one ident per variant, feeding both
    /// the wildcard-free `match` rustc checks and the identifier
    /// roster the weld compares against the rendered cases. A variant
    /// added to the enum stops this file compiling; adding it here is
    /// also adding it to the roster, so it then reds until it has a
    /// case. The mechanism and what it does NOT weld are documented on
    /// [`test_utils::f6::assert_f6_every_variant`].
    const TESSELLATE_ERROR: TessellateError = [
        InvalidChordalTolerance,
        UnsupportedNurbsFace,
        UnsupportedSurface,
        UnsupportedCurve,
        DomainUnread,
        MissingEntity,
        ResolutionOverflow,
        StepNotPositive,
        CertificateExceeded,
        Triangulation,
        SelfTouchingTrimLoop,
        PinchWedge,
        BoundaryBoundsNoRegion,
        ChordedLoopsDoNotBoundFace,
        OuterLoopEnclosesNoArea,
        Band,
        TrimLoopOrientation,
        TieChainsApart,
        FoldedTriangle,
        ChordLensUncut,
        UnresolvedWinding,
        SphereTrimShape,
    ];
}

/// Every `Debug` field name `TessellateError`'s payloads carry, as the
/// punctuation a dump would print — the whole payload vocabulary, not
/// the subset one row happens to construct.
///
/// **What this roster is worth, stated honestly.** It is NOT what
/// catches an arm that starts printing `{self:?}`: every variant of
/// this enum is a struct variant, so a full dump carries `{`, which
/// [`test_utils::f6::assert_f6`] bans unconditionally, and it equals
/// the value's own `Debug`, which the same helper refuses. What these
/// entries buy over that is exactly one thing — a BRACE-FREE field
/// token in an otherwise prose sentence, `write!(f, "face: {face}")` —
/// and they are unwelded to the enum, so a payload field added to an
/// existing variant leaves them short in silence.
const TESSELLATE_ERROR_FIELDS: &[&str] = &[
    "value:",
    "face:",
    "note:",
    "edge:",
    "what:",
    "kind:",
    "count:",
    "bound:",
    "requested:",
    "allowance:",
    "error:",
    "cause:",
    "unresolved:",
    "corners:",
    "height:",
    "faces:",
    "uses:",
    "edges:",
];

/// The Display contract (#1111): a façade consumer renders a
/// `TessellateError` through the tessellator's own words, so every arm
/// must state what happened in prose — δ, the chart, the walk, the
/// unbuilt lane's note — and must never read as the `Debug` struct
/// dump the Python bindings were reduced to printing. The variant
/// identifier and the field-name punctuation are the dump's
/// fingerprints; asserting their ABSENCE is what keeps a future
/// `write!(f, "{self:?}")` from passing this test.
#[test]
fn tessellate_error_display_names_its_content_not_its_struct() {
    let face = topo::FaceKey::default();
    let edge = topo::EdgeKey::default();
    let cases = [
        (
            TessellateError::InvalidChordalTolerance { value: 0.0 },
            vec!["δ", "positive"],
        ),
        (
            TessellateError::UnsupportedNurbsFace {
                face,
                note: "a C⁰-creased direction",
            },
            vec!["NURBS face", "C⁰-creased direction"],
        ),
        (
            TessellateError::UnsupportedSurface {
                face,
                kind: geom::SurfaceKind::Spheroid,
            },
            vec!["spheroid face", "no mesh yet", geom_core::NOT_YET_ENDING],
        ),
        (
            TessellateError::UnsupportedCurve {
                edge,
                note: "an illegal-rational carrier",
            },
            vec!["carrier", "illegal-rational carrier"],
        ),
        (
            TessellateError::DomainUnread {
                face,
                cause: Box::new(topo::pcurves::RingPlacementError::OuterOpen {
                    winding: topo::joint::Winding {
                        deck: topo::Deck {
                            u: 1,
                            v: 0,
                            twin: false,
                        },
                    },
                }),
            },
            vec![
                "one sheet of its chart",
                "does not close in the face's chart",
            ],
        ),
        (
            TessellateError::MissingEntity {
                what: "a loop's face back-reference",
            },
            vec!["a loop's face back-reference", "corrupt"],
        ),
        (
            TessellateError::ResolutionOverflow { count: 1e9 },
            vec!["1e9", "coarser"],
        ),
        (
            TessellateError::StepNotPositive {
                span: 2.0,
                step: -0.5,
            },
            vec!["-5e-1", "2e0", "kernel defect"],
        ),
        (
            TessellateError::CertificateExceeded {
                face,
                bound: 2.0,
                requested: 1.0,
            },
            vec!["2e0", "1e0", "uncertified"],
        ),
        (
            TessellateError::Triangulation { face },
            vec!["CDT", "corrupt"],
        ),
        (
            TessellateError::SelfTouchingTrimLoop { face },
            vec!["trim loop", "T-junction"],
        ),
        (
            TessellateError::PinchWedge { face },
            vec!["one point", "sector", "single pass", "ring"],
        ),
        (
            TessellateError::BoundaryBoundsNoRegion { face },
            vec!["no region", "odd number", "even-odd"],
        ),
        (
            TessellateError::ChordedLoopsDoNotBoundFace { face },
            vec!["chorded", "do not", "bound", "finer chordal tolerance"],
        ),
        (
            TessellateError::OuterLoopEnclosesNoArea {
                face,
                error: geom_core::OrthonormalizeError {
                    axis: geom_core::OrthoAxis::U,
                    error: geom_core::UnitVec3Error::Degenerate,
                },
            },
            vec!["outer loop", "encloses no area", "first axis", "narrower"],
        ),
        (
            TessellateError::Band {
                error: geom_core::BandError::Empty {
                    zero: 1.0,
                    escalate: 1.0,
                },
            },
            vec!["band", "tolerance"],
        ),
        (
            TessellateError::TrimLoopOrientation { face },
            vec!["winds against", "complement", "a ring winds the same way"],
        ),
        (
            TessellateError::TieChainsApart {
                face,
                edges: [edge, edge],
            },
            vec!["tie", "bitwise", "chorded alike"],
        ),
        (
            TessellateError::ChordLensUncut { face, edge },
            vec!["lens read", "between a chord", "cut rounds"],
        ),
        (
            TessellateError::FoldedTriangle { face },
            vec!["folds over", "wound against"],
        ),
        (
            TessellateError::UnresolvedWinding {
                face,
                unresolved: Box::new(mesh::validate::Unresolved {
                    corners: [[1.0, 0.0, 0.0]; 3],
                    height: 2.5e-16,
                    allowance: 1.75e-15,
                }),
            },
            vec![
                "winding",
                "rounding of its own corner positions",
                "2.5e-16",
                "1.75e-15",
                "8 f64 epsilons",
            ],
        ),
        (
            TessellateError::SphereTrimShape {
                face,
                edge,
                cause: mesh::types::SphereTrimCause::PastPole,
            },
            vec!["chart lane", "past a chart pole or apex mid-edge"],
        ),
    ];
    assert_f6_every_variant(&cases, &TESSELLATE_ERROR, &[], TESSELLATE_ERROR_FIELDS);
}

/// **The open loop's refusal says what was read and prescribes no cure
/// the face may not have.** `DomainUnread` carries the face and the
/// lift's cause, not the face's surface, so its sentence cannot know
/// whether the loop is a seamless band's rim (which a seam closes), a
/// loop round a pole (which a vertex there closes) or a one-rim
/// cylinder face (which no seam or pole closes): it names the three and
/// sends the caller to none.
#[test]
fn the_open_loop_refusal_prescribes_no_seam_or_pole() {
    let text = TessellateError::DomainUnread {
        face: topo::FaceKey::default(),
        cause: Box::new(topo::pcurves::RingPlacementError::OuterOpen {
            winding: topo::joint::Winding {
                deck: topo::Deck {
                    u: 1,
                    v: 0,
                    twin: false,
                },
            },
        }),
    }
    .to_string();
    for read in [
        "winds the chart's period",
        "band no seam crosses",
        "pole or apex",
        "one rim",
    ] {
        assert!(text.contains(read), "`{read}` in {text}");
    }
    for cure in ["seam the face", "add a seam", "put a vertex", "restate"] {
        assert!(!text.contains(cure), "no `{cure}` in {text}");
    }
}

/// **Each cause of `DomainUnread` says its own thing.** The refusal
/// carries the ring door's cause (`topo::pcurves::RingPlacementError`),
/// and its sentence is the cause's: each names what is true of a body
/// that raises it, no two are one sentence, and each cause's
/// `name()` is its own word.
#[test]
fn each_domain_unread_cause_has_its_own_sentence_and_word() {
    use topo::pcurves::{ChainSideStop, ChainSideUnread, RingPlacementError as R, SplineTrimGap};
    let (face, ring) = (topo::FaceKey::default(), topo::LoopKey::default());
    let cause = geom_core::k_stats::decide_positive(
        geom_core::test_support::StandIn::Reading,
        geom_core::Margin::of(0.0),
        geom_core::Band::linear(Tol::witness()).unwrap(),
    )
    .unwrap_err();
    let counted = &geom_core::work::Counted {
        name: "copies",
        unit: "copies",
    };
    let ran_out = geom_core::work::Allowed::fixed(geom_core::work::Cap::new(counted, 9)).ran_out(9);
    let stopped = |stop| R::Undecided {
        ring,
        cause: ChainSideUnread::Stopped(stop),
    };
    let winding = topo::joint::Winding {
        deck: topo::Deck {
            u: 1,
            v: 0,
            twin: false,
        },
    };
    let gap = topo::pcurves::LiftGap {
        half_edge: topo::HalfEdgeKey::default(),
    };
    let cases = [
        (R::Gap(gap), "gap", "has no lift in the face's chart"),
        (
            R::OuterOpen { winding },
            "outer_open",
            "its outer loop does not close",
        ),
        (
            R::RingOpen { ring, winding },
            "ring_open",
            "a ring of it does not close",
        ),
        (
            R::RingEmpty { ring },
            "ring_empty",
            "a ring of it is one vertex",
        ),
        (
            R::OuterEmpty,
            "outer_empty",
            "its outer loop is a single point",
        ),
        (R::NoShift { ring }, "no_shift", "no whole number"),
        (R::Shifts { ring }, "shifts", "more than one whole number"),
        (
            R::Copies { ring },
            "copies",
            "more of the chart's periods than",
        ),
        (
            R::Undecided {
                ring,
                cause: ChainSideUnread::InBand(cause.erased()),
            },
            "undecided",
            "within the tolerance band",
        ),
        (
            stopped(ChainSideStop::Within),
            "undecided",
            "or no reading parts them",
        ),
        (
            stopped(ChainSideStop::Work(ran_out)),
            "undecided",
            "stopped short, and the kernel's bound of 9 copies ran out",
        ),
        (
            stopped(ChainSideStop::NoWindow),
            "undecided",
            "has lever arms",
        ),
        (
            stopped(ChainSideStop::NoBracket),
            "undecided",
            "no finite bracket",
        ),
        (
            R::SplineTrimUnread {
                ring: None,
                cause: SplineTrimGap::Pending,
            },
            "spline_trim_unread",
            "spline face with a ring",
        ),
    ];
    // Every variant, numbered by a match with no wildcard: a cause added
    // to the enum stops this row compiling until it is numbered here, and
    // then reds until it has a case above.
    let variant = |c: &R| match c {
        R::Gap(_) => 0,
        R::OuterOpen { .. } => 1,
        R::RingOpen { .. } => 2,
        R::OuterEmpty => 3,
        R::RingEmpty { .. } => 4,
        R::NoShift { .. } => 5,
        R::Shifts { .. } => 6,
        R::Copies { .. } => 7,
        R::SplineTrimUnread { .. } => 8,
        R::Undecided { cause, .. } => match cause {
            ChainSideUnread::InBand(_) => 9,
            ChainSideUnread::Stopped(ChainSideStop::Within) => 10,
            ChainSideUnread::Stopped(ChainSideStop::Work(_)) => 11,
            ChainSideUnread::Stopped(ChainSideStop::NoWindow) => 12,
            ChainSideUnread::Stopped(ChainSideStop::NoBracket) => 13,
        },
    };
    let mut numbered: Vec<usize> = cases.iter().map(|(c, _, _)| variant(c)).collect();
    numbered.sort_unstable();
    assert_eq!(numbered, (0..14).collect::<Vec<_>>(), "one case per cause");
    let mut sentences = Vec::new();
    for (cause, word, says) in cases {
        let text = TessellateError::DomainUnread {
            face,
            cause: Box::new(cause),
        }
        .to_string();
        assert!(text.contains(says), "{word}: `{says}` in {text}");
        assert_eq!(cause.name(), word, "{cause:?}");
        sentences.push(text);
    }
    let mut distinct = sentences.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(
        distinct.len(),
        sentences.len(),
        "no two causes say one thing"
    );
}
