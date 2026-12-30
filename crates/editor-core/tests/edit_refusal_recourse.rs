//! **A refusal's recourse is a claim, and these rows follow it.**
//!
//! A recourse the door cannot honour is the defect a missing one only
//! looks like, so each row here takes the way through a refusal names
//! and shows the door accepting it: a continuous variable beside a
//! count, a count defined as a count, a forward reference rebound
//! back. And a door that forwards an edit refusal the user never
//! authored states its own recourse rather than the edit door's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::{block, block_on};
use crate::fixture;
use editor_core::{
    Dimension, Distribution, DocEdit, DocumentId, EditError, Formula, FreeVar, Node, ProfileDoc,
    ProfileProgram, RecipeNodeId, SplitError, UnitSym, VarKind, VarName, apply,
    resolve::UpstreamCause,
};
use fixture::{insert, len, run, step};
use geom_core::{Sign, Tol};
use std::collections::BTreeSet;

fn p(name: &'static str) -> VarName {
    VarName::from_static(name)
}

fn edit(doc: &ProfileDoc, e: DocEdit<ProfileProgram>) -> Result<ProfileDoc, EditError> {
    apply(doc, &e, Tol::witness()).map(|a| a.doc)
}

fn length(mm: f64) -> FreeVar {
    FreeVar::written_length(quantity::WrittenLength::in_unit(mm, quantity::MM))
}

pub(crate) fn mm() -> UnitSym {
    UnitSym::from_def(&quantity::MM.def())
}

/// **A count's unit and distribution: the variable the sentence names
/// gets through.** Both refusals name declaring a continuous variable
/// in the count's place, since a kind is fixed; the declare door
/// accepts one, and the unit and the distribution the count refused
/// then land on it.
#[test]
fn a_count_refuses_a_unit_and_a_distribution_and_names_the_variable_that_gets_through() {
    let doc = ProfileDoc::empty(DocumentId::derive("recourse-count"), Tol::witness());
    let doc = edit(
        &doc,
        DocEdit::DeclareVar {
            name: p("n"),
            def: editor_core::VarDecl::Free(FreeVar::Count { value: 4 }),
        },
    )
    .unwrap();
    let band = Distribution::Band { lo: -0.1, hi: 0.1 };
    let refusals = [
        edit(
            &doc,
            DocEdit::SetVarUnit {
                var: p("n").into(),
                unit: mm(),
            },
        )
        .expect_err("a count has no unit"),
        edit(
            &doc,
            DocEdit::SetVarDistribution {
                var: p("n").into(),
                distribution: Some(band),
            },
        )
        .expect_err("a count has no distribution"),
    ];
    for refusal in &refusals {
        let text = refusal.to_string();
        assert!(
            text.contains("Recourse: declare a continuous variable in its place")
                && !text.contains("There is no way through"),
            "the count arm names the continuous variable: {text}"
        );
    }
    let declared = edit(
        &doc,
        DocEdit::DeclareVar {
            name: p("w"),
            def: editor_core::VarDecl::Free(length(4.0)),
        },
    )
    .expect("the declare door mints a continuous variable beside the count");
    let with_unit = edit(
        &declared,
        DocEdit::SetVarUnit {
            var: p("w").into(),
            unit: mm(),
        },
    )
    .expect("the continuous variable takes a unit");
    edit(
        &with_unit,
        DocEdit::SetVarDistribution {
            var: p("w").into(),
            distribution: Some(band),
        },
    )
    .expect("the continuous variable takes a distribution");
}

/// **A count redefined as a length: the definition door refuses with
/// a recourse of two halves, and each gets through.** A kind is fixed
/// when a variable is declared, so the door refuses whether or not a
/// slot reads it; a definition of the count's own kind lands, and so
/// does a new variable of the offered kind.
#[test]
fn a_count_refuses_a_definition_of_another_kind_with_a_recourse_that_gets_through() {
    let doc = ProfileDoc::empty_derived("recourse_count_slot", Tol::witness());
    let (doc, body) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: p("n"),
            def: editor_core::VarDecl::Free(FreeVar::Count { value: 3 }),
        },
    );
    let (doc, k) =
        crate::fixture::index_of(doc, "k", Formula::named(p("n"), Dimension::Count), None);
    let (doc, _row) = crate::fixture::family_of(
        doc,
        body,
        crate::fixture::slides_along(k, [1.0, 0.0, 0.0], 2.0),
    );
    let refused = edit(
        &doc,
        DocEdit::DefineVar {
            var: p("n").into(),
            def: editor_core::VarDecl::Free(length(4.0)),
            fresh: Vec::new(),
        },
    )
    .expect_err("n is a count for good");
    assert!(
        matches!(
            refused,
            EditError::VarKindFixed {
                kind: VarKind::Count,
                offered: VarKind::Length,
                ..
            }
        ),
        "the definition door refuses the other kind: {refused:?}"
    );
    let text = refused.to_string();
    assert!(
        text.contains(
            "Recourse: offer a definition of kind count, or declare a new variable of kind length"
        ),
        "the kind's recourse: {text}"
    );
    // Its first half, followed: a definition of the count's own kind.
    edit(
        &doc,
        DocEdit::DefineVar {
            var: p("n").into(),
            def: editor_core::VarDecl::Free(FreeVar::Count { value: 5 }),
            fresh: Vec::new(),
        },
    )
    .expect("a count definition lands on the count");
    // Its second half: a new variable of the offered kind.
    edit(
        &doc,
        DocEdit::DeclareVar {
            name: p("w"),
            def: editor_core::VarDecl::Free(length(4.0)),
        },
    )
    .expect("a length variable declares beside the count");
}

