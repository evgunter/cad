//! Review of PR 10479: a document over its member budget, worked on
//! through the session. The copy `held` stands before the row that runs
//! out, so the run settles it and a trial of it has all that it reads.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{
    Bodies, BodyRead, DocEdit, Node, Operand, RecipeNodeId, TargetAxis, VarId, VarKind,
};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, StableName};
use viewer::session::{
    DatumSeat, DocSession, FaceSelection, Outstanding, PatternRuleSpec, Refusal, SessionOp,
};

struct Over {
    session: DocSession,
    held: RecipeNodeId,
    row: RecipeNodeId,
}

/// A plate, two copies of it in the world, and a row of three; landed, and
/// then the row's count set past the budget where `over`.
fn scene(over: bool) -> Over {
    let tol = Tol::witness();
    let (doc, _, plate) = common::parametric_plate(tol);
    let (doc, held) = common::placed_at(&doc, plate, [0.2, 0.0, 0.0], tol);
    // The product reads the second copy alone, so nothing reads `held`.
    let (doc, other) = common::placed_at(&doc, plate, [0.4, 0.0, 0.0], tol);
    let doc = doc
        .apply(
            &DocEdit::SetProduct {
                product: Some(other.into()),
            },
            tol,
        )
        .expect("the product reads a copy")
        .doc;
    let (doc, row) = common::row_of_copies(&doc, plate, 3, (TargetAxis::Y, 0.05), tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    assert_eq!(session.outstanding(), Outstanding::Current);
    if over {
        let op = common::recount_op(&session, row, i64::from(u32::MAX));
        let outcome = session.perform(op);
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        session.pump();
        assert!(matches!(session.outstanding(), Outstanding::Exhausted(_)));
        assert!(session.evaluation().is_some(), "the last picture stays");
    }
    Over { session, held, row }
}

/// A copy that stands before the family that runs out is given its own
/// space, as it is in a document inside its budget. Red if a trial is
/// refused for a node that it does not read.
#[test]
fn a_copy_before_the_row_that_runs_out_can_still_be_moved() {
    for over in [false, true] {
        let mut s = scene(over);
        let op = common::asm::unpin_op(s.session.committed_doc(), s.held);
        let outcome = s.session.perform(op);
        assert!(
            outcome.refusal.is_none(),
            "over budget {over}: {}",
            outcome.refusal.expect("refused")
        );
    }
}

/// The recourse that the window names is open: the count is lowered, the
/// row is deleted, and the count's edit is undone.
#[test]
fn a_document_over_its_budget_can_be_brought_back() {
    for way in 0..3 {
        let mut s = scene(true);
        let op = match way {
            0 => common::recount_op(&s.session, s.row, 2),
            1 => SessionOp::DeleteNode { node: s.row },
            _ => SessionOp::Undo,
        };
        let outcome = s.session.perform(op);
        assert!(
            outcome.refusal.is_none(),
            "way {way}: {:?}",
            outcome.refusal
        );
        s.session.pump();
        assert_eq!(s.session.outstanding(), Outstanding::Current, "way {way}");
    }
}

/// The document of every edit below, landed, then past its budget where
/// `over`: a plate, and copies of it on both sides of the row that runs
/// out, one of them reading it.
struct Around {
    session: DocSession,
    plate: RecipeNodeId,
    /// What the mates are made to: before the row.
    other: RecipeNodeId,
    /// A copy before the row, one after it, and one of the row as one
    /// body, which reads it.
    copies: [(&'static str, RecipeNodeId); 3],
}

const BEFORE: usize = 0;
const AFTER: usize = 1;
const READS_THE_ROW: usize = 2;

fn around(over: bool) -> Around {
    let tol = Tol::witness();
    let (doc, _, plate) = common::parametric_plate(tol);
    let (doc, before) = common::placed_at(&doc, plate, [0.2, 0.0, 0.0], tol);
    let (doc, other) = common::placed_at(&doc, plate, [0.4, 0.0, 0.0], tol);
    let (doc, row) = common::row_of_copies(&doc, plate, 3, (TargetAxis::Y, 0.05), tol);
    let (doc, after) = common::placed_at(&doc, plate, [0.6, 0.0, 0.0], tol);
    let (doc, fused) = viewer::test_support::inserted(
        &doc,
        Node::Union {
            members: Bodies::Family(row.into()),
        },
        tol,
    );
    let (doc, of_row) = viewer::test_support::inserted(
        &doc,
        Node::place(
            BodyRead::plain(Operand::from(fused)),
            Operand::Var(VarId::WORLD),
            pncad::document::stand().bundle(),
        ),
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    assert_eq!(session.outstanding(), Outstanding::Current);
    if over {
        past_its_budget(&mut session, row);
    }
    Around {
        session,
        plate,
        other,
        copies: [("before", before), ("after", after), ("of the row", of_row)],
    }
}

fn past_its_budget(session: &mut DocSession, row: RecipeNodeId) {
    let outcome = session.perform(common::recount_op(session, row, i64::from(u32::MAX)));
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    assert!(matches!(session.outstanding(), Outstanding::Exhausted(_)));
}

fn cap(doc: &editor_core::ProfileDoc, plate: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: plate,
        path: vec![editor_core::test_support::cap_role(
            doc,
            plate,
            end,
            geom_core::Tol::witness(),
        )],
    }
}

/// `copy`'s underside rested on `other`'s top.
fn rested(
    doc: &editor_core::ProfileDoc,
    plate: RecipeNodeId,
    copy: RecipeNodeId,
    other: RecipeNodeId,
) -> SessionOp {
    SessionOp::AddMate {
        placement: copy,
        mate: Box::new(crate::fixture::rest(
            Operand::select(Operand::Node(plate), vec![cap(doc, plate, CapEnd::Start)]),
            Operand::select(Operand::Node(other), vec![cap(doc, plate, CapEnd::End)]),
        )),
        values: Vec::new(),
    }
}

fn taken(session: &mut DocSession, op: SessionOp, of: &str) {
    let outcome = session.perform(op);
    if let Some(refusal) = outcome.refusal {
        panic!("{of}: {refusal}");
    }
}

/// The mates `placement` holds.
fn mates(session: &DocSession, placement: RecipeNodeId) -> usize {
    let node = session.committed_doc().node(placement);
    let bundle = node.and_then(Node::bundle).expect("a placement");
    bundle.iter().filter(|c| c.mate().is_some()).count()
}

/// **An edit that reads nothing of the row that runs out is made**, on a
/// copy before the row and on one after it: a new target, a mate added,
/// and that mate removed. Red where a trial takes a run that stopped for
/// no answer, or one that stopped before its copy for the copy's fault.
#[test]
fn a_document_past_its_budget_takes_an_edit_that_does_not_read_the_row() {
    for over in [false, true] {
        for at in [BEFORE, AFTER] {
            let mut s = around(over);
            let (said, copy) = s.copies[at];
            let said = format!("past its budget {over}, the copy {said}");
            let op = rested(s.session.committed_doc(), s.plate, copy, s.other);
            taken(&mut s.session, op, &said);
            assert_eq!(mates(&s.session, copy), 1, "{said}");
            let bundle = s.session.committed_doc().node(copy);
            let mate = (bundle.and_then(Node::bundle).expect("a placement").iter())
                .find(|c| c.mate().is_some())
                .expect("the mate")
                .id;
            let mate = pncad::document::MateRef {
                placement: copy,
                id: mate,
            };
            taken(&mut s.session, SessionOp::RemoveConstraint { mate }, &said);
            assert_eq!(mates(&s.session, copy), 0, "{said}");
            let op = common::asm::unpin_op(s.session.committed_doc(), copy);
            taken(&mut s.session, op, &said);
            let space = s.session.committed_doc().node_space(copy);
            assert_ne!(space, Some(VarId::WORLD), "{said}");
        }
    }
}

/// **A gesture that reads picked geometry reads it there**: a plane made
/// on a face is seated on it, and a row of copies runs along an edge. Red
/// where the plane is made with no mate, or either is refused.
#[test]
fn a_document_past_its_budget_takes_a_gesture_on_geometry_that_settled() {
    for over in [false, true] {
        let mut s = around(over);
        let edge = common::vertical_edge(&s.session, s.plate);
        let seat = DatumSeat {
            kind: VarKind::Plane,
            face: FaceSelection {
                name: cap(s.session.committed_doc(), s.plate, CapEnd::End),
                node: s.other,
                body: 0,
            },
        };
        let op = SessionOp::AddDatum {
            space: VarId::WORLD,
            seat: Some(Box::new(seat)),
        };
        let made = s.session.perform(op);
        assert!(made.refusal.is_none(), "{over}: {:?}", made.refusal);
        let datum = made.made.expect("a datum");
        assert_eq!(mates(&s.session, datum), 1, "past its budget {over}");
        let op = SessionOp::AddPattern {
            input: s.plate.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Edge(edge),
                spacing: common::len(0.1),
            },
        };
        taken(&mut s.session, op, &format!("past its budget {over}"));
    }
}

/// **An edit that reads the row is refused as untried**, never as one
/// that would fail, and nothing is written; it is made once the row fits.
/// Red where the refusal says that the copy would not stand, or where a
/// plane on the row's face is made with no mate.
#[test]
fn an_edit_that_reads_the_row_that_ran_out_is_said_to_be_untried() {
    for over in [false, true] {
        let mut s = around(over);
        let (_, copy) = s.copies[READS_THE_ROW];
        let doc = s.session.committed_doc().clone();
        let face = pncad::select::all_faces(s.session.evaluation().expect("landed"), copy)
            .into_iter()
            .next()
            .expect("the row has faces");
        let seat = DatumSeat {
            kind: VarKind::Plane,
            face: FaceSelection {
                name: face,
                node: copy,
                body: 0,
            },
        };
        for op in [
            common::asm::unpin_op(&doc, copy),
            SessionOp::AddDatum {
                space: VarId::WORLD,
                seat: Some(Box::new(seat)),
            },
        ] {
            let outcome = s.session.perform(op);
            if over {
                let refusal = outcome.refusal.expect("nothing of the row is known");
                assert!(matches!(refusal, Refusal::Stopped(_)), "{refusal}");
                assert!(s.session.committed_doc().bit_eq(&doc), "nothing is written");
            } else {
                assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
            }
        }
    }
}

/// **A mate the document refuses is refused for its own reason**, past the
/// budget as inside it: lowering the count would not make it. Red where a
/// mate that the door does not take is told as one that could not be tried.
#[test]
fn a_mate_the_document_refuses_says_why_past_its_budget() {
    let refusals = [false, true].map(|over| {
        let mut s = around(over);
        let (_, copy) = s.copies[BEFORE];
        [(s.plate, copy), (s.other, copy), (s.plate, s.plate)].map(|(on, to)| {
            let mate = Box::new(crate::fixture::rest(
                Operand::select(
                    Operand::Node(on),
                    vec![cap(s.session.committed_doc(), s.plate, CapEnd::Start)],
                ),
                Operand::select(
                    Operand::Node(to),
                    vec![cap(s.session.committed_doc(), s.plate, CapEnd::End)],
                ),
            ));
            let op = SessionOp::AddMate {
                placement: copy,
                mate,
                values: Vec::new(),
            };
            let refusal = s.session.perform(op).refusal.expect("no such mate");
            refusal.to_string()
        })
    });
    assert_eq!(refusals[1], refusals[0]);
}

#[cfg(feature = "app")]
mod driven {
    use eframe::egui::{self, Modifiers, Vec2};
    use viewer::app::drive::Driver;

    use super::{READS_THE_ROW, Refusal, SessionOp, around, common, mates};

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    /// **In the app, past the budget**: what the run worked out is drawn and
    /// the window says why the rest is not; a plane made on a face that settled is seated
    /// in one press; and the placement editor says that a change to the
    /// copy of the row could not be tried. Red where the driver takes a
    /// run that stopped for one still going, or where either edit is
    /// refused for the other's reason.
    #[test]
    fn the_app_takes_what_does_not_read_the_row_and_says_what_it_could_not_try() {
        let mut s = around(false);
        let dir = common::tempdir("rv-10479");
        let saved = dir.join("saved.pncad");
        let refusal: Option<Refusal> = s.session.perform(SessionOp::Save(saved.clone())).refusal;
        assert!(refusal.is_none(), "{refusal:?}");
        let mut d = Driver::start(dir.join("prefs.toml"), pncad::tolerance::witness())
            .expect("the app starts");
        d.resize(Vec2::new(1400.0, 900.0));
        d.open(&saved).expect("opened");
        d.settle().expect("settles");
        // The top of the copy at 0.4 m, off its middle.
        let top = pncad::geom_core::Point3::new(0.41, 0.01, 0.004);
        let at = d.at_point(top).expect("in view");
        click(&mut d, "3");
        d.key(egui::Key::A, Modifiers::COMMAND).expect("pressed");
        d.type_text("4000000000").expect("typed");
        d.key(egui::Key::Enter, Modifiers::NONE).expect("pressed");
        d.settle().expect("a run that stopped is at rest");
        assert!(
            d.dump()
                .contains("showing what was worked out: the run ran out of the member budget"),
            "{}",
            d.dump()
        );

        d.select(s.copies[READS_THE_ROW].1).expect("selected");
        d.settle().expect("settles");
        click(&mut d, "edit placement");
        click(&mut d, "a new space");
        assert!(d.dump().contains("this could not be tried"), "{}", d.dump());
        click(&mut d, "Discard pending changes");
        click(&mut d, "Close");

        d.click_at(at, egui::PointerButton::Primary, Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
        let before = d.session().committed_doc().ids().clone();
        click(&mut d, "Add");
        click(&mut d, "New plane");
        let doc = d.session().committed_doc();
        let datum = (doc.ids().into_iter())
            .find(|id| !before.contains(id))
            .unwrap_or_else(|| panic!("a plane is made: {}", d.dump()));
        assert_eq!(mates(d.session(), datum), 1, "seated on the face");
    }
}
