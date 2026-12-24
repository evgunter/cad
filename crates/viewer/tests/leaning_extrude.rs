//! **An extrude leans by its rows, and the picture shows which way**
//! (`crates/viewer/README.md`): the Extrude button makes a straight one
//! whose `slide x` and `slide y` read 0; a number typed there slides the
//! far end; and while a leaning extrude is selected the line it runs
//! along is drawn through its body, wherever the picture draws it.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use pncad::document::{Doc, Node, ProfileProgram, RecipeNodeId};
use viewer::display::DisplayView;
use viewer::session::DocSession;
use viewer::test_support::{inserted, len, rectangle};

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

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_leaning_extrude_coverage_here,
    absent = "coverage of the rows that lean an extrude",
);

#[cfg(feature = "app")]
mod driven {
    use egui::{Key, Modifiers};
    use pncad::document::{Axis3, Node, SlotId, extrude_translation};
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
                .filter(|&id| matches!(doc.node(id), Some(Node::Extrude { .. })))
                .next_back()
                .expect("the extrude");
            let slides = [Axis3::X, Axis3::Y]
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
