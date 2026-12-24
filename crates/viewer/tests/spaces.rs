//! **Where a body stands is said wherever it is selected**
//! (`crates/viewer/README.md`, *Where a body stands*): a body in a
//! space that is not the world reads, unselected and selected, as one
//! that is not in the world, and its copies are listed with where each
//! of them stands.
//!
//! The document is a person's own: a straight tube placed and mated in
//! an elbow's own space ([`viewer::test_support::tube_on_an_elbow`]),
//! where the pair stands together and nothing stands in the world.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_spaces_coverage_here,
    absent = "coverage of what is said of a body's space on screen",
);

#[cfg(feature = "app")]
mod said {
    use crate::common;
    use eframe::egui::{Modifiers, PointerButton as Button};
    use pncad::document::Label;
    use pncad::document::RecipeNodeId;
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    /// The space of the elbow, as every line says it.
    const ELBOWS: &str = "in the space of HollowTube 1, not in the world";

    /// The mated pair, opened from its file (a document whose product is
    /// empty, as a person's is until they place something), with its
    /// elbow, its tube and the copy.
    fn mated(label: &str) -> (Driver, [RecipeNodeId; 2], RecipeNodeId) {
        let tol = pncad::tolerance::witness();
        let dir = common::tempdir(label);
        let (doc, bodies, copy) = viewer::test_support::tube_on_an_elbow(tol);
        let path = dir.join("tube-on-an-elbow.pncad");
        viewer::docio::save(
            &path,
            &doc,
            pncad::workspace::Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            tol,
        )
        .expect("the document saves");
        let mut driver = Driver::start(dir.join("prefs.toml"), tol).expect("the app starts");
        driver.open(&path).expect("opens");
        driver.settle().expect("settles");
        (driver, bodies, copy)
    }

    /// Click the picture at the fractions `at` of the view, where
    /// `node`'s body is in front.
    fn pick(driver: &mut Driver, node: RecipeNodeId, at: [f32; 2]) {
        let at = driver.in_viewport(at[0], at[1]).expect("the view is up");
        driver
            .click_at(at, Button::Primary, Modifiers::NONE, 1)
            .expect("clicks");
        assert_eq!(
            driver.session().selection().seat_node(),
            Some(node),
            "the premise: the click lands on the body"
        );
    }

    /// Select `node` where the recipe graph draws its box.
    fn choose(driver: &mut Driver, node: RecipeNodeId, name: &str) {
        for nth in 0.. {
            driver
                .click(name, nth)
                .unwrap_or_else(|why| panic!("no box named {name} selects it: {why}"));
            if driver.session().selection() == &Selection::Node(node) {
                return;
            }
        }
    }

