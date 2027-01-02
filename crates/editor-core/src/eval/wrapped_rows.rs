//! **What a refusal holds of another** ([`NodeErrorKind::raised`],
//! [`NodeErrorKind::capped`], [`NodeErrorKind::carried`]), kind by kind.

#![allow(clippy::unwrap_used, clippy::panic)]

use super::class::{NodeErrorClass, witnesses};
use super::{CarriedLevel, Holds, NodeErrorKind};
use crate::node::RecipeNodeId;
use geom_core::Tol;
use std::collections::BTreeSet;

/// A shell whose wall's fit reached a cap.
fn a_capped_shell() -> NodeErrorKind {
    let cap = geom_brep::offset_fit::OFFSET_FIT_SAMPLE_CAP;
    let face = topo::FaceKey::default();
    let error = topo::ShellError::Face {
        face,
        error: Box::new(topo::ReplaceFaceError::Fit {
            face,
            error: geom_brep::OffsetFitError::SeedOverCap {
                capped: geom_core::test_support::sample_capped_for_a_refusals_text(cap, 1, 0),
                grid: (49, 49),
            },
        }),
    };
    NodeErrorKind::Shell {
        error: Box::new(error),
        site: Box::default(),
    }
}

fn at_a_member(source: NodeErrorKind) -> NodeErrorKind {
    NodeErrorKind::MemberRefused {
        at: vec![(crate::VarId::new(2, 0), 3)],
        source: Box::new(source),
    }
}

fn at_a_step(refusal: NodeErrorKind) -> NodeErrorKind {
    NodeErrorKind::FoldStep {
        member: 2,
        read: crate::VarId::new(2, 2),
        refusal: Box::new(refusal),
    }
}

/// **A refusal that quotes another answers for its cap**, however deep.
/// No boolean asks a question that reads an allowance yet, so the fold
/// step's shell is written by hand; the family's is
/// `a_capped_node_is_asked_again`'s.
///
/// Red where either arm answers that it holds nothing.
#[test]
fn a_quoted_refusal_answers_for_its_cap() {
    let shell = a_capped_shell();
    let capped = shell.capped();
    assert!(capped.is_some());
    for quoting in [
        at_a_step(shell.clone()),
        at_a_member(shell.clone()),
        at_a_member(at_a_step(shell)),
    ] {
        assert_eq!(quoting.capped(), capped, "{quoting:?}");
        assert!(matches!(quoting.raised(), NodeErrorKind::Shell { .. }));
        assert!(quoting.carried().is_none(), "it is the node's own");
    }
    assert_eq!(at_a_member(NodeErrorKind::RecordRefused).capped(), None);
}

/// **A family of instances carries what its member's part carries**: the
/// part's node, in the part, which the member's sentence points at.
#[test]
fn a_family_carries_what_its_member_carries() {
    let part = witnesses::all(Tol::witness())
        .into_iter()
        .map(|(_, kind)| kind)
        .find(|kind| matches!(kind, NodeErrorKind::Part { .. }) && kind.carried().is_some())
        .unwrap();
    let at = |kind: &NodeErrorKind| -> Vec<(RecipeNodeId, bool)> {
        kind.carried_chain()
            .map(|CarriedLevel { document, node, .. }| (node, document.doc_ref().is_some()))
            .collect()
    };
    let family = at_a_member(part.clone());
    assert!(at(&part).iter().all(|&(_, in_the_part)| in_the_part));
    assert_eq!(at(&family), at(&part));
}

/// **Every arm that wraps a refusal says so**: the arms declared with a
/// [`NodeErrorKind`] or a `NodeRefusal` in them are the arms whose
/// witness answers that it holds one. The match in
/// [`NodeErrorKind::holds`] is exhaustive, which makes the author of an
/// arm visit it and does not tell them what their arm holds.
#[test]
fn every_arm_that_wraps_a_refusal_says_so() {
    let source = test_utils::source::code_only(include_str!("mod.rs"));
    let (_, declared) = source.split_once("\npub enum NodeErrorKind {\n").unwrap();
    let (declared, _) = declared.split_once("\n}\n").unwrap();
    let mut arm = "";
    let mut wrapping = BTreeSet::new();
    for code in declared.lines() {
        if let Some(head) = code.strip_prefix("    ")
            && head.starts_with(|c: char| c.is_ascii_uppercase())
        {
            arm = head.split(|c: char| !c.is_alphanumeric()).next().unwrap();
        }
        if ["NodeErrorKind", "NodeRefusal", "Box<Self>"]
            .iter()
            .any(|held| code.contains(held))
        {
            wrapping.insert(arm.to_owned());
        }
    }
    let answered: BTreeSet<String> = witnesses::all(Tol::witness())
        .into_iter()
        .filter(|(_, kind)| matches!(kind.holds(), Holds::Quoted(_)))
        .map(|(class, _): (NodeErrorClass, _)| format!("{class:?}"))
        .collect();
    assert!(!wrapping.is_empty());
    assert_eq!(wrapping, answered);
}
