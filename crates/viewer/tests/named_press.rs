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
    use viewer::session::{BooleanSpec, DocSession, PatternRuleSpec, Refusal, Relation, SessionOp};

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
        driver.click("Undo", 0).expect("undone");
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

    /// `count` of `body` in a row, 20 mm apart.
    fn row_of(body: RecipeNodeId, count: i64) -> SessionOp {
        SessionOp::AddPattern {
            input: body.into(),
            count,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.02),
            },
        }
    }

    /// **A row of four is moved by a commit that says so**, its spacing
    /// kept: four holes. On main the commit reads "Commit boolean" and is
    /// refused `SpaceMismatch`.
    #[test]
    fn a_pattern_in_another_space_is_moved_by_a_commit_that_says_so() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, pin) = plate_and_pin("named-press-row", tol);
        let row = common::session_insert(&mut session, row_of(pin, 4));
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
    fn mated_copies(tag: &str, tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
        use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
        let (mut session, plate, pin) = plate_and_pin(tag, tol);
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
            plate,
            c1,
            c2,
        )
    }

    /// **There is no button where the press would leave something owed**:
    /// neither a commit that names the relation nor one that hides it,
    /// and the panel says `why`. The way on opens the placement's
    /// editor, which draws `editing`, and records nothing.
    fn no_button(driver: &mut Driver, why: &str, editing: &[&str]) {
        let before = doc(driver).clone();
        assert!(
            !driver
                .screen()
                .iter()
                .any(|run| run.text.contains(" and subtract") || run.text == "Commit boolean"),
            "no commit is offered: {}",
            driver.dump()
        );
        let said = driver.dump().replace('⏎', " ");
        assert!(said.contains(why), "the panel says why: {said}");
        driver
            .hover(viewer::recourse::EDIT_THE_PLACEMENT, 0)
            .expect("the way to the into row");
        assert!(
            driver
                .dump()
                .replace('⏎', " ")
                .contains("closes the boolean tool; the bodies picked here are let go"),
            "the way on says what goes: {}",
            driver.dump()
        );
        driver
            .click(viewer::recourse::EDIT_THE_PLACEMENT, 0)
            .expect("the way to the into row");
        driver.settle().expect("settles");
        assert!(
            doc(driver).bit_eq(&before),
            "nothing is recorded: {}",
            driver.dump()
        );
        // Off the pane: what a resting pointer holds in place is let go.
        driver.move_to(egui::pos2(400.0, 600.0));
        driver.settle().expect("settles");
        let editor = driver.dump();
        for run in editing {
            assert!(driver.shows(run), "{run}: {editor}");
        }
    }

    /// **A copy its own mate holds is not moved**: the panel offers its
    /// editor with the target set, held there over the rows that read
    /// the old space. On main the commit is there and is refused at the
    /// press.
    #[test]
    fn a_copy_its_own_mate_holds_offers_no_commit() {
        let tol = pncad::tolerance::witness();
        let (mut session, ..) = mated_copies("named-press-held", tol);
        let picks = ["Extrude 1", "Place 2"];
        let mut driver = tool_holding("named-press-held", &mut session, "subtract", &picks);
        no_button(
            &mut driver,
            "Place 2 has 1 constraint(s) of its own reading",
            &["into: the space of Extrude 1"],
        );
    }

    /// **A copy another copy is mated to is not moved from under it**:
    /// its editor opens on it as it stands, since a target nothing of
    /// its own holds lands at once there. On main the commit is there
    /// and is refused at the press.
    #[test]
    fn a_copy_another_copy_is_mated_to_offers_no_commit() {
        let tol = pncad::tolerance::witness();
        let (mut session, ..) = mated_copies("named-press-read", tol);
        let picks = ["Extrude 1", "Place 1"];
        let mut driver = tool_holding("named-press-read", &mut session, "subtract", &picks);
        no_button(
            &mut driver,
            "Place 2 reads Place 1 in the space it stands in",
            &["into: the space of Extrude 2"],
        );
    }

    /// **A copy a free move draws elsewhere is not moved**: the model has
    /// it where it was, so the pin would jump as the press landed.
    #[test]
    fn a_copy_drawn_elsewhere_offers_no_commit() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, pin) = plate_and_pin("named-press-free", tol);
        let copy = copied(&mut session, pin);
        let mut session = labelled(&session, &[(copy, "Place 1")]);
        let spec = BooleanSpec::Subtract {
            from: plate.into(),
            tool: vec![copy.into()],
        };
        assert!(session.combine_offer(&spec).op.is_ok(), "premise: at rest");
        for op in [
            SessionOp::BeginFreeMove { node: copy },
            SessionOp::PreviewFreeMove {
                node: copy,
                frame: common::drawn::translated([0.05, 0.0, 0.0]),
            },
            SessionOp::CommitFreeMove { node: copy },
        ] {
            let out = session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
        }
        let offer = session.combine_offer(&spec);
        let refusal = offer.op.expect_err("the copy is drawn elsewhere");
        assert!(
            matches!(&*refusal, Refusal::DrawnElsewhere { placement: Some(p), .. } if *p == copy),
            "{refusal:?}"
        );
        let before = session.committed_doc().clone();
        let named = SessionOp::AddBoolean {
            relates: vec![Relation::Move {
                placement: copy,
                into: before
                    .operand_space(&spec.operands()[0].read)
                    .expect("a space"),
            }],
            spec,
        };
        assert!(matches!(
            session.perform(named).refusal,
            Some(Refusal::DrawnElsewhere { .. })
        ));
        assert!(session.committed_doc().bit_eq(&before));
    }

    /// **Every placement a press writes is named**: a union of the
    /// plate, a copy, a row, and a bare body, each in a space of its
    /// own.
    #[test]
    fn every_placement_the_press_writes_is_named() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, pin) = plate_and_pin("named-press-many", tol);
        let copy = copied(&mut session, pin);
        let second = common::xy_box_in(&mut session, PIN);
        let row = common::session_insert(&mut session, row_of(second, 2));
        let third = common::xy_box_in(&mut session, PIN);
        let mut session = labelled(
            &session,
            &[(copy, "Place 1"), (row, "Pattern 1"), (third, "Extrude 4")],
        );
        let picks = ["Extrude 1", "Place 1", "Pattern 1", "Extrude 4"];
        let mut driver = tool_holding("named-press-many", &mut session, "union", &picks);
        let commit = "Move Place 1 and Pattern 1 and place Extrude 4 into Extrude 1's space \
                      and union";
        let shown = |driver: &Driver| {
            driver
                .screen()
                .iter()
                .find(|run| run.text.replace('\n', " ") == commit)
                .and_then(viewer::app::drive::Landed::visible)
        };
        let at = shown(&driver).unwrap_or_else(|| panic!("{commit}: {}", driver.dump()));
        let before = doc(&driver).clone();
        driver
            .click_at(
                at.center(),
                egui::PointerButton::Primary,
                egui::Modifiers::NONE,
                1,
            )
            .expect("pressed");
        let made = doc(&driver);
        for moved in [copy, row] {
            assert_eq!(made.node_space(moved), before.node_space(plate));
        }
        assert_eq!(
            made.placements().len(),
            before.placements().len() + 1,
            "one body is placed"
        );
    }

    /// **"Each member" names what it writes too**: a row picked in the
    /// graph as the body kept, and a plate in another space to remove.
    #[test]
    fn each_member_names_the_placement_it_writes() {
        let tol = pncad::tolerance::witness();
        let (mut session, _, pin) = plate_and_pin("named-press-each", tol);
        let row = common::session_insert(&mut session, row_of(pin, 2));
        let mut session = labelled(&session, &[(row, "Pattern 1")]);
        let picks = ["Pattern 1", "Extrude 1"];
        let driver = tool_holding("named-press-each", &mut session, "subtract", &picks);
        let said = driver.dump().replace('⏎', " ");
        assert!(
            said.contains("Each member: Place Extrude 1 into Extrude 2's space and subtract"),
            "{said}"
        );
        assert!(!driver.shows("Commit boolean"), "{said}");
    }
}
