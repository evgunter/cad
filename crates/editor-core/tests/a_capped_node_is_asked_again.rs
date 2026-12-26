//! **A node that ran out of allowed work, from the document door**
//! (DESIGN `[failure]`): the refusal says so typed, and a run at a larger
//! work factor asks the node again whatever refusal is stored.
//!
//! The document is a loft of a square to the same square turned by 0.8,
//! shelled. Its walls are bilinear saddles, whose offset has no exact
//! form, so each is fitted. At half a metre to a side's half and ε = 1e-9
//! a wall's fit gets to 6.2e-9 m within the sample cap and to 2.5e-9 m
//! within twice it, still falling. The bound scales with the model, so
//! the loft is drawn at a size that scales with ε and is refused the same
//! way whatever ε the run is at.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{Recorder, desc, len, own_failure};
use editor_core::test_support::evaluate;
use editor_core::test_support::evaluate_recorded;
use editor_core::{
    Axis3, CancelToken, EvalOptions, Evaluation, Formula, LoftSection, Node, NodeErrorKind,
    ProfileDoc, RecipeNodeId, RecordMispairing, StationMove,
};
use geom_core::{Dual64, Tol};

fn times(factor: u32) -> EvalOptions {
    EvalOptions {
        allowance: geom_core::test_support::work_factor(factor),
        ..EvalOptions::default()
    }
}

/// The document and its shell node.
fn shelled_loft() -> (ProfileDoc, RecipeNodeId) {
    let scale = 5e8 * Tol::witness().eps();
    let (sin, cos) = 0.8_f64.sin_cos();
    let square = |turned: bool| {
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
            .map(|(x, y)| {
                if turned {
                    (cos * x - sin * y, sin * x + cos * y)
                } else {
                    (x, y)
                }
            })
            .map(|(x, y)| (x * scale, y * scale))
            .to_vec()
    };
    let mut r = Recorder::new();
    let [first, second] =
        [false, true].map(|turned| r.insert(Node::Profile(desc(vec![square(turned)]))));
    let loft = r.insert(Node::Loft {
        first: first.into(),
        then: vec![LoftSection {
            id: None,
            profile: second.into(),
            station: vec![StationMove::Slide {
                along: Axis3::Z,
                by: len(scale),
            }],
        }],
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(1),
        first_id: None,
    });
    let shell = r.insert(Node::Shell {
        thickness: len(0.05 * scale),
        open: editor_core::Operand::select(loft, vec![]),
    });
    (r.doc, shell)
}

fn run(doc: &ProfileDoc, prior: Option<&Evaluation<f64>>, opts: &EvalOptions) -> Evaluation<f64> {
    evaluate(doc, prior, &CancelToken::new(), opts, Tol::witness())
}

fn refusal(ev: &Evaluation<f64>, shell: RecipeNodeId) -> &NodeErrorKind {
    &own_failure(ev, shell).expect("the shell refuses").kind
}

/// **A run at a larger factor asks a capped node again**, and is not
/// handed the refusal its prior stored: at a factor of 1 the shell
/// refuses with the cap, how far it got and the factor, and over that
/// run as its prior a run at 2 refuses at 2. The loft, which refused
/// nothing, is served. And back at 1 over that run the node is asked
/// again as well: a prior holds values alone (`NodePrior::Held`).
///
/// The wall is one that a factor of 2 does not reach either, since what
/// follows a fitted wall in a shell (each seam between two fits) costs a
/// minute and more. `sweep`'s
/// `saddle_wall_offset_fit::a_larger_factor_answers_where_the_cap_stopped_and_moves_no_fit`
/// has the wall that it does.
///
/// Mutant: `EvalOptions::allowance` not handed to the shell refuses the
/// second run at a factor of 1.
#[test]
fn a_capped_node_is_asked_again_at_a_larger_factor() {
    let (doc, shell) = shelled_loft();
    let said = |ev: &Evaluation<f64>| {
        let capped = refusal(ev, shell).capped().expect("a cap reached");
        let out = capped.ran_out();
        assert_eq!(out.cap(), geom_brep::offset_fit::OFFSET_FIT_SAMPLE_CAP);
        assert!(0 < out.spent() && out.spent() <= out.allowed(), "{out:?}");
        (capped.factor().get(), out.allowed(), out.spent())
    };
    let at_1 = run(&doc, None, &times(1));
    let (factor, allowed, spent) = said(&at_1);
    assert_eq!((factor, allowed), (1, 2304));

    let at_2 = run(&doc, Some(&at_1), &times(2));
    assert_eq!(at_2.prior_refused, None, "the factor refuses no prior");
    assert_eq!(at_2.reused, at_1.order.len() - 1, "all but the shell");
    let (factor, allowed, further) = said(&at_2);
    assert_eq!((factor, allowed), (2, 4608));
    assert!(
        further > allowed / 2 && spent <= allowed / 2,
        "it got further"
    );

    let back = run(&doc, Some(&at_2), &times(1));
    assert_eq!(said(&back), (1, 2304, spent));
}

