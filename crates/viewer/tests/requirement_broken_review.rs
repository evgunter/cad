//! **Review rows over a requirement's one value** (PR 10094): a
//! requirement read once per member, one that holds before and after an
//! edit, and a callout put away.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::cell::RefCell;
use std::rc::Rc;

use crate::common;
use pncad::document::{ClearanceBounds, Dimension, Formula, Label, Node, RecipeNodeId};
use pncad::geom_core::Tol;
use viewer::evalseam::{CertifyDone, CertifyRequest, CertifyService};
use viewer::frame::{self, RequirementCount};
use viewer::session::{AssertedClaim, AssertedSeat, DocSession, SessionOp};
use viewer::test_support::{len, two_blocks_apart};

fn badge(session: &DocSession) -> String {
    let count = RequirementCount::of(&session.requirement_rows());
    frame::checks_badge(session.checks(), None, count, true)
        .label()
        .to_owned()
}

fn performed(session: &mut DocSession, op: SessionOp) -> Option<RecipeNodeId> {
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    outcome.made
}

fn labelled(session: &mut DocSession, node: RecipeNodeId, label: &str) {
    performed(
        session,
        SessionOp::SetLabel {
            node,
            label: Some(Label::new(label).expect("a label")),
        },
    );
}

fn clearance(session: &mut DocSession, [a, b]: [RecipeNodeId; 2], bound: f64) -> RecipeNodeId {
    performed(
        session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Body(a.into()),
            b: AssertedSeat::Body(b.into()),
            claim: AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(bound))),
        },
    )
    .expect("the requirement is a node")
}

/// **A requirement read once per member is a requirement.** Three fins
/// rest on a base, and the Checks window's own offer ("Assert that this
/// holds") is taken: one gap of zero, asked of each fin. Lifting the fins
/// 5 mm off the base breaks it at every one, and the badge says so.
///
/// Red while a value's requirement over a family has no readout
/// (`nodes::requirement_readout`): the badge reads `checks: clear`.
#[test]
fn a_requirement_broken_at_every_member_is_not_clear() {
    let (badge, word, said) = lifted_fins(false);
    assert!(badge.contains("1 requirement broken"), "the badge: {badge}");
    assert_eq!(word, "broken");
    assert!(
        said.ends_with("measured 5 mm at worst, broken on 3 of 3 members"),
        "{said}"
    );
}

/// **One broken at some members is broken, and says at how many**: the
/// second fin is lifted 5 mm and the third 10 mm, the first not at all.
///
/// Red if the first member's verdict stands for them all (`holds`), or
/// the number said is not the farthest off (`5 mm`).
#[test]
fn a_requirement_broken_at_some_members_says_at_how_many() {
    let (badge, word, said) = lifted_fins(true);
    assert!(badge.contains("1 requirement broken"), "the badge: {badge}");
    assert_eq!(word, "broken");
    assert!(
        said.ends_with("measured 10 mm at worst, broken on 2 of 3 members"),
        "{said}"
    );
}