    /// **The elbow, the tube's copy and the placement, each selected from
    /// the picture and from the graph, say where they stand**: the space
    /// of the elbow, the elbow's own, that it is not the world, and what
    /// else is there that the line has not named; and the copy is said by
    /// the body it copies. The elbow and the tube
    /// list their copies' standing.
    ///
    /// *Breaks if* the line is not drawn, reads a placement's source
    /// instead of the copy selected, calls the copy by its kind, or draws
    /// the editor's choices of space beside its words.
    #[test]
    fn a_selected_body_says_the_space_it_stands_in() {
        let (mut driver, [elbow, tube], copy) = mated("spaces-selected");
        let with_the_copy = "in its own space, not in the world, with the copy of HollowTube 2";
        let copys = format!("the copy of HollowTube 2 is {ELBOWS}");

        pick(&mut driver, elbow, [0.6, 0.4]);
        assert!(driver.shows(with_the_copy), "{}", driver.dump());
        pick(&mut driver, copy, [0.45, 0.68]);
        assert!(driver.shows(ELBOWS), "{}", driver.dump());

        choose(&mut driver, elbow, "HollowTube 1");
        assert!(driver.shows(with_the_copy), "{}", driver.dump());
        choose(&mut driver, copy, "the copy of HollowTube 2");
        // Under the strip, where a box has one size and cuts a long name.
        let boxed = common::box_in_strip(&driver, "the copy of HollowTube 2");
        assert!(
            driver
                .screen()
                .iter()
                .filter(|run| boxed.is_none_or(|boxed| !std::ptr::eq(*run, boxed)))
                .all(|run| run.text != "the copy of HollowTube 2" || !run.galley.elided),
            "the copy's name is read whole: {}",
            driver.dump()
        );
        assert!(driver.shows(ELBOWS), "{}", driver.dump());
        choose(&mut driver, tube, "HollowTube 2");
        assert!(driver.shows(&copys), "{}", driver.dump());
        assert!(
            !driver.shows("Place"),
            "no placement is said by its kind: {}",
            driver.dump()
        );

        let link = driver
            .screen()
            .iter()
            .find(|run| run.text == copys && run.visible().is_some())
            .and_then(|run| run.at("HollowTube 2 is"))
            .expect("the copy's line is drawn, its name first");
        driver
            .click_at(link, Button::Primary, Modifiers::NONE, 1)
            .expect("follows");
        assert_eq!(
            driver.session().selection(),
            &Selection::Node(copy),
            "a copy's line is the way to it: clicked {link:?}: {}",
            driver.dump()
        );
        driver.click("edit placement", 0).expect("the editor opens");
        // Off the pane, whose hold keeps the row clicked under the
        // pointer and the editor's head above the fold.
        let away = driver.in_viewport(0.02, 0.02).expect("the view");
        driver.rest_at(away);
        assert!(
            driver.shows("into: the space of HollowTube 1, not the world"),
            "{}",
            driver.dump()
        );
        // The longer words push no choice beside them out of the pane.
        for choice in ["pick a body", "the world", "a new space"] {
            assert!(
                driver
                    .screen()
                    .iter()
                    .any(|run| run.text == choice && run.clip.contains_rect(run.allocated)),
                "{choice} is not whole on screen: {}",
                driver.dump()
            );
        }
    }

    /// Where the space's caption is painted in the view.
    fn caption(driver: &Driver, text: &str) -> Option<eframe::egui::Rect> {
        let view = driver.viewport().expect("the view is up");
        driver
            .screen()
            .iter()
            .filter(|run| run.text == text)
            .filter_map(viewer::app::drive::Landed::visible)
            .find(|at| view.contains_rect(*at))
    }

    /// **The picture captions the elbow's space, off the pair**: nothing
    /// is hit under the caption, and a turned view keeps it so. With
    /// both bodies hidden there is none.
    ///
    /// *Breaks if* no caption is drawn, it covers a body, or it outlives
    /// what it captions.
    #[test]
    fn the_picture_captions_a_space_that_is_not_the_world() {
        let (mut driver, bodies, copy) = mated("spaces-caption");
        for turn in 0..2 {
            let at = caption(&driver, ELBOWS)
                .unwrap_or_else(|| panic!("turn {turn}: captioned: {}", driver.dump()));
            for x in [at.left(), at.right()] {
                for y in [at.top(), at.bottom()] {
                    driver
                        .click_at(
                            eframe::egui::pos2(x, y),
                            Button::Primary,
                            Modifiers::NONE,
                            1,
                        )
                        .expect("clicks");
                    assert_eq!(
                        driver.session().selection(),
                        &Selection::None,
                        "turn {turn}: nothing of the part is under the caption at {at:?}"
                    );
                }
            }
            let from = driver.in_viewport(0.9, 0.5).expect("the view");
            let to = driver.in_viewport(0.7, 0.4).expect("the view");
            driver
                .drag(from, to, Button::Middle, Modifiers::NONE, 6)
                .expect("orbits");
        }
        for node in [bodies[0], copy] {
            if driver.session().selection() != &Selection::Node(node) {
                let name = viewer::nodes::name_of(driver.session().doc(), node);
                choose(&mut driver, node, &name);
            }
            if !driver.shows("shown in viewport") {
                driver.click("Display", 0).expect("the fold opens");
            }
            driver.click("shown in viewport", 0).expect("hides");
        }
        assert_eq!(caption(&driver, ELBOWS), None, "{}", driver.dump());
    }

