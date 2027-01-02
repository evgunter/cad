//! **A refused blend's record is what its own size took, at every
//! channel and every scalar** (PR 9168, delta review 3). The door's
//! tries run in a detached `k_stats` frame; these rows hold the verdict,
//! escalation and mark logs of a point-stating refusal, and the
//! symbolic session's record at `Sym<Interval>`, to the node's own run.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use editor_core::analysis::ParamBox;
use editor_core::drive::{DEFAULT_SYM_MAX_DEGREE, DEFAULT_SYM_MAX_TERMS};
use editor_core::test_support::evaluate;
use editor_core::{
    AuthoredNode, CancelToken, DocEdit, DocumentId, EvalOptions, Evaluation, FailureLever, Formula,
    LoopProgram, Node, NodeStanding, ProfileDoc, ProfileProgram, RecipeNodeId, Speaker, StableName,
    apply,
};
use geom_core::sym::{Sym, SymBudget, SymRules, with_session_rules};
use geom_core::{Interval, Tol};

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn eval_sym(doc: &ProfileDoc) -> Evaluation<Sym<Interval>> {
    let budget = SymBudget {
        max_terms: DEFAULT_SYM_MAX_TERMS,
        max_degree: DEFAULT_SYM_MAX_DEGREE,
    };
    let opts = EvalOptions {
        param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::new()))),
        ..EvalOptions::default()
    };
    let (ev, _) = with_session_rules(budget, SymRules::shipped(), || {
        evaluate::<Sym<Interval>>(doc, None, &CancelToken::new(), &opts, Tol::witness())
    });
    ev
}

fn mint(doc: &ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("edit refused: {e}"));
    let id = applied.record.minted.expect("an insert mints an id");
    (applied.doc, id)
}

fn mm(x: f64) -> Formula {
    Formula::length_in(x, quantity::MM).unwrap()
}

fn plate(
    tag: &str,
    hole: Option<[f64; 3]>,
    height: f64,
) -> (ProfileDoc, RecipeNodeId, Vec<StableName>) {
    let mut loops = vec![
        LoopProgram::Rectangle {
            centre: [mm(40.0), mm(25.0)].into(),
            width: mm(80.0),
            height: mm(50.0),
        }
        .into(),
    ];
    if let Some([x, y, r]) = hole {
        loops.push(
            LoopProgram::Circle {
                centre: [mm(x), mm(y)].into(),
                radius: mm(r),
            }
            .into(),
        );
    }
    let (doc, profile) = mint(
        &ProfileDoc::empty(DocumentId::derive(tag), Tol::witness()),
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, extrude) = mint(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: mm(height),
            slide: editor_core::straight(),
        },
    );
    let edges = editor_core::all_edges(&eval(&doc), extrude);
    (doc, extrude, edges)
}

fn blend(
    doc: &ProfileDoc,
    extrude: RecipeNodeId,
    edge: &StableName,
    size: f64,
    chamfer: bool,
) -> (ProfileDoc, RecipeNodeId) {
    let node = if chamfer {
        Node::chamfer(extrude, mm(size), vec![edge.clone()])
    } else {
        Node::fillet(extrude, mm(size), vec![edge.clone()])
    };
    mint(doc, node)
}

/// How often each predicate decided, by name.
fn census(record: &[geom_core::k_stats::Verdict]) -> BTreeMap<geom_core::Predicate, usize> {
    let mut out = BTreeMap::new();
    for v in record {
        *out.entry(v.predicate).or_insert(0) += 1;
    }
    out
}

