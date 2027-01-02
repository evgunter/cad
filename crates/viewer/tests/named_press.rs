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
    use viewer::app::drive::{DriveError, Driver};
    use viewer::placement::PlacementEditor;
    use viewer::session::{BooleanSpec, DocSession, PatternRuleSpec, Refusal, Relation, SessionOp};
    use viewer::tools::{ToolKind, Tools, Way};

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
        let mut driver = holding(tag, session, "Boolean tool…", &[]);
        driver.click(operation, 0).expect("the operation");
        for pick in picks {
            driver.click(pick, 0).expect("the node's graph box");
        }
        driver
    }

    /// The app with the session's document opened from a file and the
    /// Combine menu's `tool` open, holding `picks`, each clicked in the
    /// graph.
    fn holding(tag: &str, session: &mut DocSession, tool: &str, picks: &[&str]) -> Driver {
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
        driver.click(tool, 0).expect("the tool opens");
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
            "Place Extrude 2 into the space of Extrude 1 and subtract",
            plate,
            1.0,
        );
    }

    /// **`commit` is greyed, and says `why`** on its hover and in the panel,
    /// in the same words.
    fn greyed(driver: &mut Driver, commit: &str, why: &str) {
        let before = doc(driver).clone();
        let hover = match driver.click(commit, 0) {
            Err(DriveError::Disabled { why, .. }) => why.replace('⏎', " "),
            other => panic!("{commit}: {other:?}: {}", driver.dump()),
        };
        assert!(hover.contains(why), "its hover says {why}: {hover}");
        driver.move_to(egui::pos2(400.0, 600.0));
        driver.settle().expect("settles");
        let panel = driver.dump().replace('⏎', " ");
        assert!(panel.contains(why), "the panel says {why}: {panel}");
        assert!(doc(driver).bit_eq(&before), "nothing is recorded");
    }

    /// **A combine in one space that would read itself has a greyed
    /// commit**: a body the product's `⊔` lists, united with a row built
    /// from that `⊔`. The panel says why at the pick, of the bodies picked,
    /// and of no edit, since none was made.
    ///
    /// *Breaks if* a combine of operands in one space is offered unjudged.
    #[test]
    fn a_union_with_what_is_built_from_its_list_is_greyed() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, pin) = plate_and_pin("named-press-cycle", tol);
        for node in [plate, pin] {
            let out = session.perform(SessionOp::AddToProduct { node, body: None });
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            session.pump();
        }
        let shown = common::copy_of(session.committed_doc(), plate);
        let whole = common::product_assemble(&session);
        let fused = SessionOp::AddFusedPattern {
            input: whole.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::Z),
                spacing: common::len(0.5),
            },
        };
        let built = common::session_insert(&mut session, fused);
        let names = [(shown, "Shown 1"), (whole, "Whole 1"), (built, "Built 1")];
        let mut session = labelled(&session, &names);
        let mut driver = tool_holding(
            "named-press-cycle",
            &mut session,
            "union",
            &["Shown 1", "Built 1"],
        );
        greyed(
            &mut driver,
            "Commit boolean",
            "Shown 1 is in Whole 1, where the result would take its place, so it cannot be \
             combined with Built 1, which is built from Whole 1",
        );
        let said = driver.dump();
        assert!(!said.contains("edit was refused"), "{said}");
    }

    /// **Every other tool of the menu has a live commit only where its
    /// press lands**: with a pick the door refuses the commit is greyed
    /// and says why; with one that it takes, it lands.
    ///
    /// *Breaks if* a tool's commit is drawn unjudged.
    #[test]
    fn a_tool_of_the_menu_has_a_live_commit_only_where_it_lands() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, pin) = plate_and_pin("menu-offers", tol);
        let space = |session: &DocSession, of| session.committed_doc().node_space(of);
        let mut datum = |of| {
            let space = space(&session, of).expect("a body's space");
            common::session_insert(&mut session, SessionOp::AddDatum { space, seat: None })
        };
        let (near, far) = (datum(plate), datum(pin));
        let row = common::session_insert(&mut session, row_of(pin, 2));
        let mut session = labelled(
            &session,
            &[(near, "Near 1"), (far, "Far 1"), (row, "Pattern 1")],
        );
        let apart = "only a placement relates two spaces";
        let none = "no patterned body picked yet";
        type Case<'a> = (&'a str, &'a str, &'a [&'a str], &'a str, &'a [&'a str]);
        let cases: [Case<'_>; 5] = [
            (
                "Split tool…",
                "Commit split",
                &["Extrude 1", "Far 1"],
                apart,
                &["Extrude 1", "Near 1"],
            ),
            (
                "Mirror tool…",
                "Commit mirror",
                &["Extrude 1", "Far 1"],
                apart,
                &["Extrude 1", "Near 1"],
            ),
            ("Pattern tool…", "Commit pattern", &[], none, &["Extrude 1"]),
            // A pattern is a body to repeat, all of it.
            ("Pattern tool…", "Commit pattern", &[], none, &["Pattern 1"]),
            (
                "Projection tool…",
                "Commit projection",
                &["Extrude 1"],
                "is not a pattern in this document; pick a pattern",
                &["Pattern 1"],
            ),
        ];
        for (tool, commit, refused, why, taken) in cases {
            let mut driver = holding("menu-offers", &mut session, tool, refused);
            greyed(&mut driver, commit, why);
            let mut driver = holding("menu-offers", &mut session, tool, taken);
            let states = driver.session().history().len();
            driver
                .click(commit, 0)
                .unwrap_or_else(|error| panic!("{tool} over {taken:?}: {error}"));
            assert_eq!(driver.session().history().len(), states + 1, "{tool} lands");
        }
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
        let commit = "Move Pattern 1 into the space of Extrude 1 and subtract";
        one_press(&mut driver, commit, plate, 4.0);
    }

    /// **An empty result says why at the press**: a row of separate pins
    /// intersected whole leaves nothing, and the panel, on what the press
    /// made, says so with nothing more clicked.
    #[test]
    fn an_empty_result_says_why_on_screen_after_the_press() {
        let tol = pncad::tolerance::witness();
        let (mut session, _, pin) = plate_and_pin("named-press-empty", tol);
        let row = common::session_insert(&mut session, row_of(pin, 4));
        let mut session = labelled(&session, &[(row, "Pattern 1")]);
        let mut driver = tool_holding(
            "named-press-empty",
            &mut session,
            "intersect",
            &["Extrude 1", "Pattern 1"],
        );
        let said = |driver: &Driver| {
            driver
                .dump()
                .replace('⏎', " ")
                .contains("empty: its operands share no material")
        };
        assert!(!said(&driver), "premise: nothing is made yet");
        driver
            .click(
                "Move Pattern 1 into the space of Extrude 1 and intersect",
                0,
            )
            .expect("pressed");
        driver.settle().expect("settles");
        assert!(said(&driver), "{}", driver.dump());
    }

    /// `body` Placed in its own space, called `label`.
    fn copied(session: &mut DocSession, body: RecipeNodeId) -> RecipeNodeId {
        copied_as(session, body, "bracket")
    }

    /// [`copied`], the body's source named `name`.
    fn copied_as(session: &mut DocSession, body: RecipeNodeId, name: &'static str) -> RecipeNodeId {
        let op = common::place_named(session.committed_doc(), body, name);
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
        let commit = "Move Place 1 into the space of Extrude 1 and subtract";
        one_press(&mut driver, commit, plate, 1.0);
    }

    /// Two copies of `body` in its own space, the second resting on the
    /// first's top cap, so held there by its own mate.
    fn rested(
        session: &mut DocSession,
        body: RecipeNodeId,
        name: &'static str,
    ) -> (RecipeNodeId, RecipeNodeId) {
        use pncad::prelude::{CapEnd, EntityKind, StableName};
        let (c1, c2) = (
            copied_as(session, body, name),
            copied_as(session, body, name),
        );
        let cap = |end| StableName {
            kind: EntityKind::Face,
            node: body,
            path: vec![editor_core::test_support::cap_role(
                session.committed_doc(),
                body,
                end,
                geom_core::Tol::witness(),
            )],
        };
        common::commit_mate(
            session,
            SessionOp::AddMate {
                placement: c2,
                mate: Box::new(crate::fixture::rest(
                    Operand::select(Operand::Node(body), vec![cap(CapEnd::Start)]),
                    Operand::select(Operand::Node(c1), vec![cap(CapEnd::End)]),
                )),
                values: Vec::new(),
            },
        );
        (c1, c2)
    }

    /// Two copies of the pin, the second held on the first, called
    /// `Place 1` and `Place 2`, and two of the plate the same, `Place 3`
    /// and `Place 4`: `Place 4` and `Place 2` can neither be brought to
    /// the other. Answers the plate and `Place 2`.
    fn mated_copies(tag: &str, tol: Tol) -> (DocSession, RecipeNodeId, RecipeNodeId) {
        let (mut session, plate, pin) = plate_and_pin(tag, tol);
        let (c1, c2) = rested(&mut session, pin, "pin");
        let (c3, c4) = rested(&mut session, plate, "plate");
        let labels = [
            (c1, "Place 1"),
            (c2, "Place 2"),
            (c3, "Place 3"),
            (c4, "Place 4"),
        ];
        (labelled(&session, &labels), plate, c2)
    }

    /// **A copy held where it is has the other operand brought to it**,
    /// by a commit that says so.
    #[test]
    fn a_held_copy_has_the_plate_brought_to_it() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, held) = mated_copies("named-press-brought", tol);
        let spec = BooleanSpec::Subtract {
            from: plate.into(),
            tool: vec![held.into()],
        };
        let offer = session.combine_offer(&spec);
        assert_eq!(
            offer.commit.as_deref(),
            Some("Place Extrude 1 into the space of Extrude 2 and subtract")
        );
        let there = session.committed_doc().node_space(held);
        let out = session.perform(offer.op.expect("it lands"));
        let doc = session.committed_doc();
        assert_eq!(doc.node_space(held), there, "the copy is not moved");
        assert_eq!(doc.node_space(out.made.expect("the cut")), there);
    }

    /// **`commit` is greyed where the press would leave something owed**,
    /// and the panel says `why`. The way on opens the placement's
    /// editor, which draws `editing`, and records nothing.
    fn held_back(driver: &mut Driver, commit: &str, why: &str, editing: &[&str]) {
        let before = doc(driver).clone();
        greyed(driver, commit, why);
        driver
            .hover(viewer::recourse::EDIT_THE_PLACEMENT, 0)
            .expect("the way to the into row");
        assert!(
            driver
                .dump()
                .replace('⏎', " ")
                .contains("the boolean tool comes back with its picks when it closes"),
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
        // The editor closed, the tool is back as it was left.
        driver.click("Close", 0).expect("the editor closes");
        driver.settle().expect("settles");
        let back = driver.dump().replace('⏎', " ");
        assert!(back.contains(why), "the picks are held still: {back}");
        assert!(back.contains("Clear picks"), "in the boolean tool: {back}");
    }

    /// Where `text` is painted.
    fn stands(driver: &Driver, text: &str) -> egui::Rect {
        driver
            .screen()
            .iter()
            .find(|run| run.text == text)
            .and_then(viewer::app::drive::Landed::visible)
            .unwrap_or_else(|| panic!("{text}: {}", driver.dump()))
    }

    /// **The closing row keeps its place under a greyed commit**: the
    /// commit, `Clear picks` and `Cancel` stand where they do where the
    /// same press lands. The panel says the operands are in two
    /// spaces either way, and only the button's says what it does.
    #[test]
    fn the_closing_row_stands_where_it_did_under_a_greyed_commit() {
        let tol = pncad::tolerance::witness();
        let picks = ["Place 4", "Place 2"];
        let (mut free, plate, pin) = plate_and_pin("named-press-row-free", tol);
        let (kept, tool) = (copied_as(&mut free, plate, "plate"), copied(&mut free, pin));
        let mut free = labelled(&free, &[(kept, "Place 4"), (tool, "Place 2")]);
        let offered = tool_holding("named-press-row-free", &mut free, "subtract", &picks);
        let (mut held, ..) = mated_copies("named-press-row-held", tol);
        let mut withheld = tool_holding("named-press-row-held", &mut held, "subtract", &picks);
        let commit = "Move Place 2 into the space of Extrude 1 and subtract";
        greyed(&mut withheld, commit, "of its own reading");
        for still in [commit, "Clear picks", "Cancel"] {
            assert_eq!(stands(&offered, still), stands(&withheld, still), "{still}");
        }
        let two = "Place 4 and Place 2 are in two spaces";
        let relates = "; this relates them as they are drawn now";
        let said = |driver: &Driver| driver.dump().replace('⏎', " ");
        assert!(
            said(&offered).contains(&format!("{two}{relates}")),
            "{}",
            said(&offered)
        );
        assert!(said(&withheld).contains(two), "{}", said(&withheld));
        assert!(!said(&withheld).contains(relates), "{}", said(&withheld));
    }

    /// **The label typed comes back with the picks.**
    #[test]
    fn the_label_typed_survives_the_placement_editor() {
        let tol = pncad::tolerance::witness();
        let (mut session, ..) = mated_copies("named-press-label", tol);
        let picks = ["Place 4", "Place 2"];
        let mut driver = tool_holding("named-press-label", &mut session, "subtract", &picks);
        driver.click("Subtract 1", 0).expect("the label field");
        driver.type_text(" bored").expect("typed");
        let typed = |driver: &Driver| driver.dump().contains(" bored");
        assert!(typed(&driver), "premise: {}", driver.dump());
        driver
            .click(viewer::recourse::EDIT_THE_PLACEMENT, 0)
            .expect("the editor");
        driver.settle().expect("settles");
        assert!(!typed(&driver), "the editor stands in its place");
        driver.click("Close", 0).expect("closed");
        driver.settle().expect("settles");
        assert!(typed(&driver), "{}", driver.dump());
    }

    /// A boolean tool holding the plate and the held copy, waiting behind
    /// the placement editor on that copy.
    fn waiting(doc: &Doc<ProfileProgram>, picks: [RecipeNodeId; 2]) -> Tools {
        let mut tools = Tools::new();
        tools.open(ToolKind::Boolean);
        for pick in picks {
            tools.boolean_mut().expect("open").pick(doc, pick);
        }
        let news = tools.edit_in_the_way(|tools| {
            tools.open_placement_or_news(PlacementEditor::edit(doc, picks[1]))
        });
        assert!(news.is_none() && tools.placement().is_some(), "premise");
        tools
    }

    /// The waiting tool's picks, as they are said.
    const WAITING: &str = "boolean tool: member 1 (Extrude 1) and member 2 (Place 2)";

    /// What was let go of, as the line says it.
    fn dropped(tools: &mut Tools) -> Vec<String> {
        let dropped = tools.take_dropped(None);
        dropped.iter().map(ToString::to_string).collect()
    }

    /// **The tool waits behind every placement editor, and nothing
    /// else**: one opened from another closes onto it with its picks, and
    /// another tool or document lets them go, said by name.
    #[test]
    fn a_waiting_boolean_tool_comes_back_or_is_said() {
        let tol = pncad::tolerance::witness();
        let (session, plate, held) = mated_copies("named-press-waits", tol);
        let doc = session.committed_doc();
        let other = doc.placements()[0];
        assert_ne!(other, held, "premise: another placement");
        let waiting = || waiting(doc, [plate, held]);
        for next in [held, other] {
            let mut tools = waiting();
            let _ = tools.open_placement_or_news(PlacementEditor::edit(doc, next));
            assert_eq!(tools.open_kind(), Some(ToolKind::Place));
            tools.close();
            assert_eq!(tools.boolean().expect("back").picks(), [plate, held]);
            assert_eq!(dropped(&mut tools), [""; 0], "nothing is lost");
        }
        type Door<'a> = (&'a str, &'a dyn Fn(&mut Tools));
        let doors: [Door; 3] = [
            ("another tool was opened", &|tools| {
                tools.open(ToolKind::Shell)
            }),
            ("another document took this one's place", &|tools| {
                tools.document_replaced()
            }),
            ("the tool was closed", &|tools| tools.leave()),
        ];
        for (why, leave) in doors {
            let mut tools = waiting();
            leave(&mut tools);
            tools.close();
            assert!(tools.boolean().is_none(), "it is gone");
            assert_eq!(
                dropped(&mut tools),
                [format!("{WAITING} were discarded — {why}")]
            );
        }
    }

    /// **What each way out says beforehand is what it then lets go of**:
    /// the editor's changes whichever way, the waiting picks only where
    /// the tool does not wait on or come back.
    #[test]
    fn a_way_out_says_the_waiting_picks_only_where_they_go() {
        let tol = pncad::tolerance::witness();
        let (session, plate, held) = mated_copies("named-press-ways", tol);
        let doc = session.committed_doc();
        for changed in [false, true] {
            for (way, picks_go) in [
                (Way::Close, false),
                (Way::Open(ToolKind::Boolean), false),
                (Way::Open(ToolKind::Place), false),
                (Way::Open(ToolKind::Shell), true),
                (Way::Leave, true),
            ] {
                let mut tools = waiting(doc, [plate, held]);
                if changed {
                    let editor = tools.placement_mut().expect("open");
                    editor.strike(0, true);
                }
                let before: Vec<String> = tools
                    .leaving_loses(way, None)
                    .iter()
                    .map(ToString::to_string)
                    .collect();
                match way {
                    Way::Close => tools.close(),
                    Way::Open(kind) => tools.open(kind),
                    Way::Leave => tools.leave(),
                }
                let after = dropped(&mut tools);
                let at = format!("{way:?}, changed: {changed}: {before:?}, {after:?}");
                assert_eq!(before.len(), after.len(), "{at}");
                for (before, after) in before.iter().zip(&after) {
                    assert!(after.starts_with(before.as_str()), "{at}");
                }
                assert_eq!(
                    before.len(),
                    usize::from(changed) + usize::from(picks_go),
                    "{at}"
                );
                assert_eq!(before.iter().any(|said| said == WAITING), picks_go, "{at}");
            }
        }
    }

    /// **The hovers say it, and the pane shows the editor alone**: Close
    /// gives the picks back and names none, another tool's entry names
    /// them.
    #[test]
    fn the_waiting_picks_are_named_where_a_press_drops_them() {
        let tol = pncad::tolerance::witness();
        let (mut session, ..) = mated_copies("named-press-hovers", tol);
        let picks = ["Place 4", "Place 2"];
        let mut driver = tool_holding("named-press-hovers", &mut session, "subtract", &picks);
        driver
            .click(viewer::recourse::EDIT_THE_PLACEMENT, 0)
            .expect("the editor");
        driver.settle().expect("settles");
        assert!(
            !driver.shows("Clear picks"),
            "the editor alone: {}",
            driver.dump()
        );
        let warns = |driver: &mut Driver, over: &str| {
            driver.hover(over, 0).expect("drawn");
            let said = driver.dump().replace('⏎', " ");
            let changes = "Place 2: the changes pending in the placement editor will be discarded";
            assert!(said.contains(changes), "the held target: {said}");
            said.contains("(Place 2) will be discarded")
        };
        assert!(!warns(&mut driver, "Close"), "{}", driver.dump());
        driver.click("Combine", 0).expect("the menu");
        driver.settle().expect("settles");
        for (entry, goes) in [(ToolKind::Boolean, false), (ToolKind::Split, true)] {
            assert_eq!(
                warns(&mut driver, &entry.button()),
                goes,
                "{entry:?}: {}",
                driver.dump()
            );
        }
        driver
            .click(&ToolKind::Split.button(), 0)
            .expect("another tool");
        driver.settle().expect("settles");
        let said = driver.dump().replace('⏎', " ");
        assert!(
            said.contains("Place 2) were discarded — another tool was opened"),
            "{said}"
        );
    }

    /// **A commit made while the tool waits brings it back too**, and
    /// nothing is let go of.
    #[test]
    fn a_commit_brings_the_waiting_boolean_tool_back() {
        let tol = pncad::tolerance::witness();
        let (session, plate, held) = mated_copies("named-press-committed", tol);
        let mut tools = waiting(session.committed_doc(), [plate, held]);
        tools.committed();
        assert_eq!(tools.boolean().expect("back").picks(), [plate, held]);
        assert_eq!(dropped(&mut tools), [""; 0], "nothing is lost");
    }

    /// **A pick whose body goes while the placement is edited is left
    /// out, and that is said**; the operation and the other picks come
    /// back.
    #[test]
    fn a_pick_lost_behind_the_placement_editor_is_said() {
        let tol = pncad::tolerance::witness();
        let (mut session, plate, held) = mated_copies("named-press-lost", tol);
        let gone = common::xy_box_in(&mut session, PIN);
        let doc = session.committed_doc().clone();
        let mut tools = Tools::new();
        tools.open(ToolKind::Boolean);
        let tool = tools.boolean_mut().expect("open");
        tool.set_operation(pncad::topo::BooleanOp::Subtract);
        for pick in [plate, held, gone] {
            tool.pick(&doc, pick);
        }
        let news = tools.edit_in_the_way(|tools| {
            tools.open_placement_or_news(viewer::placement::PlacementEditor::edit(&doc, held))
        });
        assert!(news.is_none() && tools.placement().is_some());
        let out = session.perform(SessionOp::DeleteNode { node: gone });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        let said = tools.reconcile(session.committed_doc(), None);
        assert_eq!(said.len(), 1, "the lost pick is said: {said:?}");
        tools.close();
        let back = tools.boolean().expect("the boolean tool is back");
        assert_eq!(back.operation(), pncad::topo::BooleanOp::Subtract);
        assert_eq!(back.picks(), [plate, held]);
        tools.close();
        assert_eq!(tools.open_kind(), None, "its own Cancel closes it");
    }

    /// **A copy its own mate holds is not moved**: the panel offers its
    /// editor with the target set, held there over the rows that read
    /// the old space. On main the commit is there and is refused at the
    /// press.
    #[test]
    fn a_copy_its_own_mate_holds_offers_no_commit() {
        let tol = pncad::tolerance::witness();
        let (mut session, ..) = mated_copies("named-press-held", tol);
        let picks = ["Place 4", "Place 2"];
        let mut driver = tool_holding("named-press-held", &mut session, "subtract", &picks);
        held_back(
            &mut driver,
            "Move Place 2 into the space of Extrude 1 and subtract",
            "Place 2 has 1 constraint of its own reading",
            &["into: the space of Extrude 1, not the world"],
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
        let picks = ["Place 4", "Place 1"];
        let mut driver = tool_holding("named-press-read", &mut session, "subtract", &picks);
        held_back(
            &mut driver,
            "Move Place 1 into the space of Extrude 1 and subtract",
            "Place 2 reads Place 1 in the space it stands in",
            &["into: the space of Extrude 2, not the world"],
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
                frame: common::drawn::translated([0.05, 0.0, 0.0]).into(),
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
        let commit = "Move Place 1 and Pattern 1 and place Extrude 4 into the space of Extrude 1 \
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
            said.contains("Each member: Place Extrude 1 into the space of Extrude 2 and subtract"),
            "{said}"
        );
        assert!(!driver.shows("Commit boolean"), "{said}");
    }
}