/// A document holding a fillet whose selection was rebound onto a
/// node inserted after the fillet, and the rim edge it read before the
/// rebind. A selection is a frozen name with no document-order rule,
/// so the rebind is admitted and the reference points forward. The
/// document evaluates once rebound back: the split pins its instance
/// over the part's own geometry, which a part that does not build has
/// none of.
fn forward_selection() -> (ProfileDoc, editor_core::StableName, editor_core::StableName) {
    let doc = ProfileDoc::empty_derived("recourse_split_forward", Tol::witness());
    let (doc, a) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let rim = |doc: &ProfileDoc, node| {
        fixture::rim_edge(
            node,
            editor_core::CapEnd::End,
            fixture::piece(doc, node, 0, 0),
        )
    };
    let ra = rim(&doc, a);
    let (doc, fillet) = insert(
        doc,
        Node::Fillet {
            radius: len(0.1),
            selection: editor_core::Operand::select(a, vec![ra.clone()]),
        },
    );
    let doc = crate::fixture::place(doc, fillet).0;
    let (doc, c) = block(doc, (0.5, 1.5), (0.0, 1.0), 1.0);
    let (from, to) = (ra, rim(&doc, c));
    let body = doc.output(a, 0);
    let (doc, _) = step(
        doc,
        DocEdit::Rebind {
            body,
            from: from.clone(),
            to: to.clone(),
        },
    );
    (doc, to, from)
}

/// **A split that cannot rebuild a forward reference says what to
/// rebind, not what to edit.** The part is rebuilt in document order,
/// so a selection rebound onto a later node names a node the part does
/// not hold yet. The user never wrote that insert: the sentence states
/// the split's recourse, and the recourse, followed, splits.
#[test]
fn a_split_that_cannot_rebuild_a_forward_reference_names_the_rebind_that_gets_through() {
    let (doc, forward, back) = forward_selection();
    let cut: BTreeSet<RecipeNodeId> = doc.ids().iter().copied().collect();
    let split = |doc: &ProfileDoc| {
        editor_core::split(
            doc,
            &cut,
            DocumentId::derive("recourse-split-forward-part"),
            Tol::witness(),
            None,
            &editor_core::Stop::default(),
        )
    };
    let err = split(&doc).expect_err("the part cannot be rebuilt in order");
    assert!(
        matches!(
            &err,
            SplitError::PartEdit { error } if matches!(**error, EditError::DeclareNamesMissingNode { .. })
        ),
        "{err:?}"
    );
    let text = err.to_string();
    assert!(
        text.contains(
            "Recourse: rebind that reference to an entity of a node that comes before the node \
             carrying it, since the split rebuilds the part in document order"
        ) && !text.contains("name an entity of a node the document holds")
            && text.matches("Recourse:").count() == 1,
        "the split's own recourse, once, and not the insert door's: {text}"
    );
    let body = crate::fixture::body_selecting(&doc, &forward);
    let (back_doc, _) = step(
        doc,
        DocEdit::Rebind {
            body,
            from: forward,
            to: back,
        },
    );
    split(&back_doc).expect("rebound onto an earlier node, the cut splits");
}