/// The three fins lifted off the base, each by 5 mm, or, `rising`, each
/// 5 mm higher than the one before from none: the badge, the
/// requirement's word, and what it says.
fn lifted_fins(rising: bool) -> (String, &'static str, String) {
    use pncad::document::{
        BodyRead, Coord, DocEdit, FreeVar, Operand, Placed, TargetAxis, VarDecl, VarId, VarName,
    };
    use viewer::recourse::Offer;
    let tol = Tol::witness();
    let lift = VarName::new("lift").expect("a name");
    let doc = pncad::document::Doc::empty_derived("review-fins", tol);
    let (doc, _) = common::edited(
        &doc,
        DocEdit::DeclareVar {
            name: lift.clone(),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.0)),
        },
        tol,
    );
    let block = |doc: &_, at: [f64; 2], size: [f64; 3]| {
        let (doc, profile) = common::inserted(
            doc,
            viewer::test_support::rectangle(at, size[0], size[1]),
            tol,
        );
        common::inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(size[2]),
                slide: pncad::document::straight(),
            },
            tol,
        )
    };
    let (doc, base) = block(&doc, [0.0, 0.0], [0.2, 0.04, 0.01]);
    let (doc, _) = viewer::test_support::placed(&doc, base, tol);
    let (doc, fin) = block(&doc, [0.005, 0.01], [0.01, 0.02, 0.03]);
    let index = VarName::new("k").expect("a name");
    let (doc, _) = common::edited(
        &doc,
        pncad::pattern::index_decl(index.clone(), Formula::count(3), None),
        tol,
    );
    let k = doc.var_named("k").expect("the index");
    let scalar = Formula::count_to_scalar(Formula::var(k, Dimension::Count)).expect("a count");
    let along = Formula::mul(scalar, len(0.05)).expect("a length");
    let lift = Formula::named(lift, Dimension::Length);
    let lift = if rising {
        let k = Formula::count_to_scalar(Formula::var(k, Dimension::Count)).expect("a count");
        Formula::mul(k, lift).expect("a length")
    } else {
        lift
    };
    let up = Formula::add(len(0.01), lift).expect("a length");
    let bundle = Placed::of(
        &doc,
        Vec::new(),
        vec![
            (Coord::slide(TargetAxis::X), along),
            (Coord::slide(TargetAxis::Z), up),
        ],
    );
    let (doc, fins) = common::inserted(
        &doc,
        Node::place(
            BodyRead::plain(Operand::Node(fin)),
            Operand::Var(VarId::WORLD),
            bundle.bundle(),
        ),
        tol,
    );
    let copies = doc.outputs(fins);
    let (doc, _) = common::edited(&doc, DocEdit::yielding_more(&doc, k, &copies), tol);
    let doc = editor_core::test_support::assemble_world_copies(doc, tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    session.pump();
    // Each offer is tried before it is made: asked once, then drawn.
    let _ = viewer::test_support::finding_offers(session.whole_run());
    session.pump();
    let assert = viewer::test_support::finding_offers(session.whole_run())
        .expect("checked")
        .into_iter()
        .flatten()
        .find_map(|offer| match offer {
            Offer::Commit(commit) if matches!(commit.op, SessionOp::AssertQuieting { .. }) => {
                Some(commit.op.clone())
            }
            _ => None,
        })
        .unwrap_or_else(|| {
            panic!(
                "the window offers it: {:?}",
                viewer::test_support::finding_offers(session.whole_run())
            )
        });
    performed(&mut session, assert);
    session.pump();
    let doc = session.committed_doc();
    let id = doc
        .ids()
        .into_iter()
        .find(|&id| matches!(doc.node(id), Some(Node::Assertion(_))))
        .expect("the requirement");
    let lift = doc.var_named("lift").expect("the variable");
    performed(
        &mut session,
        SessionOp::SetVariable {
            var: lift,
            value: viewer::props::SlotValue::Continuous(0.005),
        },
    );
    session.pump();
    session.pump();
    let run = session.evaluation().expect("landed");
    let Ok(pncad::document::Stand::Family(family)) = run.stand(id) else {
        panic!("the premise: one verdict per fin");
    };
    let broken = family
        .members
        .members
        .iter()
        .filter(|(_, value)| {
            matches!(&value.payload,
                pncad::document::ValuePayload::Assertion(verdict) if verdict.holds() == Some(false))
        })
        .count();
    assert_eq!(
        broken,
        if rising { 2 } else { 3 },
        "the premise: the fins lifted off the base"
    );
    let row = session.node_row(id).expect("a row");
    let held = row.requirement().expect("a requirement has a verdict");
    let in_mm = viewer::props::Notation {
        length: pncad::prelude::MM,
        ..viewer::props::Notation::DEFAULT
    };
    (badge(&session), row.status_word(), held.said(in_mm))
}

/// A certify seam that answers when the row says so.
#[derive(Default, Clone)]
struct Held {
    asked: Rc<RefCell<Option<CertifyRequest>>>,
    ready: Rc<RefCell<Vec<CertifyDone>>>,
}

impl CertifyService for Held {
    fn submit(&mut self, request: CertifyRequest) {
        *self.asked.borrow_mut() = Some(request);
    }
    fn cancel(&mut self) {}
    fn poll(&mut self) -> Option<CertifyDone> {
        self.ready.borrow_mut().pop()
    }
    fn forget(&mut self) {}
    fn busy(&self) -> bool {
        !self.ready.borrow().is_empty()
    }
}

