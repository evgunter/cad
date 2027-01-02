//! **A profile or path that a node is built from leaves the picture, as a
//! body read as a body does** (`crates/viewer/README.md`, *What the
//! picture shows*; GQ2): drawn while nothing is built from it, left out
//! with its toggle off once every node built from it has a value, drawn
//! again by its toggle, and drawn in the stand-in mark while a node
//! built from it has none. What is not drawn is not picked.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{Doc, Node, ProfileProgram, RecipeNodeId};
use pncad::geom_core::Tol;
use viewer::display::BodyToggle;
use viewer::session::{DocSession, SessionOp};

/// A square profile and, where `depth` is given, an extrude of it that
/// deep: the document, the profile and the extrude.
fn square(
    depth: Option<f64>,
    tol: Tol,
) -> (Doc<ProfileProgram>, RecipeNodeId, Option<RecipeNodeId>) {
    let doc = Doc::empty_derived("read-profiles", tol);
    let (doc, profile) = common::inserted(&doc, common::square(0.02), tol);
    let Some(depth) = depth else {
        return (doc, profile, None);
    };
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(depth),
            slide: pncad::document::straight(),
        },
        tol,
    );
    (doc, profile, Some(extrude))
}

fn landed(doc: Doc<ProfileProgram>, tol: Tol) -> DocSession {
    let mut session = common::inline_without_door(doc, tol);
    session.pump();
    session
}

/// `node`'s row in the View pane's list.
fn row(session: &DocSession, node: RecipeNodeId) -> BodyToggle {
    *session
        .toggles()
        .body(node)
        .unwrap_or_else(|| panic!("{node:?} is listed"))
}

/// Whether the pick measures an outline of `node` in the session's
/// picture: what it draws, it picks, and nothing else.
fn picked(session: &DocSession, node: RecipeNodeId) -> bool {
    let index = common::plate_index(session);
    !index
        .drawn_outline(node, &session.display_view())
        .is_empty()
}

/// **Made, read, shown, and read by a failure**: a profile nothing reads
/// is drawn and picked; an extrude with a value takes it out of the
/// picture and the pick, its row off and not drawn by default; a show
/// draws and picks it again, as itself, and turned back off it holds
/// nothing; and an extrude that fails leaves it drawn, in the stand-in
/// mark, its row on.
///
/// *Breaks if* a read profile is drawn by default, its toggle cannot
/// bring it back, or one standing in for a failed extrude is left out
/// or drawn as a plain profile.
#[test]
fn a_profile_an_extrude_reads_leaves_the_picture_until_shown() {
    let tol = pncad::tolerance::witness();
    let (doc, profile, _) = square(None, tol);
    let made = landed(doc, tol);
    let toggle = row(&made, profile);
    assert!(toggle.on && toggle.drawn_by_default, "made: {toggle:?}");
    assert!(
        picked(&made, profile),
        "made: the profile is drawn and picked"
    );

    let (doc, profile, extrude) = square(Some(0.01), tol);
    let mut read = landed(doc, tol);
    assert!(
        !read.run_standing().lacks(extrude.expect("an extrude")),
        "the premise: the extrude has a value"
    );
    let toggle = row(&read, profile);
    assert!(!toggle.on && !toggle.drawn_by_default, "read: {toggle:?}");
    assert!(
        !picked(&read, profile),
        "read: the profile is neither drawn nor picked"
    );

    let shown = read.perform(SessionOp::SetBodyOn {
        node: profile,
        on: true,
    });
    assert!(shown.refusal.is_none(), "{:?}", shown.refusal);
    assert!(row(&read, profile).on, "shown: its toggle reads on");
    assert!(picked(&read, profile), "shown: it is drawn and picked");
    assert!(
        !read.display_view().outline_stand_ins.contains_key(&profile),
        "shown: as itself, not as a stand-in"
    );
    let hidden = read.perform(SessionOp::SetBodyOn {
        node: profile,
        on: false,
    });
    assert!(hidden.refusal.is_none(), "{:?}", hidden.refusal);
    assert!(
        !row(&read, profile).on,
        "hidden again: its toggle reads off"
    );
    assert!(!picked(&read, profile), "hidden again: not drawn");

    let (doc, profile, extrude) = square(Some(0.0), tol);
    let failed = landed(doc, tol);
    assert!(
        failed.run_standing().lacks(extrude.expect("an extrude")),
        "the premise: an extrude of no distance has no value"
    );
    let toggle = row(&failed, profile);
    assert!(
        toggle.on && toggle.drawn_by_default,
        "failed reader: {toggle:?}"
    );
    assert!(
        picked(&failed, profile),
        "failed reader: the profile is drawn and picked"
    );
    assert!(
        failed
            .display_view()
            .outline_stand_ins
            .contains_key(&profile),
        "failed reader: the profile stands in for it"
    );
}

