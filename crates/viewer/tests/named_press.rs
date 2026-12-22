//! **A combine writes a placement only by a press whose control names
//! it** (`crates/viewer/README.md`, the placement section; Ev, PR 9153),
//! driven through the app: a plate and a pin from two free profiles, so
//! in two spaces. The Boolean tool's commit names what it will place or
//! move, one press does it and one undo takes it back, and where the
//! press would leave something owed there is no such button.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_named_press_coverage_here,
    absent = "coverage of the Boolean tool's named commit",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use pncad::document::{Doc, DocEdit, Node, Operand, ProfileProgram, RecipeNodeId};
    use pncad::geom_core::Tol;
    use viewer::app::drive::Driver;
    use viewer::session::{DocSession, PatternRuleSpec, SessionOp};

    /// The plate: 160 × 40 × 10 mm.
    const PLATE: [f64; 3] = [0.16, 0.04, 0.01];
    /// The pin: 10 × 10 × 30 mm, on the plane the plate starts on.
    const PIN: [f64; 3] = [0.01, 0.01, 0.03];
    const PLATE_VOLUME: f64 = 0.16 * 0.04 * 0.01;
    /// What one pin takes out of the plate.
    const HOLE: f64 = 0.01 * 0.01 * 0.01;

    /// The plate and the pin, each in its own space, called `Extrude 1`
    /// and `Extrude 2`.
    fn plate_and_pin(tag: &str, tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
        let mut session = common::inline_without_door(Doc::empty_derived(tag, tol), tol);
        let plate = common::xy_box_in(&mut session, PLATE);
        let pin = common::xy_box_in(&mut session, PIN);
        let session = labelled(&session, &[(plate, "Extrude 1"), (pin, "Extrude 2")]);
        let doc = session.committed_doc();
        assert_ne!(
            doc.node_space(plate),
            doc.node_space(pin),
            "premise: two free profiles, two spaces"
        );
        (session, plate, pin)
    }

    /// The document with each node given its label.
    fn labelled(session: &DocSession, labels: &[(RecipeNodeId, &str)]) -> DocSession {
        let tol = session.tol();
        let mut doc = session.committed_doc().clone();
        for (node, label) in labels {
            doc = doc
                .apply(
                    &DocEdit::SetLabel {
                        node: *node,
                        label: Some(pncad::document::Label::new(*label).expect("a label")),
                    },
                    tol,
                )
                .expect("labelled")
                .doc;
        }
        let mut session = common::inline_without_door(doc, tol);
        session.pump();
        session
    }

    /// The app with the session's document opened from a file, the
    /// Boolean tool open on `operation` and holding `picks`, each clicked
    /// in the graph.
    fn tool_holding(
        tag: &str,
        session: &mut DocSession,
        operation: &str,
        picks: &[&str],
    ) -> Driver {
        let home = common::tempdir(tag);
        let file = home.join("holes.pncad");
        let saved = session.perform(SessionOp::Save(file.clone()));
        assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
        let mut driver =
            Driver::start(home.join("prefs.toml"), session.tol()).expect("the app starts");
        driver.resize(egui::vec2(2400.0, 1600.0));
        driver.open(&file).expect("opens");
        driver.click("Combine", 0).expect("the menu opens");
        driver.settle().expect("settles");
        driver.click("Boolean tool…", 0).expect("the tool opens");
        driver.click(operation, 0).expect("the operation");
        for pick in picks {
            driver.click(pick, 0).expect("the node's graph box");
        }
        driver
    }

    fn doc(driver: &Driver) -> &Doc<ProfileProgram> {
        driver.session().committed_doc()
    }

    /// The one subtract the document holds.
    fn subtract(doc: &Doc<ProfileProgram>) -> RecipeNodeId {
        let made: Vec<RecipeNodeId> = doc
            .ids()
            .into_iter()
            .filter(|&id| matches!(doc.node(id), Some(Node::Subtract { .. })))
            .collect();
        match made[..] {
            [one] => one,
            _ => panic!("one subtract: {made:?}"),
        }
    }

    /// The volume of `node` in the driven document.
    fn volume(driver: &Driver, node: RecipeNodeId) -> f64 {
        let tol = driver.session().tol();
        let mut session = common::inline_without_door(doc(driver).clone(), tol);
        session.pump();
        common::body_volume(&mut session, node, tol)
    }

    /// **One press writes it and one undo takes it back**: `commit` is on
    /// screen and the unnamed commit is not, pressing it adds one history
    /// state holding the subtract in the plate's space with `holes` cut,
    /// and one undo restores the document.
    fn one_press(driver: &mut Driver, commit: &str, plate: RecipeNodeId, holes: f64) {
        assert!(
            driver.shows(commit),
            "the commit names what it writes: {}",
            driver.dump()
        );
        assert!(
            !driver.shows("Commit boolean"),
            "no commit leaves the placement unsaid: {}",
            driver.dump()
        );
        let before = doc(driver).clone();
        let states = driver.session().history().len();
        driver.click(commit, 0).expect("pressed");
        assert_eq!(
            driver.session().history().len(),
            states + 1,
            "one press is one step: {}",
            driver.dump()
        );
        let made = subtract(doc(driver));
        assert_eq!(
            doc(driver).node_space(made),
            before.node_space(plate),
            "the cut is in the plate's space"
        );
        let cut = PLATE_VOLUME - volume(driver, made);
        assert!(
            (cut - holes * HOLE).abs() < 1e-12,
            "{holes} holes are cut: {cut:e}"
        );
        driver
            .key(egui::Key::Z, egui::Modifiers::COMMAND)
            .expect("undone");
        driver.settle().expect("settles");
        assert!(doc(driver).bit_eq(&before), "one undo takes both back");
    }

    /// **A body nothing places is placed by a commit that says so.** On
    /// main the commit reads "Commit boolean" and places it unsaid.
    #[test]
    fn a_lone_body_in_another_space_is_placed_by_a_commit_that_says_so() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, _) = plate_and_pin("named-press-lone", tol);
        let mut driver = tool_holding(
            "named-press-lone",
            &mut session,
            "subtract",
            &["Extrude 1", "Extrude 2"],
        );
        one_press(
            &mut driver,
            "Place Extrude 2 into Extrude 1's space and subtract",
            plate,
            1.0,
        );
    }

    /// **A row of four is moved by a commit that says so**, its spacing
    /// kept: four holes. On main the commit reads "Commit boolean" and is
    /// refused `SpaceMismatch`.
    #[test]
    fn a_pattern_in_another_space_is_moved_by_a_commit_that_says_so() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, pin) = plate_and_pin("named-press-row", tol);
        let row = common::session_insert(
            &mut session,
            SessionOp::AddPattern {
                input: pin.into(),
                count: 4,
                rule: PatternRuleSpec::Linear {
                    direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                    spacing: common::len(0.02),
                },
            },
        );
        let mut session = labelled(&session, &[(row, "Pattern 1")]);
        let mut driver = tool_holding(
            "named-press-row",
            &mut session,
            "subtract",
            &["Extrude 1", "Pattern 1"],
        );
        let commit = "Move Pattern 1 into Extrude 1's space and subtract";
        one_press(&mut driver, commit, plate, 4.0);
    }

    /// `body` Placed in its own space, called `label`.
    fn copied(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
        let op = common::place_named(session.committed_doc(), body, "bracket");
        let out = session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        session.pump();
        out.made.expect("a copy")
    }

    /// **A placed copy is moved by a commit that says so.** On main the
    /// commit reads "Commit boolean" and is refused, pointing at the
    /// copy's into row.
    #[test]
    fn a_copy_in_another_space_is_moved_by_a_commit_that_says_so() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, pin) = plate_and_pin("named-press-copy", tol);
        let copy = copied(&mut session, pin);
        let mut session = labelled(&session, &[(copy, "Place 1")]);
        let mut driver = tool_holding(
            "named-press-copy",
            &mut session,
            "subtract",
            &["Extrude 1", "Place 1"],
        );
        let commit = "Move Place 1 into Extrude 1's space and subtract";
        one_press(&mut driver, commit, plate, 1.0);
    }

    /// Two copies of the pin in its own space, the second resting on the
    /// first's top cap, called `Place 1` and `Place 2`.
    fn mated_copies(tag: &str, tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
        use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
        let (mut session, _, pin) = plate_and_pin(tag, tol);
        let (c1, c2) = (copied(&mut session, pin), copied(&mut session, pin));
        let cap = |end| StableName {
            kind: EntityKind::Face,
            node: pin,
            path: vec![RoleSeg::Cap(end)],
        };
        common::commit_mate(
            &mut session,
            SessionOp::AddMate {
                placement: c2,
                mate: Box::new(crate::fixture::rest(
                    Operand::select(Operand::Node(pin), vec![cap(CapEnd::Start)]),
                    Operand::select(Operand::Node(c1), vec![cap(CapEnd::End)]),
                )),
                values: Vec::new(),
            },
        );
        (
            labelled(&session, &[(c1, "Place 1"), (c2, "Place 2")]),
            c1,
            c2,
        )
    }

    /// **There is no button where the press would leave something owed**:
    /// neither a commit that names the move nor one that hides it, and
    /// the panel names `copy` and opens its placement editor with the
    /// target set. Nothing is recorded.
    fn no_button(driver: &mut Driver, copy: (RecipeNodeId, &str)) {
        let before = doc(driver).clone();
        assert!(
            !driver
                .screen()
                .iter()
                .any(|run| run.text.starts_with("Move ") || run.text == "Commit boolean"),
            "no commit is offered: {}",
            driver.dump()
        );
        let said = driver.dump();
        assert!(
            said.contains(&format!("{} has", copy.1)) || said.contains("reads"),
            "the panel says what is in the way: {said}"
        );
        driver
            .click(viewer::recourse::EDIT_THE_PLACEMENT, 0)
            .expect("the way to the into row");
        driver.settle().expect("settles");
        assert!(doc(driver).bit_eq(&before), "nothing is recorded");
    }

    /// **A copy its own mate holds is not moved.** On main the commit
    /// is there and is refused at the press.
    #[test]
    fn a_copy_its_own_mate_holds_offers_no_commit() {
        let tol = pncad::tolerance::witness();
        let (mut session, _, c2) = mated_copies("named-press-held", tol);
        let mut driver = tool_holding(
            "named-press-held",
            &mut session,
            "subtract",
            &["Extrude 1", "Place 2"],
        );
        no_button(&mut driver, (c2, "Place 2"));
    }

    /// **A copy another copy is mated to is not moved from under it.**
    #[test]
    fn a_copy_another_copy_is_mated_to_offers_no_commit() {
        let tol = pncad::tolerance::witness();
        let (mut session, c1, _) = mated_copies("named-press-read", tol);
        let mut driver = tool_holding(
            "named-press-read",
            &mut session,
            "subtract",
            &["Extrude 1", "Place 1"],
        );
        no_button(&mut driver, (c1, "Place 1"));
    }
}