impl Held {
    fn answer(&self) {
        let request = self.asked.borrow().clone().expect("asked");
        self.ready.borrow_mut().push(CertifyDone {
            generation: request.generation,
            answers: pncad::analysis::clearances_at_nominal(
                &request.doc,
                &mut pncad::analysis::ClearanceMemo::new(),
                request.resolver,
                &pncad::document::Stop::default(),
                request.tol,
            ),
        });
    }
}

/// The blocks with a certified clearance at `bound`, its answer in.
fn certified(bound: f64) -> (DocSession, Held, [RecipeNodeId; 2], RecipeNodeId) {
    let tol = Tol::witness();
    let (doc, blocks, _) = two_blocks_apart(tol);
    let seam = Held::default();
    let mut session = common::inline_without_door(doc, tol).with_certifier(Box::new(seam.clone()));
    session.pump();
    let id = clearance(&mut session, blocks, bound);
    session.pump();
    seam.answer();
    session.pump();
    (session, seam, blocks, id)
}

/// **A clearance that holds before and after an edit does not flash**:
/// renaming a block changes no geometry, and the badge reads the same
/// from the edit to the certified answer.
///
/// Red while the landing's rows read `pending` until they are certified:
/// `checks: clear` becomes `checks: pending` and then clear again.
#[test]
fn a_clearance_that_holds_does_not_flash_pending_over_an_edit() {
    let (mut session, seam, [left, _], _) = certified(0.005);
    let before = badge(&session);
    let mut seen = vec![before.clone()];
    labelled(&mut session, left, "renamed");
    seen.push(badge(&session));
    session.pump();
    seen.push(badge(&session));
    seam.answer();
    session.pump();
    seen.push(badge(&session));
    assert!(seen.iter().all(|said| *said == before), "{seen:?}");
}

/// **An answer is kept only for the same question**: with the certified
/// answer owed, a rename keeps the last one, over two edits in a row too;
/// a bound or a body that changed is pending until it is answered, and
/// then reads the new answer.
///
/// Red if an answer is kept by its requirement alone (`holds` for
/// `pending` at the bound of 20 mm, which is broken), or is dropped where
/// a second edit stops the certify job (`pending` for the second
/// `holds`).
#[test]
fn an_answer_is_kept_only_while_nothing_it_was_asked_of_changed() {
    let word = |session: &DocSession, id| session.node_row(id).expect("a row").status_word();
    let (mut session, seam, [left, right], id) = certified(0.005);
    let mut seen = vec![word(&session, id)];
    for name in ["renamed", "renamed again"] {
        labelled(&mut session, left, name);
        session.pump();
        seen.push(word(&session, id));
    }
    let bound = pncad::document::SlotId::ClearanceBound(pncad::document::BoundEnd::Low);
    // The right block drawn out to twice its height is as far from the
    // left one, and another body.
    let height = pncad::document::SlotId::Distance;
    for (node, slot, value) in [(id, bound, 0.02), (right, height, 0.02)] {
        performed(
            &mut session,
            SessionOp::SetSlot {
                node,
                slot,
                value: viewer::props::SlotValue::Continuous(value),
            },
        );
        session.pump();
        seen.push(word(&session, id));
        seam.answer();
        session.pump();
        seen.push(word(&session, id));
    }
    assert_eq!(
        seen,
        [
            "holds", "holds", "holds", "pending", "broken", "pending", "broken"
        ]
    );
}

/// **A broken clearance stays marked over an edit that leaves it
/// broken.**
///
/// Red while its marks are taken off until the new landing is certified.
#[test]
fn a_broken_clearance_stays_marked_over_an_edit_that_leaves_it_broken() {
    let (mut session, seam, [left, _], _) = certified(0.02);
    let marked = |session: &DocSession| session.broken_sites(&session.requirement_rows()).len();
    let mut seen = vec![marked(&session)];
    labelled(&mut session, left, "renamed");
    session.pump();
    seen.push(marked(&session));
    seam.answer();
    session.pump();
    seen.push(marked(&session));
    assert_eq!(seen, [1, 1, 1], "marked before, between and after");
}

