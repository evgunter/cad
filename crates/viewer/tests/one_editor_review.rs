//! **The pane edits one thing, broken at**: what a tool opened over a
//! half-made edit does with it, what a failure under a tool answers, and
//! which presses the pane does not take.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_one_editor_review_here,
    absent = "coverage of the pane's one edited thing, reviewed",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use pncad::document::RecipeNodeId;
    use viewer::app::drive::Driver;
    use viewer::session::Selection;
    use viewer::tools::ToolKind;

    fn empty(label: &str) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        d
    }

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|why| panic!("{label:?} clicked: {why}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn click_at(d: &mut Driver, at: egui::Pos2) {
        d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    /// The node the selection stands on: itself, or the body of a face or
    /// an edge.
    fn selected(d: &Driver) -> Option<RecipeNodeId> {
        d.session().selection().node()
    }

    fn noun(d: &Driver) -> Option<&'static str> {
        let node = d.session().doc().node(selected(d)?)?;
        Some(pncad::document::node_kind_noun(node))
    }

    /// Where a click selects a face of `wanted`, by a scan of the picture;
    /// taken before a tool that reads the clicks is open.
    fn on_the_body(d: &mut Driver, wanted: RecipeNodeId) -> egui::Pos2 {
        for y in 1..30 {
            for x in 1..40 {
                let at = d
                    .in_viewport(x as f32 / 40.0, y as f32 / 30.0)
                    .expect("the viewport");
                click_at(d, at);
                if matches!(d.session().selection(), Selection::Face(_))
                    && selected(d) == Some(wanted)
                {
                    return at;
                }
            }
        }
        panic!("the premise: the body is on screen: {}", d.dump())
    }

    /// A rectangle extruded, the extrude selected.
    fn a_block(label: &str) -> Driver {
        let mut d = empty(label);
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        click(&mut d, "Extrude");
        assert_eq!(noun(&d), Some("Extrude"), "the premise: {}", d.dump());
        d
    }

    /// Open `kind` by the door a person opens it by.
    fn open(d: &mut Driver, kind: ToolKind) {
        let menu = match kind {
            ToolKind::ProfileOnFace | ToolKind::Loft => "Add",
            ToolKind::Boolean
            | ToolKind::Split
            | ToolKind::Pattern
            | ToolKind::Part
            | ToolKind::Mirror => "Combine",
            ToolKind::Blend | ToolKind::Shell => "Reshape",
            ToolKind::Place => "Assemble",
            ToolKind::Assertion => "Require",
            // Opened off the selected node's own reads.
            ToolKind::Repick => READS,
        };
        // The fold stays as it was left.
        if !d.shows(&kind.button()) {
            click(d, menu);
        }
        click(d, &kind.button());
        assert!(d.shows(way_out(kind)), "{kind:?} is open: {}", d.dump());
    }

    fn way_out(kind: ToolKind) -> &'static str {
        match kind {
            ToolKind::Place => "Close",
            _ => "Cancel",
        }
    }

    const READS: &str = "Reads (Profile 1)";

    const PRIMARY: egui::PointerButton = egui::PointerButton::Primary;

    fn button(at: egui::Pos2, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos: at,
            button: PRIMARY,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// A finger's tap at `at`, as eframe delivers it: the pointer
    /// arrives with the press and leaves with the release.
    fn tap(d: &mut Driver, at: egui::Pos2) {
        d.step(vec![egui::Event::PointerMoved(at), button(at, true)]);
        d.step(vec![button(at, false), egui::Event::PointerGone]);
    }

    /// A block, and a Boolean over it holding one pick.
    fn a_boolean_holding_a_pick(label: &str) -> Driver {
        let mut d = a_block(label);
        let block = selected(&d).expect("the block");
        let at = on_the_body(&mut d, block);
        open(&mut d, ToolKind::Boolean);
        click_at(&mut d, at);
        assert!(d.shows("member 1: Extrude 1"), "the premise: {}", d.dump());
        d
    }

    /// Whether the screen says that something held was let go.
    fn says_it_went(d: &Driver) -> bool {
        d.dump().contains("discarded")
    }

    /// **Picks a tool held are said when leaving it drops them**, by its
    /// own way out and by another tool: "Leaving a tool with half-made
    /// picks drops them and says so" (the approved body), as Place does.
    #[test]
    fn picks_let_go_of_with_their_tool_are_said() {
        let mut silent = Vec::new();
        let mut d = a_boolean_holding_a_pick("one-editor-review-cancel");
        click(&mut d, "Cancel");
        if !says_it_went(&d) {
            silent.push("Cancel");
        }
        let mut d = a_boolean_holding_a_pick("one-editor-review-swap");
        open(&mut d, ToolKind::Pattern);
        if !says_it_went(&d) {
            silent.push("another tool");
        }
        assert!(silent.is_empty(), "a pick went without a word: {silent:?}");
    }

    /// **A way out's hover says beforehand that the picks will go**.
    #[test]
    fn a_way_outs_hover_says_the_picks_will_go() {
        let mut d = a_boolean_holding_a_pick("one-editor-review-hover");
        let before = d.dump();
        d.hover("Cancel", 0).expect("hovers");
        let after = d.dump();
        assert!(
            after.lines().any(|line| !before.contains(line)),
            "resting on Cancel says nothing: {after}"
        );
    }

    /// **A failure's field offer that leaves a tool says the picks went**.
    #[test]
    fn an_offer_that_leaves_a_tool_says_the_picks_went() {
        let tol = pncad::tolerance::witness();
        let (doc, _) = viewer::scene::plate_with_hole(tol).expect("the plate");
        let prefs = common::tempdir("one-editor-review-offer").join("prefs.toml");
        let mut d = Driver::start_on(prefs, tol, Some(doc)).expect("starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        click(&mut d, "Reshape");
        click(&mut d, "Blend tool…");
        for i in 5..95 {
            let at = d.in_viewport(0.35, i as f32 / 100.0).expect("a viewport");
            click_at(&mut d, at);
            if matches!(d.session().selection(), Selection::Edge(_)) {
                break;
            }
        }
        click(&mut d, "Commit blend");
        d.type_text("900 mm").expect("types");
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("keys");
        open(&mut d, ToolKind::Boolean);
        // The graph's boxes: the body as a member, then the failed one.
        click(&mut d, "Extrude");
        assert!(d.shows("member 1: Extrude"), "the premise: {}", d.dump());
        click(&mut d, "Fillet 1 failed");
        click(&mut d, "radius…");
        assert!(!d.shows("Commit boolean"), "the tool is left: {}", d.dump());
        assert!(says_it_went(&d), "the member went unsaid: {}", d.dump());
    }

    /// **A double tap on a tool's way out only closes it**, as a double
    /// click does: a finger leaves the screen between its taps.
    #[test]
    fn a_double_tap_on_a_tools_way_out_only_closes_it() {
        let mut taken = Vec::new();
        for kind in [ToolKind::Place, ToolKind::Boolean] {
            for down in [-7.0_f32, 7.0] {
                let mut d = a_block("one-editor-review-tap");
                open(&mut d, kind);
                let at = d.find(way_out(kind), 0).expect("a way out") + egui::vec2(0.0, down);
                let (steps, nodes) = (d.session().history().len(), d.session().doc().ids().len());
                tap(&mut d, at);
                d.step(Vec::new());
                tap(&mut d, at);
                d.settle().expect("settles");
                assert!(!d.shows(way_out(kind)), "closed: {}", d.dump());
                if d.session().history().len() != steps {
                    let now = d.session().doc().ids().len();
                    taken.push(format!("{kind:?} at {down}: {nodes} nodes, now {now}"));
                }
            }
        }
        assert!(taken.is_empty(), "the second tap edited: {taken:?}");
    }

    /// **A press on another control just after a tool closes is taken**:
    /// a tap, and a click whose move came in the slow frame that drew the
    /// pane anew.
    #[test]
    fn a_quick_press_on_another_control_is_taken() {
        let mut lost = Vec::new();
        for touch in [true, false] {
            let mut d = a_block("one-editor-review-quick");
            let delete = d.find("Delete", 0).expect("the block's Delete");
            open(&mut d, ToolKind::Boolean);
            let at = d.find("Cancel", 0).expect("a way out");
            assert!(at.distance(delete) > 100.0, "the premise: far apart");
            let nodes = d.session().doc().ids().len();
            d.move_to(at);
            d.step(vec![button(at, true), button(at, false)]);
            if touch {
                for _ in 0..5 {
                    d.step(Vec::new());
                }
                tap(&mut d, delete);
            } else {
                d.move_to(delete);
                d.step(vec![button(delete, true)]);
                d.step(vec![button(delete, false)]);
            }
            d.settle().expect("settles");
            if d.session().doc().ids().len() == nodes {
                lost.push(if touch { "a tap" } else { "a click" });
            }
        }
        assert!(
            lost.is_empty(),
            "Delete was pressed and not taken: {lost:?}"
        );
    }

    /// **Typing under way as a tool opens lands on its field, once**, and
    /// nothing typed after reaches it.
    #[test]
    fn typing_after_a_tool_opens_reaches_no_field_of_the_node() {
        let mut d = a_block("one-editor-review-typing");
        d.type_text("7 mm").expect("types");
        open(&mut d, ToolKind::Boolean);
        let steps = d.session().history().len();
        let landed = d.session().doc().clone();
        d.type_text("9 mm").expect("types");
        d.step(vec![egui::Event::Paste("5 mm".to_owned())]);
        d.key(egui::Key::Tab, egui::Modifiers::NONE).expect("keys");
        d.type_text("4 mm").expect("types");
        click(&mut d, "Cancel");
        assert!(d.shows("7 mm"), "what was typed landed: {}", d.dump());
        assert_eq!(d.session().history().len(), steps, "one edit");
        assert_eq!(*d.session().doc(), landed, "the document stands");
    }
}