/// A box shelled by a wall of `by` of its half side, and its shell.
fn shelled_box(by: f64) -> (ProfileDoc, RecipeNodeId) {
    let scale = 5e8 * Tol::witness().eps();
    let mut r = Recorder::new();
    let square = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(x, y)| (x * scale, y * scale))
        .to_vec();
    let profile = r.insert(Node::Profile(desc(vec![square])));
    let solid = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(2.0 * scale),
        slide: editor_core::straight(),
    });
    let shell = r.insert(Node::Shell {
        thickness: len(by * scale),
        open: editor_core::Operand::select(solid, vec![]),
    });
    (r.doc, shell)
}

/// **A build of record that refused anything is the record of runs at its
/// own allowance alone**: a dual run refuses what its record refused
/// before asking, and a refusal crosses no factor, up or down, whether or
/// not it was a cap reached. One that answered everything is the record
/// of a run at any.
///
/// Mutants: a `refusals_hold_at` that asks only for no smaller allowance
/// binds the record at 2 to the run at 1; one asked of reached caps alone
/// binds the thick wall's; one asked of every record refuses the last.
#[test]
fn a_record_that_refused_serves_its_own_allowance_alone() {
    let (loft, loft_shell) = shelled_loft();
    let (thick, thick_shell) = shelled_box(3.0);
    for (doc, shell, a_cap) in [(loft, loft_shell, true), (thick, thick_shell, false)] {
        for made_at in [1, 2] {
            let record = run(&doc, None, &times(made_at).of_record());
            assert_eq!(refusal(&record, shell).capped().is_some(), a_cap);
            for asked_at in [1, 2] {
                let kind = bound(&doc, shell, &record, asked_at).expect("the shell refuses");
                assert!(
                    if made_at == asked_at {
                        matches!(kind, NodeErrorKind::RecordRefused)
                    } else {
                        matches!(
                            kind,
                            NodeErrorKind::RecordMispaired(RecordMispairing::Options)
                        )
                    },
                    "a record at {made_at} bound at {asked_at}: {kind:?}"
                );
            }
        }
    }
    let (doc, shell) = shelled_box(0.1);
    let record = run(&doc, None, &times(2).of_record());
    for asked_at in [1, 2, 4] {
        let kind = bound(&doc, shell, &record, asked_at);
        assert!(
            !matches!(
                kind,
                Some(NodeErrorKind::RecordMispaired(_) | NodeErrorKind::RecordRefused)
            ),
            "{kind:?}"
        );
    }
}

/// What the shell of `doc` refuses at `factor`, bound to `record`.
fn bound(
    doc: &ProfileDoc,
    shell: RecipeNodeId,
    record: &Evaluation<f64>,
    factor: u32,
) -> Option<NodeErrorKind> {
    let ev: Evaluation<Dual64> = evaluate_recorded(
        doc,
        None,
        record,
        &CancelToken::new(),
        &times(factor),
        Tol::witness(),
    );
    own_failure(&ev, shell).map(|e| e.kind.clone())
}

