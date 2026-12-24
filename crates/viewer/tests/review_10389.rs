//! **Review of the leaning extrude in the viewer**: its line stands
//! where the picture stands the body, for a profile off its origin, on a
//! frame and in a placed copy; a slide is dragged and typed as the depth
//! is.
#![allow(clippy::expect_used, clippy::panic)]

use pncad::document::{
    Doc, DrawnOn, Node, Operand, ProfileProgram, RecipeNodeId, SketchAxis, SlotId,
};
use viewer::display::DisplayView;
use viewer::session::{DocSession, SessionOp};
use viewer::test_support::{inserted, len, rectangle};

const X: SlotId = SlotId::Slide(SketchAxis::X);

/// The rectangle about (30, 7) mm, 20 mm deep and its far end 5 mm over
/// in x and −8 in y, drawn on the world or on a datum spun and slid.
fn leaning(turned: bool, depth: f64) -> (Doc<ProfileProgram>, RecipeNodeId) {
    use pncad::document::{Coord, Dimension, Formula, Placed, TargetAxis, VarId};
    let tol = pncad::tolerance::witness();
    let mut doc = Doc::<ProfileProgram>::empty_derived("review-10389", tol);
    let mut on = None;
    if turned {
        let turn = |a: f64| Formula::literal(a, Dimension::Angle).expect("an angle");
        let values = vec![
            (Coord::Spin(Some(TargetAxis::X)), turn(0.5)),
            (Coord::Spin(Some(TargetAxis::Y)), turn(-0.8)),
            (Coord::Spin(Some(TargetAxis::Z)), turn(0.0)),
            (Coord::slide(TargetAxis::X), len(0.01)),
            (Coord::slide(TargetAxis::Y), len(0.02)),
            (Coord::slide(TargetAxis::Z), len(-0.03)),
        ];
        let bundle = Placed::of(&doc, Vec::new(), values).bundle();
        let (with, datum) = inserted(&doc, Node::datum(Operand::Var(VarId::WORLD), bundle), tol);
        doc = with;
        let frame = Operand::Var(doc.output(datum, 0).expect("its frame"));
        on = Some(DrawnOn {
            frame,
            faces: Vec::new(),
        });
    }
    let Node::Profile(drawn) = rectangle([0.03, 0.007], 0.01, 0.01) else {
        panic!("a profile")
    };
    let (doc, profile) = inserted(&doc, Node::Profile(ProfileProgram { on, ..drawn }), tol);
    let slide = [len(0.005), len(-0.008)];
    inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(depth),
            slide,
        },
        tol,
    )
}