    /// **A document standing whole in the world draws no caption**, and
    /// its bodies say `in the world` with nothing after it.
    ///
    /// *Breaks if* the world is captioned, or its other bodies are
    /// listed.
    #[test]
    fn a_document_in_the_world_is_drawn_as_it_was() {
        let tol = pncad::tolerance::witness();
        let (doc, _, copies) = viewer::test_support::two_blocks_apart(tol);
        let mut driver = Driver::start_on(
            common::tempdir("spaces-world").join("prefs.toml"),
            tol,
            Some(doc),
        )
        .expect("the app starts");
        driver.settle().expect("settles");
        let view = driver.viewport().expect("the view is up");
        let written: Vec<&str> = driver
            .screen()
            .iter()
            .filter(|run| run.visible().is_some_and(|at| view.contains_rect(at)))
            .map(|run| run.text.as_str())
            .filter(|text| text.contains("world") || text.contains("space"))
            .collect();
        assert_eq!(written, Vec::<&str>::new(), "nothing is captioned");
        choose(&mut driver, copies[0], "the copy of left");
        assert!(driver.shows("in the world"), "{}", driver.dump());
    }

    /// **Two copies of one body are told apart, and a label is kept**:
    /// the copies are `copy 1 of` and `copy 2 of` it, in the order they
    /// were placed, and labelling the first renumbers neither.
    ///
    /// *Breaks if* two copies read alike, or a placement's label gives
    /// way to what it copies.
    #[test]
    fn two_copies_of_one_body_are_told_apart() {
        use pncad::document::{DocEdit, Node, Operand, VarId, stand};
        let tol = pncad::tolerance::witness();
        let (doc, [_, tube], first) = viewer::test_support::tube_on_an_elbow(tol);
        let (doc, second) = viewer::test_support::inserted(
            &doc,
            Node::place(
                pncad::document::BodyRead::plain(Operand::Node(tube)),
                Operand::Var(VarId::WORLD),
                stand().bundle(),
            ),
            tol,
        );
        let said = |doc: &pncad::document::Doc<_>| {
            [first, second].map(|copy| viewer::nodes::name_of(doc, copy))
        };
        assert_eq!(
            said(&doc),
            ["copy 1 of HollowTube 2", "copy 2 of HollowTube 2"]
        );
        let lines: Vec<String> = viewer::spaces::copies(&doc, tube)
            .iter()
            .map(|(_, line)| viewer::nodes::said_in(&doc, line))
            .collect();
        assert_eq!(
            lines,
            [
                format!("copy 1 of HollowTube 2 is {ELBOWS}"),
                "copy 2 of HollowTube 2 is in the world".to_owned(),
            ]
        );
        let (doc, _) = viewer::test_support::edited(
            &doc,
            DocEdit::SetLabel {
                node: first,
                label: Some(Label::new("Inlet").expect("a label")),
            },
            tol,
        );
        assert_eq!(said(&doc), ["Inlet", "copy 2 of HollowTube 2"]);
    }

    /// **The graph marks a construction's own space** as it marks a
    /// `new_space()`: the elbow's box marks what is placed into its
    /// space, and that marks the elbow.
    ///
    /// *Breaks if* only a `new_space()` has members, or a construction
    /// is counted a member of the space it mints.
    #[test]
    fn the_graph_marks_what_stands_in_a_constructions_own_space() {
        use pncad::document::{Node, Operand, stand};
        use viewer::graph::{Cone, RecipeGraph};
        let tol = pncad::tolerance::witness();
        let (doc, [elbow, tube], copy) = viewer::test_support::tube_on_an_elbow(tol);
        let space = doc.node_space(elbow).expect("the elbow is in a space");
        let (doc, loose) = viewer::test_support::inserted(
            &doc,
            Node::place(
                pncad::document::BodyRead::plain(Operand::Node(tube)),
                Operand::Var(space),
                stand().bundle(),
            ),
            tol,
        );
        let graph = RecipeGraph::of(&doc, None, &viewer::parts::PartFiles::Unscanned);
        assert_eq!(graph.members_of(elbow), [copy, loose]);
        assert_eq!(graph.space_of(copy), Some(elbow));
        assert_eq!(graph.space_of(elbow), None, "the elbow is not in itself");
        assert_eq!(
            graph.space_of(tube),
            None,
            "the tube, unplaced, is in its own"
        );
        assert_eq!(graph.around_node(elbow).cone_of(loose), Some(Cone::Space));
        assert_eq!(graph.around_node(loose).cone_of(elbow), Some(Cone::Space));
        assert_eq!(graph.around_node(copy).cone_of(elbow), Some(Cone::Space));
    }