/// **A callout put away stays away until the answer changes**: renaming
/// the block a clearance names changes no answer.
///
/// Red while the callout is remembered by its sentence, which says the
/// blocks' names.
#[cfg(feature = "app")]
#[test]
fn driven_a_callout_put_away_stays_away_over_a_rename() {
    use viewer::app::drive::Driver;
    let tol = Tol::witness();
    let (session, _, [left, _], id) = certified(0.02);
    let doc = session.committed_doc().clone();
    let title = format!("{} is broken", viewer::nodes::name_of(&doc, id));
    let start = |doc, at: &str| {
        let mut driver = Driver::start_on(common::tempdir(at).join("prefs.toml"), tol, Some(doc))
            .expect("the app starts");
        driver.settle().expect("settles");
        driver
    };
    let mut driver = start(doc, "requirement-put-away");
    assert!(driver.shows(&title), "the premise: {}", driver.dump());
    driver.click("×", 0).expect("the callout is put away");
    driver.settle().expect("settles");
    assert!(!driver.shows(&title), "put away: {}", driver.dump());
    let name = viewer::nodes::name_of(driver.session().committed_doc(), left);
    driver.click(&name, 0).expect("the block is selected");
    driver.settle().expect("settles");
    // The name is the block's heading in Properties, its label field.
    let field = driver
        .screen()
        .iter()
        .filter(|landed| landed.text == name)
        .max_by(|a, b| a.allocated.height().total_cmp(&b.allocated.height()))
        .expect("the label field")
        .allocated
        .center();
    let primary = egui::PointerButton::Primary;
    driver
        .click_at(field, primary, egui::Modifiers::NONE, 1)
        .expect("the field has the keyboard");
    driver.type_text("er").expect("types");
    driver
        .key(egui::Key::Enter, egui::Modifiers::NONE)
        .expect("leaves the field");
    driver.settle().expect("settles");
    let renamed = viewer::nodes::name_of(driver.session().committed_doc(), left);
    assert_ne!(renamed, name, "the premise: {}", driver.dump());
    assert!(!driver.shows(&title), "it stays away: {}", driver.dump());
}

/// **A broken requirement asked of one member marks that member alone**:
/// a face of the third of three blocks, 10 mm from the block beside it
/// and asked for 50 mm, is marked with the face it is too close to. The
/// first two members, which nothing was asked of, are not.
///
/// Red while the site is looked up by its output and its name, which
/// every member of a pattern shares.
#[test]
fn a_broken_requirement_on_one_member_marks_that_member_alone() {
    let tol = Tol::witness();
    let block = |doc: &_, at: [f64; 2]| {
        let (doc, profile) =
            common::inserted(doc, viewer::test_support::rectangle(at, 0.02, 0.02), tol);
        common::inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(0.01),
                slide: pncad::document::straight(),
            },
            tol,
        )
    };
    let doc = pncad::document::Doc::empty_derived("review-member", tol);
    let (doc, left) = block(&doc, [0.0, 0.0]);
    let (doc, right) = block(&doc, [0.03, 0.10]);
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    let pattern = performed(
        &mut session,
        SessionOp::AddPattern {
            input: left.into(),
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Y),
                spacing: len(0.05),
            },
        },
    )
    .expect("a pattern");
    session.pump();
    for node in [pattern, right] {
        performed(&mut session, SessionOp::AddToProduct { node, body: None });
        session.pump();
    }
    let drawn = session
        .committed_doc()
        .placements_of(pattern)
        .first()
        .copied()
        .unwrap_or(pattern);
    let index = common::plate_index(&session);
    let third = *index.ids_in(drawn, 2).first().expect("the third is drawn");
    let face = index.face_of(third).expect("a named face");
    performed(
        &mut session,
        SessionOp::AddAssertion {
            a: AssertedSeat::Face(face),
            b: AssertedSeat::Body(right.into()),
            claim: AssertedClaim::Clearance(ClearanceBounds::AtLeast(len(0.05))),
        },
    );
    session.pump();
    session.pump();
    let index = common::plate_index(&session);
    let (doc, run) = session.landed_pair().expect("landed");
    let broken = session.broken_sites(&session.requirement_rows());
    assert_eq!(broken.len(), 1, "the premise: it is broken");
    let lit = viewer::marks::site(&index, doc, run, &broken, &session.display_view());
    let on = |member: u32| {
        index
            .ids_in(drawn, member)
            .iter()
            .filter(|id| lit.faces.contains(id))
            .count()
    };
    assert_eq!(
        [on(0), on(1), on(2)],
        [0, 0, 1],
        "only the third member's face is marked"
    );
}
