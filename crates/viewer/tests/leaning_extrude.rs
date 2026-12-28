//! **An extrude leans by its rows, and the picture shows which way**
//! (`crates/viewer/README.md`): the Extrude button makes a straight one
//! whose `slide x` and `slide y` read 0; a number typed there slides the
//! far end; and while a leaning extrude is selected the line it runs
//! along is drawn through its body, wherever the picture draws it.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use pncad::document::{
    Doc, DrawnOn, Node, Operand, ProfileProgram, RecipeNodeId, SketchAxis, SlotId,
};
use viewer::display::DisplayView;
use viewer::session::{DocSession, SessionOp};
use viewer::test_support::{inserted, len, rectangle};

/// The slide along the profile's x.
const X: SlotId = SlotId::Slide(SketchAxis::X);

/// A block 10 by 10 by 20 mm on its profile's middle, its far end slid
/// 5 mm along x: the session on it, and the extrude.
fn leaning(slide: [f64; 2]) -> (DocSession, RecipeNodeId) {
    let tol = pncad::tolerance::witness();
    let doc = Doc::<ProfileProgram>::empty_derived("leaning-extrude", tol);
    let (doc, profile) = inserted(&doc, rectangle([0.025, -0.005], 0.01, 0.01), tol);
    let (doc, block) = inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.02),
            slide: slide.map(len),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    (session, block)
}

/// The two ends of the first leg of `node`'s line: the axis it draws.
fn drawn(session: &DocSession, node: RecipeNodeId) -> Option<[[f32; 3]; 2]> {
    let index = crate::common::index_of(session, crate::common::asm::delta());
    let landed = session.landed_pair().expect("a landed run");
    let legs = viewer::marks::slant_line(&index, &DisplayView::none(), landed, node);
    Some([*legs.first()?, *legs.get(1)?])
}

/// **The line runs from the profile's middle to its slid copy's**, past
/// both, and a straight extrude and its profile draw none.
#[test]
fn a_leaning_extrudes_line_runs_through_its_two_ends() {
    let (session, block) = leaning([0.005, 0.0]);
    let [tail, tip] = drawn(&session, block).expect("the line is drawn");
    // On the line x = 30 mm + z / 4, y = 0, going up.
    for [x, y, z] in [tail, tip] {
        assert!(
            (x - (0.03 + z / 4.0)).abs() < 1e-6 && y.abs() < 1e-6,
            "{x}, {y}, {z} is on the line"
        );
    }
    assert!(tail[2] < 0.0 && tip[2] > 0.02, "{tail:?} to {tip:?}");
    let doc = session.doc();
    let profile = doc.upstream(block)[0];
    assert_eq!(drawn(&session, profile), None, "a profile leans nowhere");
    let (session, straight) = leaning([0.0, 0.0]);
    assert_eq!(drawn(&session, straight), None, "a straight extrude's");
}

/// The rectangle about (30, 7) mm, 20 mm deep and its far end 5 mm over
/// in x and −8 in y, drawn on the world or on a datum spun and slid.
fn on_a_datum(turned: bool, depth: f64) -> (Doc<ProfileProgram>, RecipeNodeId) {
    use pncad::document::{Coord, Dimension, Formula, Placed, TargetAxis, VarId};
    let tol = pncad::tolerance::witness();
    let mut doc = Doc::<ProfileProgram>::empty_derived("leaning-on-a-datum", tol);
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
        let (doc, block) = on_a_datum(turned, depth);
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
        let line = drawn(&session, block).expect("the line is drawn");
        let [tail, tip] = line.map(|p| p.map(f64::from));
        let index = crate::common::index_of(&session, crate::common::asm::delta());
        let mut points = index.body_points(shown, 0, &DisplayView::none());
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
    let (mut session, node) = leaning([0.0, 0.0]);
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

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_leaning_extrude_coverage_here,
    absent = "coverage of the rows that lean an extrude",
);

#[cfg(feature = "app")]
mod driven {
    use egui::{Key, Modifiers};
    use pncad::document::{Node, SketchAxis, SlotId, extrude_translation};
    use viewer::app::drive::Driver;

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    /// Tab on until a field reading `text` has the keyboard.
    fn tab_to(d: &mut Driver, text: &str) {
        for _ in 0..40 {
            d.key(Key::Tab, Modifiers::NONE).expect("pressed");
            if d.focused().as_deref() == Some(text) {
                return;
            }
        }
        panic!("Tab reaches `{text}`: {}", d.dump());
    }

    fn type_over(d: &mut Driver, text: &str) {
        d.type_text(text).expect("typed");
        d.key(Key::Enter, Modifiers::NONE).expect("pressed");
        d.settle().expect("settles");
    }

    /// **The rows lean the extrude the button made**: straight as it
    /// lands, both slides on their rows and reading 0, then each typed
    /// over from the keyboard.
    #[test]
    fn a_slide_typed_in_its_row_leans_the_extrude() {
        let dir = crate::common::tempdir("leaning-extrude");
        let mut d = Driver::start(dir.join("prefs.toml"), pncad::tolerance::witness())
            .expect("the app starts");
        for at in [
            "Add",
            "New profile",
            "m",
            "mm",
            "Add rectangle loop",
            "Extrude",
        ] {
            click(&mut d, at);
        }
        let by = |d: &Driver| {
            let doc = d.session().doc();
            let node = doc
                .ids()
                .into_iter()
                .rfind(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
                .expect("the extrude");
            let slides = [SketchAxis::X, SketchAxis::Y]
                .map(|axis| doc.slot(node, SlotId::Slide(axis)).expect("a slot"));
            let held = doc.node(node).expect("held");
            let by = extrude_translation(held, doc.nominal_env()).expect("it reads");
            (
                by.to_array().map(|v| (v * 1e6).round() / 1e3),
                slides.map(|slot| doc.lowers_to_constant(slot)),
            )
        };
        type_over(&mut d, "30");
        for row in ["slide x", "slide y"] {
            assert!(d.shows(row), "{row}: {}", d.dump());
        }
        assert_eq!(by(&d), ([0.0, 0.0, 30.0], [true, true]), "straight");
        tab_to(&mut d, "0 mm");
        type_over(&mut d, "12 mm");
        assert_eq!(by(&d), ([12.0, 0.0, 30.0], [false, true]), "along x");
        tab_to(&mut d, "0 mm");
        type_over(&mut d, "-4 mm");
        assert_eq!(by(&d), ([12.0, -4.0, 30.0], [false, false]), "and y");
    }
}