    /// A labelled tube with a copy in each of four `new_space()`s and one
    /// in the world, and the first and second space labelled `bay`; then
    /// the window on it, `width` points wide, its View tab open.
    fn copies(label: &str, width: f32) -> (Driver, Vec<String>) {
        use pncad::document::{BodyRead, Doc, DocEdit, Node, Operand, TubeWindow, VarId, stand};
        use viewer::test_support::{len, try_edited, try_inserted};
        let tol = pncad::tolerance::witness();
        let put = |doc: &Doc<_>, node| try_inserted(doc, node, tol).expect("inserts");
        let tube = Node::Tube {
            major_radius: len(0.01),
            window: TubeWindow::Full,
            minor_radius: len(0.0025),
        };
        let called = |doc: &Doc<_>, node, text: &str| {
            let label = Some(Label::new(text).expect("a label"));
            let edit = DocEdit::SetLabel { node, label };
            try_edited(doc, edit, tol).expect("labels").0
        };
        let (doc, body) = put(&Doc::empty_derived(label, tol), tube);
        let mut doc = called(&doc, body, "Tube 1");
        let mut of = doc.outputs(body)[0];
        let copy = |doc: &Doc<_>, of, space| {
            let read = BodyRead::plain(Operand::Var(of));
            put(
                doc,
                Node::place(read, Operand::Var(space), stand().bundle()),
            )
        };
        for n in 0..4 {
            let (next, space) = put(&doc, Node::Space);
            let (next, placed) = copy(&next, of, next.outputs(space)[0]);
            doc = next;
            if n < 2 {
                doc = called(&doc, space, "bay");
            }
            // The last is a copy of a copy.
            if n == 2 {
                of = doc.outputs(placed)[0];
            }
        }
        let doc = copy(&doc, doc.outputs(body)[0], VarId::WORLD).0;
        let doc = pncad::document::Doc::clone(&editor_core::test_support::assemble_world_copies(
            doc, tol,
        ));
        let graph = (doc.ids().iter())
            .filter(|&&node| matches!(doc.node(node), Some(Node::Space)))
            .map(|&node| viewer::nodes::name_of(&doc, node))
            .collect();
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut driver = Driver::start_on(prefs, tol, Some(doc)).expect("the app starts");
        driver.resize(eframe::egui::vec2(width, 900.0));
        driver.settle().expect("settles");
        driver.click("View", 0).expect("the View tab");
        driver.settle().expect("settles");
        (driver, graph)
    }

    /// **The View pane calls a space what the graph does**, and two with
    /// one label by what stands in them too.
    #[test]
    fn the_view_pane_calls_each_space_as_the_graph_does() {
        let (driver, graph) = copies("spaces-view", 1280.0);
        assert_eq!(
            graph,
            [
                "bay",
                "bay",
                "the space of copy 3 of Tube 1",
                "the space of the copy of copy 3 of Tube 1",
            ]
        );
        for said in [
            "bay, the space of copy 1 of Tube 1",
            "bay, the space of copy 2 of Tube 1",
            "The space of copy 3 of Tube 1",
            "The space of the copy of copy 3 of Tube 1",
        ] {
            assert!(driver.shows(said), "{said}:\n{}", driver.dump());
        }
    }

    /// **In a pane dragged to its least width a space's row is cut, and
    /// its whole name is on its hover.**
    #[test]
    fn a_space_cut_by_a_narrow_pane_is_told_on_hover() {
        use eframe::egui::{pos2, vec2};
        let (mut driver, _) = copies("spaces-narrow", 1280.0);
        let edge = driver.viewport().expect("the view is up").right_center();
        let (none, primary) = (Modifiers::default(), Button::Primary);
        driver
            .drag(edge, edge + vec2(420.0, 0.0), primary, none, 8)
            .expect("drags the pane narrow");
        driver.settle().expect("settles");
        let said = "bay, the space of copy 1 of Tube 1";
        let row = driver.find(said, 0).expect("its row");
        let pane = driver.viewport().expect("the view is up").right();
        driver.rest_at(pos2(pane + 10.0, row.y));
        assert!(driver.find(said, 1).is_ok(), "{}", driver.dump());
    }
}
