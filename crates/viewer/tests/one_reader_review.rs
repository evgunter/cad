//! **One click feeds one tool, and what is typed or held is kept or
//! said**: every pair of tools, driven by their menu entries, and the
//! number the chrome focuses for the person.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_one_reader_review_here,
    absent = "coverage of the tools' one reader",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    fn started(label: &str, doc: pncad::document::Doc<pncad::document::ProfileProgram>) -> Driver {
        let tol = pncad::tolerance::witness();
        let mut d = Driver::start_on(common::tempdir(label).join("prefs.toml"), tol, Some(doc))
            .expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        d
    }

    fn plate(label: &str) -> Driver {
        let (doc, _) =
            viewer::scene::plate_with_hole(pncad::tolerance::witness()).expect("the plate authors");
        started(label, doc)
    }

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|why| panic!("{label:?} clicked: {why}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn pick(d: &mut Driver, at: egui::Pos2) {
        d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    fn two_blocks(label: &str) -> (Driver, [egui::Pos2; 2]) {
        let (doc, _, _) = viewer::test_support::two_blocks_apart(pncad::tolerance::witness());
        let mut d = started(label, doc);
        let mut found: Vec<(pncad::document::RecipeNodeId, egui::Pos2)> = Vec::new();
        for i in 2..18 {
            let at = d.in_viewport(i as f32 / 20.0, 0.5).expect("the viewport");
            pick(&mut d, at);
            if let Selection::Face(face) = d.session().selection()
                && found.iter().all(|(body, _)| *body != face.node)
            {
                found.push((face.node, at));
            }
        }
        let [left, right] = found[..] else {
            panic!("the premise: both blocks are clicked: {found:?}")
        };
        (d, [left.1, right.1])
    }

    /// Every tool with a menu entry: its menu, its entry, and the words
    /// only its open panel paints.
    const TOOLS: [(&str, &str, &str); 11] = [
        ("Add", "New profile on a face…", "New profile on a face"),
        ("Add", "Loft tool…", "Commit loft"),
        ("Combine", "Boolean tool…", "Commit boolean"),
        ("Combine", "Split tool…", "Commit split"),
        ("Combine", "Pattern tool…", "Commit pattern"),
        ("Combine", "Projection tool…", "Commit projection"),
        ("Combine", "Mirror tool…", "Commit mirror"),
        ("Reshape", "Blend tool…", "Commit blend"),
        ("Reshape", "Shell tool…", "Commit shell"),
        ("Require", "Assertion tool…", "Commit assertion"),
        ("Assemble", "Place…", "Close"),
    ];

    /// **Every ordered pair of tools: the second opened is the only one
    /// open**, and a face clicked then leaves it the only one.
    #[test]
    fn every_pair_of_tools_leaves_one_open() {
        let mut d = plate("one-reader-review-pairs");
        let at = d.in_viewport(0.35, 0.5).expect("the viewport");
        let open = |d: &Driver| -> Vec<&str> {
            TOOLS
                .iter()
                .filter(|(_, _, mark)| d.shows(mark))
                .map(|(_, entry, _)| *entry)
                .collect()
        };
        for (menu_a, a, _) in TOOLS {
            for (menu_b, b, _) in TOOLS {
                if a == b {
                    continue;
                }
                click(&mut d, menu_a);
                click(&mut d, a);
                assert_eq!(open(&d), [a], "{a} opened: {}", d.dump());
                click(&mut d, menu_b);
                click(&mut d, b);
                assert_eq!(open(&d), [b], "{b} opened over {a}: {}", d.dump());
                // A pick on the Place tool places a copy: not for a sweep.
                if b != "Place…" {
                    pick(&mut d, at);
                    assert_eq!(open(&d), [b], "a face clicked under {b} after {a}");
                }
            }
        }
    }

    /// The plate with a rectangle extruded, its distance holding the
    /// keyboard.
    fn a_distance_focused(label: &str) -> (Driver, pncad::document::RecipeNodeId) {
        let mut d = plate(label);
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        d.click("Extrude", 1).expect("the profile's button");
        d.settle().expect("settles");
        let Selection::Node(extrude) = *d.session().selection() else {
            panic!("the extrude is selected: {:?}", d.session().selection())
        };
        (d, extrude)
    }

    fn distance(d: &Driver, extrude: pncad::document::RecipeNodeId) -> Option<f64> {
        viewer::props::slot_literal(
            d.session().doc(),
            extrude,
            pncad::document::SlotId::Distance,
        )
        .ok()
    }

    fn enter(d: &mut Driver) {
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        d.settle().expect("settles");
    }

    /// The frame the Extrude button is pressed on, and no more.
    fn press_extrude(d: &mut Driver) {
        let at = d.find("Extrude", 1).expect("the profile's button");
        d.move_to(at);
        let press = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        d.step(vec![press(true), press(false)]);
    }

    /// **A number typed before the focused field's first frame is
    /// kept**: the evaluation the creation starts makes that frame slow,
    /// and what is typed meanwhile arrives with it. `after` is how many
    /// frames pass between the click and the typing.
    fn typed_on_frame(after: usize) -> Option<f64> {
        let mut d = plate(&format!("one-reader-review-slow-{after}"));
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        press_extrude(&mut d);
        for _ in 0..after {
            d.step(Vec::new());
        }
        d.step(vec![egui::Event::Text("7 mm".to_owned())]);
        enter(&mut d);
        let Selection::Node(extrude) = *d.session().selection() else {
            panic!("the extrude is selected")
        };
        distance(&d, extrude)
    }

    #[test]
    fn a_number_typed_on_the_focused_fields_first_frame_is_kept() {
        let kept: Vec<_> = (0..5).map(typed_on_frame).collect();
        assert_eq!(
            kept[1],
            Some(0.007),
            "typed on the field's first frame: {kept:?}"
        );
    }

    /// Escape, a later click and Tab.
    #[test]
    fn a_focused_number_escapes_clicks_and_tabs() {
        let (mut d, extrude) = a_distance_focused("one-reader-review-escape");
        let was = distance(&d, extrude);
        d.type_text("7").expect("typed");
        // A click in the field puts the caret there, and selects nothing.
        let field = d.find("7", 0).expect("the field");
        pick(&mut d, field + egui::vec2(20.0, 0.0));
        d.type_text("9 mm").expect("typed");
        assert!(d.shows("79 mm"), "typed on after a click: {}", d.dump());
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("escaped");
        d.settle().expect("settles");
        assert_eq!(distance(&d, extrude), was, "Escape keeps the old value");
        assert!(!d.shows("79 mm"), "and shows it: {}", d.dump());
    }

    #[test]
    fn tab_commits_the_focused_number() {
        let (mut d, extrude) = a_distance_focused("one-reader-review-tab");
        d.type_text("7 mm").expect("typed");
        d.key(egui::Key::Tab, egui::Modifiers::NONE)
            .expect("tabbed");
        d.settle().expect("settles");
        assert_eq!(distance(&d, extrude), Some(0.007));
    }

    /// The document's undo after a creation: what stays selected.
    #[test]
    fn an_undone_boolean_leaves_no_selection_on_a_gone_node() {
        let (mut d, [left, right]) = two_blocks("one-reader-review-undo");
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        pick(&mut d, left);
        pick(&mut d, right);
        click(&mut d, "Commit boolean");
        click(&mut d, "Undo");
        let live = d
            .session()
            .selection()
            .node(d.session().doc())
            .is_none_or(|n| d.session().doc().node(n).is_some());
        assert!(
            live,
            "the selection is a node the document holds: {:?}",
            d.session().selection()
        );
    }

    /// After an assertion the datum buttons stand as they did before.
    #[test]
    fn a_datum_can_be_made_right_after_an_assertion() {
        let (mut d, [left, right]) = two_blocks("one-reader-review-assert-datum");
        click(&mut d, "Require");
        click(&mut d, "Assertion tool…");
        pick(&mut d, left);
        pick(&mut d, right);
        click(&mut d, "Commit assertion");
        let count = d.session().doc().ids().len();
        click(&mut d, "Add");
        d.hover("New plane", 0).expect("the entry");
        d.click("New plane", 0).expect("the entry");
        d.settle().expect("settles");
        assert_eq!(
            d.session().doc().ids().len(),
            count + 1,
            "the plane is made: {}",
            d.dump()
        );
    }

    /// The same field focused again by the chrome after an Escape opens
    /// on its value, not on the text the Escape abandoned.
    #[test]
    fn a_field_focused_again_after_an_escape_opens_on_its_value() {
        let mut d = plate("one-reader-review-stale");
        click(&mut d, "New variable…");
        d.type_text("gap").expect("typed");
        click(&mut d, "length");
        click(&mut d, "Create variable");
        d.type_text("9 mm").expect("typed");
        enter(&mut d);
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        d.click("Extrude", 1).expect("the button");
        d.settle().expect("settles");
        d.type_text("gap").expect("typed");
        enter(&mut d);
        click(&mut d, "edit gap");
        d.type_text("44").expect("typed");
        let typed = |d: &Driver| d.screen().iter().any(|landed| landed.text.contains("44"));
        assert!(typed(&d), "the premise: {}", d.dump());
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("escaped");
        d.settle().expect("settles");
        click(&mut d, "edit gap");
        assert!(!typed(&d), "the abandoned text is back: {}", d.dump());
    }

    /// **A part added takes nothing of an unfinished outline**: its steps
    /// are in the document as they were, and are there to go on with when
    /// its profile is selected again.
    #[test]
    fn a_part_added_keeps_an_unfinished_outline() {
        let dir = common::tempdir("one-reader-review-add-part");
        let mut d = plate("one-reader-review-add-part-prefs");
        d.save(&dir.join("part.pncad")).expect("saved");
        click(&mut d, "New…");
        d.click("document name", 0).expect("name");
        d.type_text("assembly").expect("typed");
        click(&mut d, "Create document");
        d.save(&dir.join("assembly.pncad")).expect("saved");
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add path loop");
        click(&mut d, "pick a verb");
        click(&mut d, "start at");
        d.click("☰", 0).expect("the row's menu");
        d.settle().expect("settles");
        click(&mut d, "Insert step after");
        click(&mut d, "pick a verb");
        click(&mut d, "line to");
        assert!(d.shows("unfinished"), "the premise: {}", d.dump());
        click(&mut d, "Assemble");
        let entry = d
            .screen()
            .iter()
            .find(|l| l.text.starts_with("Add part") || l.text.starts_with("Add a part"))
            .map(|l| l.text.clone())
            .expect("the entry");
        click(&mut d, &entry);
        d.click("add", 0).expect("the part");
        d.settle().expect("settles");
        let dump = d.dump();
        // Read off the document: its box may lie outside the graph's view.
        let doc = d.session().doc();
        assert!(
            doc.ids().iter().any(|&id| matches!(
                doc.node(id),
                Some(pncad::document::Node::InstantiatePart { .. })
            )),
            "the premise: the part is added: {dump}"
        );
        assert!(
            (d.session().node_rows().iter())
                .any(|row| matches!(row.status, viewer::nodes::RowStatus::Unfinished { .. })),
            "the outline is in the document: {dump}"
        );
        assert!(!dump.contains("discarded"), "{dump}");
    }

    /// The outline of a new document's rectangle, one of its steps
    /// clicked in the picture and its first number focused.
    fn a_step_focused(label: &str) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        let off = d.in_viewport(0.02, 0.5).expect("the viewport");
        pick(&mut d, off);
        let on = (2..98)
            .map(|i| d.in_viewport(i as f32 / 100.0, 0.5).expect("the viewport"))
            .collect::<Vec<_>>()
            .into_iter()
            .find(|&at| {
                pick(&mut d, at);
                matches!(d.session().selection(), Selection::Node(_))
            })
            .unwrap_or_else(|| panic!("the premise: the outline is clicked: {}", d.dump()));
        pick(&mut d, on);
        d
    }

    /// **A step's number clicked in the picture**: Escape restores it,
    /// and Tab keeps what was typed.
    #[test]
    fn a_steps_focused_number_escapes_and_tabs() {
        let mut d = a_step_focused("one-reader-review-step");
        let before = d.dump();
        d.type_text("3 mm").expect("typed");
        assert!(d.shows("3 mm"), "typed over: {}", d.dump());
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("escaped");
        d.settle().expect("settles");
        assert!(
            !d.shows("3 mm"),
            "Escape restores it: {before}\n{}",
            d.dump()
        );

        let mut d = a_step_focused("one-reader-review-step-tab");
        d.type_text("3 mm").expect("typed");
        d.key(egui::Key::Tab, egui::Modifiers::NONE)
            .expect("tabbed");
        d.settle().expect("settles");
        assert!(d.shows("3 mm"), "Tab keeps it: {}", d.dump());
    }

    fn selected_noun(d: &Driver) -> Option<&'static str> {
        let node = d.session().selection().seat_node()?;
        Some(pncad::document::node_kind_noun(
            d.session().doc().node(node)?,
        ))
    }

    /// **Redo puts back what each undo took**, over two presses whose
    /// second read a face of what the first made: the usual order, since
    /// a tool takes picks.
    #[test]
    fn each_redo_selects_what_its_press_made_over_a_pick_between() {
        let (mut d, [left, right]) = two_blocks("one-reader-review-redo-chain");
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        pick(&mut d, left);
        pick(&mut d, right);
        click(&mut d, "Commit boolean");
        click(&mut d, "Combine");
        click(&mut d, "Pattern tool…");
        pick(&mut d, left);
        click(&mut d, "Commit pattern");
        assert_eq!(selected_noun(&d), Some("Place"), "the premise");
        click(&mut d, "Undo");
        click(&mut d, "Undo");
        click(&mut d, "Redo");
        assert_eq!(selected_noun(&d), Some("Union"), "the first press");
        click(&mut d, "Redo");
        assert_eq!(selected_noun(&d), Some("Place"), "the second press");
    }

    /// **A redone Place selects the placement, as the Place did.**
    #[test]
    fn a_redone_place_selects_the_placement() {
        let mut d = Driver::start(
            common::tempdir("one-reader-review-place-redo").join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        click(&mut d, "Extrude");
        let a_face_of = |d: &mut Driver, noun: &str| {
            (1..60).find_map(|i| {
                let at = d.in_viewport(i as f32 / 60.0, 0.5).expect("the viewport");
                pick(d, at);
                (matches!(d.session().selection(), Selection::Face(_))
                    && selected_noun(d) == Some(noun))
                .then_some(at)
            })
        };
        let body = a_face_of(&mut d, "Extrude").expect("the premise: the body is clicked");
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        pick(&mut d, body);
        assert_eq!(selected_noun(&d), Some("Place"), "Place selects it");
        click(&mut d, "Close");
        a_face_of(&mut d, "Place").expect("the premise: the copy is clicked");
        click(&mut d, "Undo");
        click(&mut d, "Redo");
        assert!(
            matches!(d.session().selection(), Selection::Node(_))
                && selected_noun(&d) == Some("Place"),
            "{:?}",
            d.session().selection()
        );
    }

    /// **A space's own box is no "nothing selected"**: it names the space
    /// a datum goes in, so the button does not say the world.
    #[test]
    fn a_datum_with_a_space_selected_does_not_go_in_the_world() {
        let tol = pncad::tolerance::witness();
        let (doc, _) = viewer::scene::plate_with_hole(tol).expect("the plate authors");
        let (doc, _) = viewer::test_support::inserted(&doc, pncad::document::Node::Space, tol);
        let mut d = started("one-reader-review-space", doc);
        click(&mut d, "Space");
        assert_eq!(selected_noun(&d), Some("Space"), "the premise");
        click(&mut d, "Add");
        d.hover("New plane", 0).expect("the entry");
        assert!(!d.shows("a datum in the world"), "{}", d.dump());
    }

    /// The Place tool holding a mate with one side picked, that pick
    /// still selected.
    fn a_half_made_mate(label: &str) -> Driver {
        let mut d = plate(label);
        let at = d.in_viewport(0.35, 0.5).expect("the viewport");
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        pick(&mut d, at);
        pick(&mut d, at);
        assert!(
            d.dump().matches("plane: pick a flat face").count() == 1,
            "the premise: {}",
            d.dump()
        );
        d
    }

    /// **A half-made mate let go of by New plane is still said once the
    /// plane has landed**, as by New frame: the seat the plane takes on
    /// the selected face is an edit of its own, and takes the line down.
    #[test]
    fn a_mate_let_go_of_by_a_new_plane_stays_said() {
        for entry in ["New frame", "New plane"] {
            let mut d = a_half_made_mate("one-reader-review-mate-plane");
            click(&mut d, "Add");
            click(&mut d, entry);
            let dump = d.dump();
            assert!(!dump.contains("plane: pick a flat face"), "it went: {dump}");
            assert!(
                dump.contains("the changes pending in the placement editor were discarded"),
                "{entry}: {dump}"
            );
        }
    }

    /// **One press is one undo**, New plane on a selected face included.
    #[test]
    fn a_plane_made_on_a_face_is_one_undo() {
        let mut d = plate("one-reader-review-plane-undo");
        let at = d.in_viewport(0.35, 0.5).expect("the viewport");
        pick(&mut d, at);
        let count = d.session().doc().ids().len();
        click(&mut d, "Add");
        click(&mut d, "New plane");
        assert_eq!(d.session().doc().ids().len(), count + 1, "the premise");
        click(&mut d, "Undo");
        assert_eq!(
            d.session().doc().ids().len(),
            count,
            "the plane is still there: {}",
            d.dump()
        );
    }
}