/// The loft with another shell, whose thickness is read from an index of
/// one value: a family of one member.
fn shelled_per_member() -> (ProfileDoc, RecipeNodeId) {
    let (doc, _) = shelled_loft();
    let loft = doc
        .ids()
        .into_iter()
        .find(|&id| matches!(doc.node(id), Some(Node::Loft { .. })))
        .expect("the document's loft");
    let (doc, k) = crate::fixture::index_of(doc, "k", Formula::count(1), None);
    let scale = 5e8 * Tol::witness().eps();
    let count = Formula::add(
        Formula::var(k, editor_core::Dimension::Count),
        Formula::count(1),
    )
    .unwrap();
    let thickness =
        Formula::mul(Formula::count_to_scalar(count).unwrap(), len(0.05 * scale)).unwrap();
    let (doc, shell) = crate::fixture::insert(
        doc,
        Node::Shell {
            thickness,
            open: editor_core::Operand::select(loft, vec![]),
        },
    );
    (crate::fixture::yielded(doc, shell), shell)
}

/// **A cap reached by one member of a family is a cap reached by the
/// family**: a script reads [`NodeErrorKind::capped`] and nothing else, and
/// the member's refusal says "allow more work" through the family's.
///
/// Red where `capped` reads no further than the family's own kind.
#[test]
fn a_family_whose_member_reached_a_cap_says_so() {
    let (doc, shell) = shelled_per_member();
    let ev = run(&doc, None, &times(1));
    let kind = refusal(&ev, shell);
    let NodeErrorKind::MemberRefused { source, .. } = kind else {
        panic!("the member's refusal is the family's: {kind:?}");
    };
    assert!(source.capped().is_some(), "{source:?}");
    assert!(kind.capped().is_some(), "the family hides its member's cap");
}

/// **A part's refused node is asked again at another factor too**: the part
/// holds a loft whose shell reaches the cap, and its product is a block that
/// reads neither, so the part's row is good and a prior carries it.
///
/// Red where a carried part row is served whatever allowance its refusals
/// were made at: the run at 2 then records the refusals made at 1 as its
/// own, and a dual at 2 binds to them.
#[test]
fn a_parts_refused_node_is_asked_again_at_a_larger_factor() {
    let tol = Tol::witness();
    let (part, _) = shelled_loft();
    let (part, profile) = crate::fixture::on_frame(
        part,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![crate::fixture::square(0.0, 0.0, 0.5)],
    );
    let (part, block) = crate::fixture::insert(
        part,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let part = crate::fixture::place(part, block).0;
    let mut store = crate::fixture::resolver::PartStore::default();
    let doc_ref = store.insert(part, tol);
    let resolved = crate::fixture::resolver::with_resolver(store);
    let at = |factor| EvalOptions {
        resolver: resolved.resolver.clone(),
        ..times(factor)
    };
    let doc = ProfileDoc::empty_derived("capped-part-host", tol);
    let (doc, instance) = crate::fixture::insert(doc, crate::fixture::mated_instance(doc_ref));
    let doc = crate::fixture::assemble_world_copies(doc);
    let bound = |record: &Evaluation<f64>, factor| {
        let ev: Evaluation<Dual64> =
            evaluate_recorded(&doc, None, record, &CancelToken::new(), &at(factor), tol);
        own_failure(&ev, instance).map(|e| e.kind.clone())
    };
    let at_1 = run(&doc, None, &at(1).of_record());
    assert!(at_1.usable(instance).is_ok(), "{:?}", at_1.stand(instance));
    // The part did refuse a node: its record crosses no factor.
    assert!(matches!(
        bound(&at_1, 2),
        Some(NodeErrorKind::RecordMispaired(RecordMispairing::Options))
    ));
    let at_2 = run(&doc, Some(&at_1), &at(2).of_record());
    assert_eq!(
        at_2.part_evaluations, 1,
        "the part's refused node is asked again under this run's allowance"
    );
}