/// On a holed plate the refusal states a point, found by up to eleven
/// runs of the whole blend. A predicate a building request decides once
/// (the size decision among them) is decided at most once in the refused
/// request's record, and the refusal decides no more than a build does.
#[test]
fn a_point_stating_refusals_verdicts_are_the_ones_its_own_size_took() {
    let (doc, extrude, edges) = plate("r4-record-holed", Some([12.0, 12.0, 4.0]), 100.0);
    let mut seen = 0;
    let mut broken = Vec::new();
    for edge in &edges {
        for chamfer in [false, true] {
            let (d, node) = blend(&doc, extrude, edge, 60.0, chamfer);
            let ev = eval(&d);
            let Some(e) = crate::fixture::own_failure(&ev, node) else {
                continue;
            };
            let failure = e.failure(&d, Speaker::of(&d));
            let Some(point) = failure.levers.iter().find_map(|l| match l {
                FailureLever::Slot {
                    builds: Some(t), ..
                } => geom_core::Tell::told_in(t, failure.notation(geom_core::Notation::DEFAULT))
                    .to_string()
                    .trim_end_matches(" mm")
                    .parse::<f64>()
                    .ok(),
                _ => None,
            }) else {
                continue;
            };
            let (d2, built) = blend(&doc, extrude, edge, point, chamfer);
            let ev2 = eval(&d2);
            let Ok(whole) = ev2.usable(built) else {
                panic!("the premise (claim 2): {point} mm builds as told");
            };
            seen += 1;
            let (own, built_census) = (census(&e.verdicts), census(&whole.verdicts));
            for (predicate, &n) in &own {
                if built_census.get(predicate) == Some(&1) && n > 1 {
                    broken.push(format!(
                        "chamfer={chamfer} {edge:?}: {predicate} decided {n} times in the \
                         refusal's record, once in a build's"
                    ));
                }
            }
            if e.verdicts.len() > whole.verdicts.len() {
                broken.push(format!(
                    "chamfer={chamfer} {edge:?}: the refusal records {} verdicts, the build at \
                     the size it states {}",
                    e.verdicts.len(),
                    whole.verdicts.len()
                ));
            }
            if e.escalations.len() > 1 {
                broken.push(format!(
                    "chamfer={chamfer} {edge:?}: {} escalations on one refusal: {:?}",
                    e.escalations.len(),
                    e.escalations
                        .iter()
                        .map(geom_core::k_stats::Escalation::predicate)
                        .collect::<Vec<_>>()
                ));
            }
            if e.marks.iter().any(|m| m.before > e.verdicts.len()) {
                broken.push(format!(
                    "chamfer={chamfer} {edge:?}: a mark placed past the record's end"
                ));
            }
        }
    }
    println!("point-stating refusals seen: {seen}");
    assert!(seen > 0, "the premise: some refusal states a point");
    assert!(broken.is_empty(), "{}", broken.join("\n"));
}

/// The symbolic session's record rides a failure too (`NodeError::sym`),
/// and `k_stats::detached` does not frame it. At `Sym<Interval>` a
/// refused fillet's session record is its own request's: what its
/// decisions came to is no more than a build of the same edge's, as its
/// verdict log is.
#[test]
fn a_refused_blends_symbolic_record_is_the_one_its_own_size_took() {
    let (doc, extrude, edges) = plate("r4-record-sym", None, 10.0);
    let edge = edges
        .iter()
        .find(|name| format!("{name:?}").contains("LateralEdge"))
        .expect("the plate has a vertical edge");
    let at = |size: f64| {
        let (d, node) = blend(&doc, extrude, edge, size, false);
        let ev = eval_sym(&d);
        match ev.usable(node) {
            Err(NodeStanding::Failed { .. }) => {
                let e = crate::fixture::own_failure(&ev, node).expect("its own error");
                (
                    false,
                    e.verdicts.len(),
                    e.sym.counts(),
                    e.sym.registrations(),
                )
            }
            Ok(v) => (
                true,
                v.verdicts.len(),
                v.sym.counts(),
                v.sym.registrations(),
            ),
            other => panic!("neither built nor failed: {other:?}"),
        }
    };
    let (built, whole_verdicts, whole, whole_parts) = at(20.0);
    assert!(built, "the premise: a 20 mm fillet builds at Sym<Interval>");
    let (built, refused_verdicts, refused, refused_parts) = at(60.0);
    assert!(
        !built,
        "the premise: a 60 mm fillet is refused at Sym<Interval>"
    );
    println!("built: verdicts={whole_verdicts} counts={whole:?} registrations={whole_parts}");
    println!(
        "refused: verdicts={refused_verdicts} counts={refused:?} registrations={refused_parts}"
    );
    assert!(
        refused_verdicts < whole_verdicts,
        "the refusal's verdict log is its own: {refused_verdicts} against {whole_verdicts}"
    );
    assert!(
        refused.symbolic <= whole.symbolic
            && refused.numeric <= whole.numeric
            && refused_parts <= whole_parts,
        "a fillet refused at its clearance screen leaves more in the symbolic session than \
         one that builds: {refused:?} ({refused_parts} registrations) against {whole:?} \
         ({whole_parts}): the tries of sizes nobody asked for are in the refused node's record"
    );
}