/// The predicates a plain subtract logs that no owner has words for,
/// each group with its reason. A predicate in neither this list nor an
/// owner's table reds [`every_predicate_a_subtract_logs_has_words_or_a_reason`].
const WORDLESS: &[(&str, &[geom_core::Predicate])] = &[
    (
        // Tier 3 at the boolean door: the finish the door runs on its
        // result (`AtRestPolicy::finish`), its flat faces' corners and
        // edges read on their planes by the mint's incidence decider
        // (`geom_brep::read_point_incidence`, `read_incidence`), and its
        // +V reading (check 7) with its interval re-derivation. The
        // kernel checking its own bodies through tier 3's rules, so no
        // model question to put in words.
        "tier 3, at the boolean door",
        &[
            geom_brep::ChartIncidence::Line.erased(),
            geom_brep::ChartIncidence::Point.erased(),
            topo::AtRestRead::VolumeExact.erased(),
        ],
    ),
    (
        // Containment's boundary pre-pass, which the Boolean raises as
        // containment's own question, a crossing's or a rim's, so no one
        // decision's words are true of it (`topo::decision_words`).
        "one name, three decisions",
        &[topo::ContainRead::Vertex.erased()],
    ),
    (
        // Raised by the loop-winding lane for every caller that asks
        // which way a loop turns on a plane (`topo::loop_winding`): the
        // join's ring roles, the face merge, and tier 3's role check at
        // the boolean door — so no one decision's words are
        // true of it.
        "one name, several decisions",
        &[topo::LoopTurnRead::Turn.erased()],
    ),
    (
        // `geom_brep::parting_side`'s two gates, raised by every
        // second-order parting that reads one: a bound tied with a face
        // (`topo::bound_side`), a declared tangency's lump, a curve
        // against a plane, so no one decision's words are true of them.
        "one parting, several decisions",
        &[
            geom_brep::EntersRead::SectorOrder2.erased(),
            geom_brep::EntersRead::SectorOrder2Arm.erased(),
        ],
    ),
    (
        // Filed: work/doctail/flip-reports-name-no-decision-for-most-predicates.md.
        "no words yet",
        &[
            topo::BoundSideRead::ChordSide.erased(),
            topo::ContainRead::Edge.erased(),
            topo::ContainRead::EdgeLength.erased(),
            topo::VertexGlueRead::PierceGermLine.erased(),
            topo::GermJoinRead::Chord.erased(),
            topo::GermJoinRead::Facing.erased(),
            topo::GermJoinRead::Nearest.erased(),
            topo::BoundSideRead::SectorSideCurved.erased(),
            geom_brep::CertifyRead::EndpointEnd.erased(),
            geom_brep::CertifyRead::EndpointStart.erased(),
            geom_brep::CertifyRead::MappedSource.erased(),
            geom_brep::CertifyRead::OnSurface1.erased(),
            geom_brep::CertifyRead::OnSurface2.erased(),
            geom_brep::WedgeRead::Arm.erased(),
            geom_brep::WedgeRead::Parting.erased(),
            geom_brep::WedgeRead::Sign.erased(),
            geom_brep::WedgeRead::Wedge.erased(),
            geom_brep::EntersRead::Enters.erased(),
            geom_brep::EntersRead::EntersArm.erased(),
            sweep::ExtrusionRead::NormalComponent.erased(),
            geom_brep::IntervalSpan::Forward.erased(),
            sweep::CosurfaceRead::SidePlanes.erased(),
            geom_brep::WithinBandRead::Within.erased(),
            geom_brep::CertifyRead::WitnessAtMid.erased(),
            geom_brep::CertifyRead::WitnessOnSurface1.erased(),
            geom_brep::CertifyRead::WitnessOnSurface2.erased(),
        ],
    ),
];

/// **Every predicate a plain subtract logs has words in its flip
/// report, or a stated reason not to.** The flip report reads one
/// lookup over every owner's words; a predicate that has words and
/// renders as the unnamed decision fell through it, and a listed
/// predicate that an owner has since given words to is a stale entry.
#[test]
fn every_predicate_a_subtract_logs_has_words_or_a_reason() {
    let doc = ProfileDoc::empty_derived("recourse_flip_census", Tol::witness());
    let (doc, a) = block(doc, (0.0, 3.0), (0.0, 3.0), 1.0);
    let (doc, m) = block_on(doc, a, (1.0, 2.0), (-1.0, 4.0), 0.5, 1.0);
    let (doc, _cut) = insert(
        doc,
        Node::Subtract {
            from: a.into(),
            tool: m.into(),
        },
    );
    let ev = run(&doc, &editor_core::EvalOptions::default());
    let logged: BTreeSet<geom_core::Predicate> = doc
        .ids()
        .iter()
        .filter_map(|id| ev.value(*id))
        .flat_map(|v| v.verdicts.iter().map(|verdict| verdict.predicate))
        .collect();
    let unnamed = format!("the margin of {}", geom_core::UNNAMED_DECISION);
    let mut problems = Vec::new();
    for &predicate in &logged {
        let text = UpstreamCause::PredicateFlip {
            predicate,
            at: RecipeNodeId::new(0, 1),
            from: Sign::Negative,
            to: Sign::Positive,
        }
        .to_string();
        let listed = WORDLESS
            .iter()
            .find(|(_, names)| names.contains(&predicate));
        match (text.starts_with(&unnamed), listed) {
            (true, None) => problems.push(format!(
                "{predicate} renders as the unnamed decision and is not listed: {text}"
            )),
            (false, Some((why, _))) => problems.push(format!(
                "{predicate} is listed ({why}) but renders words: {text}"
            )),
            (false, None) | (true, Some(_)) => {}
        }
        if text.contains(predicate.name()) {
            problems.push(format!("{predicate} renders its routing name: {text}"));
        }
        // The owners outside this crate, asked directly: words there
        // that the report does not show fell through the lookup.
        for words in [
            profile::gate::decision_subject(predicate),
            topo::decision_words(predicate),
        ]
        .into_iter()
        .flatten()
        {
            if !text.contains(words) {
                problems.push(format!(
                    "{predicate} has words ({words}) the report drops: {text}"
                ));
            }
        }
    }
    for (why, names) in WORDLESS {
        for name in *names {
            if !logged.contains(name) {
                problems.push(format!(
                    "{name} ({why}) is listed but the subtract logs no such predicate"
                ));
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
