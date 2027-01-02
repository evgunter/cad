//! **A claim about a mould, as the viewer reads it**: that a body releases,
//! or that faces have a least draft, written in the document and answered on
//! its row.
//!
//! The part is a block whose side has a V-shaped notch in `y`. Pulled up it
//! releases, pulled across the notch it is held fast by the notch's two
//! sides, and its upright walls have no draft.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]

use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
use pncad::document::{Doc, Formula, LoopProgram, Node, Operand, ProfileProgram, RecipeNodeId};
use pncad::geom_core::Tol;
use pncad::prelude::StableName;
use viewer::combine::{AssertionEvent, AssertionMeasure};
use viewer::mouldtool::MouldEvent;
use viewer::nodes::{Judged, NodeRow};
use viewer::props::Notation;
use viewer::seats::{FaceRole, PlaneRole, SeatError};
use viewer::session::DocSession;
use viewer::session::{FaceSelection, Selection, SessionOp};
use viewer::test_support::{inserted, len};
use viewer::tools::{ToolKind, ToolNotice, Tools};

/// The notched outline, in centimetres.
const OUTLINE: [(f64, f64); 7] = [
    (0.0, 0.0),
    (4.0, 0.0),
    (4.0, 3.0),
    (0.0, 3.0),
    (0.0, 2.0),
    (1.0, 1.5),
    (0.0, 1.0),
];

fn angle(x: f64) -> Formula {
    Formula::literal(x, pncad::document::Dimension::Angle).expect("a finite angle")
}

/// Each face of a body, with its outward normal.
type Faces = Vec<(StableName, [f64; 3])>;