/// **A sweep takes its section and its path out of the picture**, each
/// read at a shape seat, and a datum is drawn whatever reads it.
///
/// *Breaks if* the rule reads a profile's seat and not a path's.
#[test]
fn a_sweep_leaves_out_its_section_and_its_path() {
    let tol = pncad::tolerance::witness();
    let doc = Doc::empty_derived("read-profiles-sweep", tol);
    let (doc, section) = common::inserted(&doc, common::square(0.02), tol);
    let (doc, path) = common::inserted(&doc, common::straight_path(0.05), tol);
    let (doc, sweep) = common::inserted(
        &doc,
        Node::Sweep {
            section: section.into(),
            motion: pncad::document::SweepMotion::Path {
                path: path.into(),
                heading: common::ang(0.0),
            },
        },
        tol,
    );
    let session = landed(doc, tol);
    assert!(
        !session.run_standing().lacks(sweep),
        "the premise: the sweep has a value"
    );
    for (what, node) in [("section", section), ("path", path)] {
        let toggle = row(&session, node);
        assert!(!toggle.on && !toggle.drawn_by_default, "{what}: {toggle:?}");
        assert!(!picked(&session, node), "{what}: neither drawn nor picked");
    }
}

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use eframe::egui;
    use pncad::document::{Node, RecipeNodeId};
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    /// The profile the driven document holds.
    fn the_profile(d: &Driver) -> RecipeNodeId {
        let doc = d.session().doc();
        doc.ids()
            .into_iter()
            .find(|&id| matches!(doc.node(id), Some(Node::Profile(_))))
            .expect("a profile")
    }

    /// Whether the app's pick measures an outline of `node`.
    fn picked(d: &Driver, node: RecipeNodeId) -> bool {
        let index = d.index().expect("the picture is indexed");
        !index
            .drawn_outline(node, &d.session().display_view())
            .is_empty()
    }

    /// **Through the chrome**: a rectangle drawn is in the picture; the
    /// Extrude button takes it out, and the profile's own `shown in
    /// viewport` brings it back.
    ///
    /// *Breaks if* an extruded profile's lines stay over the body, or
    /// its Properties toggle does not draw it again.
    #[test]
    fn an_extruded_profile_leaves_the_picture_and_its_toggle_brings_it_back() {
        let mut d = Driver::start(
            common::tempdir("read-profiles-driven").join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("starts");
        d.resize(egui::vec2(1400.0, 900.0));
        d.settle().expect("settles");
        d.click("Add", 0).expect("Add");
        d.click("New profile", 0).expect("New profile");
        d.settle().expect("settles");
        d.click("Add rectangle loop", 0).expect("a loop");
        d.move_to(egui::Pos2::ZERO);
        d.settle().expect("settles");
        let profile = the_profile(&d);
        assert!(
            d.session().toggles().body_on(profile),
            "made: the profile's toggle reads on"
        );

        d.click("Extrude", 0).expect("extrude");
        d.settle().expect("settles");
        assert!(
            matches!(d.session().selection(), Selection::Node(node) if *node != profile),
            "the premise: the extrude is made and selected: {}",
            d.dump()
        );
        assert!(
            !d.session().toggles().body_on(profile),
            "read: the profile's toggle reads off"
        );
        assert!(!picked(&d, profile), "read: the profile is not drawn");

        d.select(profile).expect("selects the profile");
        d.settle().expect("settles");
        if !d.shows("shown in viewport") {
            d.click("Display", 0).expect("the fold opens");
        }
        d.click("shown in viewport", 0).expect("shows it");
        d.settle().expect("settles");
        assert!(
            d.session().toggles().body_on(profile),
            "shown: the toggle reads on: {}",
            d.dump()
        );
        assert!(picked(&d, profile), "shown: the profile is drawn again");
    }
}