/// **The line passes through the middle of each end as drawn**, read off
/// the body's own drawn corners, pointing from the profile to the far
/// end: on the world, on a turned datum, in a placed copy, and below.
#[test]
fn the_line_runs_through_the_drawn_ends_middles() {
    let tol = pncad::tolerance::witness();
    for (what, turned, depth, copied) in [
        ("on the world", false, 0.02, false),
        ("on a datum", true, 0.02, false),
        ("below a datum", true, -0.02, false),
        ("a placed copy", false, 0.02, true),
        ("a placed copy on a datum", true, 0.02, true),
    ] {
        let (doc, block) = leaning(turned, depth);
        let (doc, shown) = if copied {
            // Turned a quarter about x, so its z runs down the world's y.
            let (doc, copy) = viewer::test_support::placed(&doc, block, tol);
            let pose = pncad::document::Frame {
                columns: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
                translation: [0.2, -0.1, 0.05],
            };
            let opts = pncad::document::EvalOptions::default();
            (
                viewer::test_support::pin(&doc, copy, &pose, &opts, tol),
                copy,
            )
        } else {
            (doc, block)
        };
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let index = crate::common::index_of(&session, crate::common::asm::delta());
        let view = DisplayView::none();
        let landed = session.landed_pair().expect("landed");
        let legs = viewer::marks::slant_line(&index, &view, landed, block);
        let [tail, tip] = [legs[0], legs[1]].map(|p| p.map(f64::from));
        let mut points = index.body_points(shown, 0, &view);
        points.sort_by(|a, b| format!("{a:?}").cmp(&format!("{b:?}")));
        points.dedup_by(|a, b| (*a - *b).norm() < 1e-9);
        let n = points.len() as f64;
        let middle = points.iter().fold([0.0; 3], |m, p| {
            [m[0] + p.x / n, m[1] + p.y / n, m[2] + p.z / n]
        });
        let along: Vec<f64> = (0..3).map(|k| tip[k] - tail[k]).collect();
        let long = along.iter().map(|d| d * d).sum::<f64>().sqrt();
        let off: Vec<f64> = (0..3).map(|k| middle[k] - tail[k]).collect();
        let t = (0..3).map(|k| off[k] * along[k]).sum::<f64>() / long;
        let apart = (0..3)
            .map(|k| (off[k] - along[k] * t / long).powi(2))
            .sum::<f64>()
            .sqrt();
        assert!(
            points.len() == 8 && apart < 1e-6,
            "{what}: {} points, {apart} off the line",
            points.len()
        );
        // The lean's own angle against the frame: |by| = depth's hypotenuse.
        let by = (0.005_f64.powi(2) + 0.008_f64.powi(2) + 0.02_f64.powi(2)).sqrt();
        assert!(long > by, "{what}: {long} past both ends of {by}");
        let farthest = points.iter().map(|p| {
            (0..3)
                .map(|k| ([p.x, p.y, p.z][k] - middle[k]) * along[k] / long)
                .sum::<f64>()
        });
        assert!(
            farthest.fold(0.0, f64::max) < long / 2.0 + 1e-6,
            "{what}: past the far end"
        );
        if !turned {
            let up = if copied { -along[1] } else { along[2] };
            assert!(
                up.signum() == depth.signum(),
                "{what}: it points to the far end"
            );
        }
    }
}

/// **A slide is dragged off a straight extrude's zero**, previewed and
/// committed as the depth's drag is, one undo step.
#[test]
fn a_slide_is_dragged_as_the_depth_is() {
    let tol = pncad::tolerance::witness();
    let doc = Doc::<ProfileProgram>::empty_derived("review-10389", tol);
    let (doc, profile) = inserted(&doc, rectangle([0.0, 0.0], 0.01, 0.01), tol);
    let slide = pncad::document::straight();
    let node = Node::Extrude {
        profile: profile.into(),
        distance: len(0.02),
        slide,
    };
    let (doc, node) = inserted(&doc, node, tol);
    let mut session = DocSession::inline(doc, tol);
    let before = session.history().len();
    let read = |doc: &Doc<ProfileProgram>| {
        pncad::document::extrude_translation(doc.node(node).expect("held"), doc.nominal_env())
            .expect("it reads")
            .to_array()
    };
    let began = session.perform(SessionOp::BeginGesture { node, slot: X });
    assert!(began.refusal.is_none(), "{:?}", began.refusal);
    for step in 1..=3 {
        let value = f64::from(step) * 0.002;
        session.perform(SessionOp::PreviewGesture {
            node,
            slot: X,
            value,
        });
        assert_eq!(read(session.doc()), [value, 0.0, 0.02]);
    }
    session.perform(SessionOp::CommitGesture { node, slot: X });
    assert_eq!(session.history().len(), before + 1, "one undo step");
    assert_eq!(read(session.committed_doc()), [0.006, 0.0, 0.02]);
    let angle = session.perform(SessionOp::SetSlotExpression {
        node,
        slot: X,
        text: "5 deg".into(),
    });
    assert!(angle.refusal.is_some(), "a slide is a length");
    let lean = session.perform(SessionOp::SetSlotExpression {
        node,
        slot: X,
        text: "20 mm * tan(45 deg)".into(),
    });
    assert!(lean.refusal.is_none(), "{:?}", lean.refusal);
    assert!((read(session.doc())[0] - 0.02).abs() < 1e-15);
}