/// The notched block, and its faces.
fn part(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId, Faces) {
    let doc = Doc::<ProfileProgram>::empty_derived("a-notched-part", tol);
    let outline = LoopProgram::polygon(OUTLINE.map(|(x, y)| (x * 0.01, y * 0.01)));
    let outline = Node::Profile(ProfileProgram {
        loops: vec![outline.expect("finite corners").into()],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = inserted(&doc, outline, tol);
    let (doc, block) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.02),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut session = DocSession::inline(doc.clone(), tol);
    session.pump();
    let (_, eval) = session.landed_pair().expect("the block lands");
    let names = pncad::select::all_faces(eval, block);
    let faces = (names.into_iter())
        .map(|name| {
            let pose = pncad::select::face_frame(eval, block, &name).expect("a flat face");
            let out = geom_brep::OutwardNormal::from_chart(pose.axis, pose.sense).vec();
            (name, [out.x, out.y, out.z])
        })
        .collect();
    (doc, block, faces)
}

/// A document landed, and the row of each requirement in it.
struct Claimed {
    session: DocSession,
    rows: Vec<(RecipeNodeId, NodeRow)>,
}

impl Claimed {
    fn new(doc: Doc<ProfileProgram>, tol: Tol) -> Self {
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let rows = session.requirement_rows();
        Self { session, rows }
    }

    fn row(&self, claim: RecipeNodeId) -> &NodeRow {
        let held = self.rows.iter().find(|(id, _)| *id == claim);
        &held.expect("the claim is a requirement").1
    }

    fn judged(&self, claim: RecipeNodeId) -> Judged {
        let row = self.row(claim).requirement().expect("it is answered");
        row.judged()
    }

    fn said(&self, claim: RecipeNodeId) -> String {
        let row = self.row(claim).requirement().expect("it is answered");
        row.said(Notation::CANONICAL)
    }
}

/// **Each claim's row stands where its verdict does, and says what it was
/// decided on**: an undercut by its two faces, which the picture marks, a
/// short wall by the wall, and one that was not decided why it was not.
///
/// Red if a claim that failed or was not decided reads as one that holds.
#[test]
fn a_claim_about_a_mould_reads_as_its_verdict() {
    let tol = Tol::witness();
    let (doc, block, faces) = part(tol);
    let body = || Operand::output(block, 0);
    let facing = |axis: usize| {
        let (name, _) = (faces.iter())
            .find(|(_, out)| (out[axis] - 1.0).abs() < 1e-12)
            .expect("a face looks that way");
        let face = Operand::select(body(), vec![name.clone()]);
        RoleRead::through(
            Operand::Pose(Box::new(PoseDef::Plane { face })),
            PoseRole::Normal,
        )
    };
    let (up, across) = (facing(2), facing(1));
    let walls: Vec<StableName> = (faces.iter())
        .filter(|(_, out)| out[2].abs() < 0.5)
        .map(|(name, _)| name.clone())
        .collect();
    assert_eq!(walls.len(), OUTLINE.len());
    // An upright wall is short of this by its height times the angle: three
    // tolerances, past one and within ten.
    let hair = 3.0 * tol.eps() / 0.02;
    let mut doc = doc;
    let mut claim = |node| {
        let (with, claim) = inserted(&doc, node, tol);
        doc = with;
        claim
    };
    let out = claim(Node::releases(body(), up.clone()));
    let stuck = claim(Node::releases(body(), across));
    let short = claim(Node::least_draft(
        body(),
        Some(walls),
        up.clone(),
        angle(0.02),
    ));
    let open = claim(Node::least_draft(body(), None, up.clone(), angle(hair)));
    let square = core::f64::consts::FRAC_PI_2;
    let empty = claim(Node::least_draft(body(), None, up, angle(square)));

    let claimed = Claimed::new(doc, tol);
    assert_eq!(claimed.judged(out), Judged::Holds);
    assert_eq!(claimed.judged(stuck), Judged::Broken);
    assert_eq!(claimed.judged(short), Judged::Broken);
    assert_eq!(claimed.judged(open), Judged::Undecided);
    let why = claimed.row(open).requirement().and_then(|row| row.why());
    assert!(why.is_some(), "an undecided claim says why");
    let said = claimed.said(stuck);
    assert!(
        said.contains("releases")
            && said.contains("undercut of")
            && said.contains("on every line within"),
        "{said}"
    );
    let said = claimed.said(short);
    assert!(
        said.contains("draft of") && said.contains("leaning") && said.contains("behind"),
        "{said}"
    );

    // The picture marks the two sides of the notch, and the short wall.
    let sites = claimed.session.broken_sites(&claimed.rows);
    let marked = |claim| {
        let site = (sites.iter()).find(|site| site.requirement == claim);
        let entities = &site.expect("a broken claim is marked").entities;
        assert!(entities.iter().all(|entity| entity.output.is_some()));
        entities
            .iter()
            .filter(|entity| entity.name.is_some())
            .count()
    };
    assert_eq!(marked(stuck), 2);
    assert!(marked(short) >= 1);

    // A claim at a right angle has no answer: its node failed.
    let failed = (claimed.rows.iter()).find(|(id, _)| *id == empty);
    assert!(
        failed.is_none_or(|(_, row)| row.requirement().is_none()),
        "a claim of nothing is no requirement answered"
    );
    assert!(
        claimed
            .session
            .evaluation()
            .is_some_and(|run| run.node_error(empty).is_some())
    );
}

/// The assertion tool asking `measure`, over the notched block landed.
struct Asking {
    session: DocSession,
    tools: Tools,
    faces: Vec<(FaceSelection, [f64; 3])>,
}

impl Asking {
    fn new(measure: AssertionMeasure, tol: Tol) -> Self {
        let (doc, block, faces) = part(tol);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let mut tools = Tools::new();
        tools.open(ToolKind::Assertion);
        tools.asks(session.committed_doc(), measure);
        let faces = (faces.into_iter())
            .map(|(name, out)| {
                let face = FaceSelection {
                    name,
                    node: block,
                    body: 0,
                };
                (face, out)
            })
            .collect();
        Self {
            session,
            tools,
            faces,
        }
    }

    /// The face whose outward normal is along `axis`.
    fn facing(&self, axis: usize) -> FaceSelection {
        let found = (self.faces.iter()).find(|(_, out)| (out[axis] - 1.0).abs() < 1e-12);
        found.expect("a face looks that way").0.clone()
    }

    fn pick(&mut self, face: &FaceSelection) -> Vec<ToolNotice> {
        self.tools.feed_drawn(
            self.session.committed_doc(),
            Err(viewer::pickcache::NotIndexed::Absent),
            self.session.landed_pair(),
            &[SessionOp::Select(Selection::Face(face.clone()))],
        )
    }

    fn op(&self, measure: AssertionMeasure, at: f64) -> Result<SessionOp, SeatError> {
        let tool = self.tools.assertion().expect("the tool is open");
        tool.op_over(
            measure.claim(tool.relation(), measure.at(len(0.0), angle(at))),
            self.session.evaluation(),
        )
    }

    /// Commit the claim, and answer its node.
    fn commit(&mut self, measure: AssertionMeasure, at: f64) -> RecipeNodeId {
        let op = self.op(measure, at).expect("every pick is held");
        let made = self.session.perform(op);
        assert!(made.refusal.is_none(), "{:?}", made.refusal);
        self.session.pump();
        made.made.expect("a requirement")
    }

    fn judged(&self, claim: RecipeNodeId) -> Judged {
        let rows = self.session.requirement_rows();
        let (_, row) = (rows.iter().find(|(id, _)| *id == claim)).expect("it is a row");
        row.requirement().expect("it is answered").judged()
    }
}

/// **A release waits on its pull alone, and is of the body the pull's face
/// is on**: up it holds, and across the notch it fails on a line the
/// picture can draw, between the notch's two sides and square to neither.
///
/// Red if the commit claims another body or another pull than the picks
/// say, or if a failed release has no line.
#[test]
fn the_tool_claims_that_a_body_releases() {
    let tol = Tol::witness();
    let measure = AssertionMeasure::Releases;
    for (axis, judged) in [(2, Judged::Holds), (1, Judged::Broken)] {
        let mut asking = Asking::new(measure, tol);
        assert_eq!(
            asking.op(measure, 0.0),
            Err(SeatError::NoPlane {
                role: PlaneRole::Pull
            })
        );
        let pull = asking.facing(axis);
        assert!(asking.pick(&pull).is_empty());
        let claim = asking.commit(measure, 0.0);
        assert_eq!(asking.judged(claim), judged, "along {axis}");
        let failure = asking.session.mould_failure(claim);
        if judged == Judged::Holds {
            assert!(failure.is_none(), "what holds has nothing to draw");
            continue;
        }
        let failure = failure.expect("a failed release says its line");
        assert_eq!(failure.faces.len(), 2);
        let [from, to] = failure.points[..] else {
            unreachable!("a line has two ends: {:?}", failure.points)
        };
        let along = to - from;
        assert!(along.x.abs() < 1e-9 && along.z.abs() < 1e-9, "{along:?}");
        // The notch is a centimetre wide at its mouth.
        assert!(along.y.abs() > 1e-4 && along.y.abs() < 0.01, "{along:?}");
        for end in [from, to] {
            assert!(end.x > 0.0 && end.x < 0.01, "in the notch: {end:?}");
        }
    }
}

/// **A least draft is of the faces picked after the pull**, and one of no
/// face is withheld rather than claimed of nothing. An upright wall fails
/// it at a point of that wall.
///
/// Red if the pull is claimed as a face, a face picked again is not let
/// go, or a claim of no face commits.
#[test]
fn the_tool_claims_the_least_draft_of_the_faces_picked() {
    let tol = Tol::witness();
    let measure = AssertionMeasure::LeastDraft;
    let mut asking = Asking::new(measure, tol);
    let (pull, wall, other) = (asking.facing(2), asking.facing(1), asking.facing(0));
    assert!(asking.pick(&pull).is_empty());
    let unpicked = Err(SeatError::NoFace {
        role: FaceRole::Moulded,
    });
    assert_eq!(asking.op(measure, 0.02), unpicked);
    assert!(asking.pick(&wall).is_empty() && asking.pick(&other).is_empty());
    assert!(asking.pick(&other).is_empty(), "a second click lets go");
    let held = asking.tools.mould().expect("it asks of a mould");
    assert_eq!(held.faces().faces(), std::slice::from_ref(&wall.name));
    assert_eq!(held.pull_face(), Some(&pull));

    let claim = asking.commit(measure, 0.02);
    assert_eq!(asking.judged(claim), Judged::Broken);
    let failure = asking.session.mould_failure(claim).expect("a short face");
    assert_eq!(failure.faces, std::slice::from_ref(&wall.name));
    let [at] = failure.points[..] else {
        unreachable!("one point: {:?}", failure.points)
    };
    assert!((at.y - 0.03).abs() < 1e-9, "on the wall: {at:?}");
}

/// **The two sets of picks are held apart**: a face picked for a clearance
/// is the pull once the form asks of a mould, the picks made there are no
/// seat of the clearance, and they stand when the form comes back.
#[test]
fn a_change_of_measure_keeps_both_sets_of_picks() {
    let tol = Tol::witness();
    let mut asking = Asking::new(AssertionMeasure::Clearance, tol);
    let (first, wall) = (asking.facing(2), asking.facing(1));
    assert!(asking.pick(&first).is_empty());
    let doc = asking.session.committed_doc().clone();
    asking.tools.asks(&doc, AssertionMeasure::LeastDraft);
    let pull = |asking: &Asking| asking.tools.mould()?.pull_face().cloned();
    assert_eq!(pull(&asking), Some(first.clone()));
    assert!(asking.pick(&wall).is_empty());
    asking.tools.asks(&doc, AssertionMeasure::Clearance);
    let tool = asking.tools.assertion().expect("open");
    assert_eq!((tool.face(0), tool.face(1)), (Some(&first), None));
    assert!(asking.tools.mould().is_none());
    asking.tools.asks(&doc, AssertionMeasure::Releases);
    assert_eq!(pull(&asking), Some(first));
    let mould = asking.tools.mould().expect("it asks of a mould");
    assert_eq!(mould.faces().picks(), [wall]);
}

/// **A curved face is no pull and is a face to claim.**
#[test]
fn a_curved_face_is_claimed_and_never_the_pull() {
    let tol = Tol::witness();
    let doc = Doc::<ProfileProgram>::empty_derived("a-rod", tol);
    let round = Node::Profile(ProfileProgram {
        loops: vec![crate::common::circle_at([0.0, 0.0], 0.01).into()],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = inserted(&doc, round, tol);
    let (doc, rod) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.02),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut asking = Asking::new(AssertionMeasure::LeastDraft, tol);
    asking.session = DocSession::inline(doc, tol);
    asking.session.pump();
    let run = asking.session.evaluation().expect("landed");
    let (flat, curved): (Vec<_>, Vec<_>) = pncad::select::all_faces(run, rod)
        .into_iter()
        .map(|name| FaceSelection {
            name,
            node: rod,
            body: 0,
        })
        .partition(|face| matches!(face.name.path[..], [pncad::select::RoleSeg::Cap(_)]));
    let said = asking.pick(&curved[0]);
    assert!(
        matches!(
            &said[..],
            [ToolNotice::Assertion(AssertionEvent::Mould(
                MouldEvent::Curved(face)
            ))] if *face == curved[0]
        ),
        "{said:?}"
    );
    assert!(asking.pick(&flat[0]).is_empty());
    assert!(asking.pick(&curved[0]).is_empty(), "a face to claim");
    let claim = asking.commit(AssertionMeasure::LeastDraft, 0.02);
    assert_eq!(asking.judged(claim), Judged::Broken);
}

/// What the claim's row marks while it is selected: how many faces are lit,
/// and the ends of what is drawn.
fn drawn(session: &DocSession, claim: RecipeNodeId, tol: Tol) -> (usize, Vec<[f32; 3]>) {
    let landed = session.landed_pair().expect("landed");
    let key = viewer::pickindex::PictureKey::of(
        session.generation(),
        viewer::test_support::plate_delta(),
        viewer::world::Shown::none(),
    );
    let index = viewer::pickindex::PickIndex::build(landed.0, landed.1, key, tol);
    let failure = session.mould_failure(claim).expect("it fails");
    let (mut lit, mut edges) = (
        viewer::marks::Highlight::default(),
        viewer::marks::EdgeOverlay::default(),
    );
    viewer::marks::undercut(
        &index.expect("the scene indexes"),
        &session.display_view(),
        landed,
        &failure,
        viewer::marks::WitnessLit::Selected,
        (&mut lit, &mut edges),
    );
    let faces = [lit.selected, lit.selected_second];
    let nothing = viewer::marks::Highlight::default().selected;
    let faces = faces.iter().filter(|&&id| id != nothing).count();
    (faces, edges.selected)
}

/// A failure of `measure` is drawn where the picture draws the body: with
/// `lit` faces and `ends` ends of lines, and once the body is placed 200 mm
/// away, there and not where it was built.
fn is_drawn_where_the_body_is(measure: AssertionMeasure, lit: usize, ends: usize) {
    let tol = Tol::witness();
    let mut asking = Asking::new(measure, tol);
    let wall = asking.facing(1);
    let picks = match measure {
        AssertionMeasure::Releases => vec![wall.clone()],
        _ => vec![asking.facing(2), wall.clone()],
    };
    for face in &picks {
        assert!(asking.pick(face).is_empty());
    }
    let claim = asking.commit(measure, 0.02);
    let (faces, own) = drawn(&asking.session, claim, tol);
    assert_eq!((faces, own.len()), (lit, ends), "on the body");

    let away = crate::common::drawn::translated([0.2, 0.0, 0.0]);
    let (session, _) = crate::common::drawn::moved_copy(&asking.session, wall.node, &away, tol);
    let (faces, moved) = drawn(&session, claim, tol);
    assert_eq!((faces, moved.len()), (lit, ends), "on the copy");
    for (was, is) in own.iter().zip(&moved) {
        let off = [is[0] - was[0] - 0.2, is[1] - was[1], is[2] - was[2]];
        assert!(off.iter().all(|d| d.abs() < 1e-5), "{was:?} to {is:?}");
    }
}

/// **An undercut is its line, with both its faces lit**, on the body and on
/// its placed copy.
///
/// Red if the line is drawn in the body's own space while the picture shows
/// a copy, or if a face of it is not lit.
#[test]
fn an_undercut_is_drawn_on_the_body_and_on_its_placed_copy() {
    is_drawn_where_the_body_is(AssertionMeasure::Releases, 2, 2);
}

/// **A short face is lit, with a cross where it leans the least**, on the
/// body and on its placed copy: a dot, and three arms.
///
/// Red as [`an_undercut_is_drawn_on_the_body_and_on_its_placed_copy`] is.
#[test]
fn a_short_face_is_marked_on_the_body_and_on_its_placed_copy() {
    is_drawn_where_the_body_is(AssertionMeasure::LeastDraft, 1, 8);
}

/// **The pull of a claim already made re-picks**, in one write, and the claim
/// is asked again along it: the block releases up, is held across the notch,
/// and releases up once more. The tool opens on the pull the claim reads.
///
/// Red if the write leaves the old pull, or the old verdict stands.
#[test]
fn a_claims_pull_re_picks_and_is_asked_again() {
    use pncad::document::{DocEdit, OperandSlot, SlotId};
    let tol = Tol::witness();
    let measure = AssertionMeasure::Releases;
    let mut asking = Asking::new(measure, tol);
    let (up, across) = (asking.facing(2), asking.facing(1));
    assert!(asking.pick(&up).is_empty());
    let claim = asking.commit(measure, 0.0);
    assert_eq!(asking.judged(claim), Judged::Holds);

    let mut held = up.clone();
    for (face, judged) in [(across, Judged::Broken), (up, Judged::Holds)] {
        let doc = asking.session.committed_doc();
        let tool = viewer::combine::RepickTool::aimed(doc, claim, OperandSlot::Pull, tol)
            .expect("a claim's pull re-picks")
            .reading(doc, asking.session.evaluation());
        assert_eq!(
            tool.face(),
            Some(&held),
            "it opens on the pull that is read"
        );
        asking.tools.open_repick(tool);
        let said = asking.pick(&face);
        assert!(said.is_empty(), "{said:?}");
        let op = (asking.tools.repick().expect("the tool is open"))
            .op(asking.session.committed_doc(), asking.session.evaluation())
            .expect("a face is held");
        let out = asking.session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        assert!(
            matches!(
                &out.committed[..],
                [DocEdit::SetParam { node, slot: SlotId::Operand(OperandSlot::Pull), .. }]
                    if *node == claim
            ),
            "{:?}",
            out.committed
        );
        asking.session.pump();
        assert_eq!(asking.judged(claim), judged);
        held = face;
    }
}
