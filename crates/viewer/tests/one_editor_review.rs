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
        d.session().selection().node(d.session().doc())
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
            // Opened on a selected profile, and not on this block.
            ToolKind::RevolveAxis => unreachable!("{kind:?} has no door here"),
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
        assert!(
            d.shows("member 1: Fillet 1; member 2: Extrude"),
            "the premise, after the blend it opened on: {}",
            d.dump()
        );
        click(&mut d, "Fillet 1 failed");
        click(&mut d, "radius…");
        assert!(!d.shows("Commit boolean"), "the tool is left: {}", d.dump());
        assert!(says_it_went(&d), "the member went unsaid: {}", d.dump());
    }

    /// **What a tool holds is said whichever tool it is**: beforehand on
    /// its way out's hover and after on the line, in the same words, and
    /// another document taking this one's place says it too. The
    /// profile-on-a-face tool keeps its face for the next opening, and
    /// says it only then.
    #[test]
    fn every_tools_picks_are_said_before_and_after() {
        let mut d = a_block("one-editor-review-every");
        let block = selected(&d).expect("the block");
        let at = on_the_body(&mut d, block);
        let file = common::tempdir("one-editor-review-file").join("block.pncad");
        d.save(&file).expect("saves");
        for kind in [
            ToolKind::Boolean,
            ToolKind::Split,
            ToolKind::Pattern,
            ToolKind::Mirror,
            ToolKind::Assertion,
            ToolKind::Shell,
            ToolKind::ProfileOnFace,
        ] {
            let held = &format!("{}: ", kind.name());
            let keeps = kind == ToolKind::ProfileOnFace;
            open(&mut d, kind);
            d.hover("Cancel", 0).expect("hovers");
            assert!(!says_it_went(&d), "{kind:?} holds nothing: {}", d.dump());
            click_at(&mut d, at);
            d.hover("Cancel", 0).expect("hovers");
            let goes = d.dump();
            assert_eq!(
                goes.contains(held) && goes.contains(" will be discarded"),
                !keeps,
                "{kind:?} says beforehand: {goes}"
            );
            click(&mut d, "Cancel");
            let went = d.dump();
            assert_eq!(
                went.contains(held) && went.contains("discarded — the tool was closed"),
                !keeps,
                "{kind:?} says after: {went}"
            );
            open(&mut d, kind);
            if !keeps {
                click_at(&mut d, at);
            }
            d.open(&file).expect("opens");
            d.settle().expect("settles");
            let went = d.dump();
            assert!(
                went.contains(held) && went.contains("another document took this one's place"),
                "{kind:?} says another file took them: {went}"
            );
            click(&mut d, "Cancel");
            assert!(
                !d.dump().contains("the tool was closed"),
                "{kind:?} started over, holding nothing: {}",
                d.dump()
            );
            click(&mut d, "Extrude 1");
        }
    }

    /// **A commit lets go of nothing**: the picks are in the document.
    #[test]
    fn a_commit_says_nothing_went() {
        let mut d = a_block("one-editor-review-commit");
        let block = selected(&d).expect("the block");
        let at = on_the_body(&mut d, block);
        open(&mut d, ToolKind::Pattern);
        click_at(&mut d, at);
        let steps = d.session().history().len();
        click(&mut d, "Commit pattern");
        assert!(d.session().history().len() > steps, "made: {}", d.dump());
        assert!(!says_it_went(&d), "{}", d.dump());
    }

    /// **A double tap on a tool's way out only closes it**, as a double
    /// click does: a finger leaves the screen between its taps. For every
    /// tool, by either end of the button.
    #[test]
    fn a_double_tap_on_a_tools_way_out_only_closes_it() {
        let mut taken = Vec::new();
        let mut d = a_block("one-editor-review-tap");
        for kind in ToolKind::ALL {
            if kind == ToolKind::RevolveAxis {
                continue;
            }
            for down in [-7.0_f32, 7.0] {
                open(&mut d, kind);
                let at = d.find(way_out(kind), 0).expect("a way out") + egui::vec2(0.0, down);
                let document = d.session().doc().clone();
                tap(&mut d, at);
                d.step(Vec::new());
                tap(&mut d, at);
                d.settle().expect("settles");
                assert!(!d.shows(way_out(kind)), "closed: {}", d.dump());
                if *d.session().doc() != document {
                    taken.push(format!("{kind:?} at {down}"));
                    d = a_block("one-editor-review-tap-again");
                }
            }
        }
        assert!(taken.is_empty(), "the second tap edited: {taken:?}");
    }

    /// Place opened over the block's profile, which it does not take and
    /// so opens empty, and a point of its Close where the profile's Delete
    /// comes to stand once it closes.
    fn where_close_covers_delete(d: &mut Driver) -> egui::Pos2 {
        click(d, "Fit");
        click(d, "Profile 1");
        let delete = d
            .find("Delete and 1 dependent feature", 0)
            .expect("the profile's Delete");
        open(d, ToolKind::Place);
        let close = d.find("Close", 0).expect("a way out");
        assert!(
            (close.y - delete.y).abs() < 12.0,
            "the premise: over Delete, {close} on {delete}"
        );
        // Midway, over both: a button is some 20 points tall.
        egui::pos2(close.x, f32::midpoint(close.y, delete.y))
    }

    /// **The time runs from the release**: a button acts on it, however
    /// long it was held.
    #[test]
    fn a_long_hold_then_a_quick_press_only_closes_the_tool() {
        let mut d = a_block("one-editor-review-hold");
        let at = where_close_covers_delete(&mut d);
        let steps = d.session().history().len();
        d.move_to(at);
        d.step(vec![button(at, true)]);
        for _ in 0..12 {
            d.step(Vec::new());
        }
        d.step(vec![button(at, false)]);
        d.step(vec![button(at, true)]);
        d.step(vec![button(at, false)]);
        d.settle().expect("settles");
        assert!(!d.shows("Close"), "closed: {}", d.dump());
        assert_eq!(d.session().history().len(), steps, "{}", d.dump());
    }

    /// **Steady tapping gets through**: a press is judged by the one that
    /// changed the pane, not by one refused, so the third of three quick
    /// taps on Close presses what stands there now.
    #[test]
    fn a_third_quick_tap_is_taken() {
        let mut d = a_block("one-editor-review-third");
        let at = where_close_covers_delete(&mut d);
        let steps = d.session().history().len();
        for taps in 1..=3 {
            tap(&mut d, at);
            d.step(Vec::new());
            d.step(Vec::new());
            assert_eq!(
                d.session().history().len() > steps,
                taps == 3,
                "tap {taps}: {}",
                d.dump()
            );
        }
    }

    /// **A double click where the first press changes nothing is one**: it
    /// selects a word in a tool's own field.
    #[test]
    fn a_double_click_in_a_tools_field_selects_the_word() {
        let mut d = a_block("one-editor-review-word");
        let block = selected(&d).expect("the block");
        let picked = on_the_body(&mut d, block);
        open(&mut d, ToolKind::Boolean);
        click_at(&mut d, picked);
        let at = d.find("Union 1", 0).expect("the label") - egui::vec2(12.0, 0.0);
        d.click_at(at, PRIMARY, egui::Modifiers::NONE, 2)
            .expect("double clicked");
        d.type_text("Both").expect("types");
        assert!(
            d.shows("Both") && !d.dump().contains("Union 1"),
            "typed over what was selected: {}",
            d.dump()
        );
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

    /// **Every press in the picture is taken**: a double click there takes
    /// nothing from under the pointer, so it picks twice, as two slow
    /// clicks do. The Shell tool's face goes on with one and off with the
    /// next.
    #[test]
    fn a_double_click_in_the_picture_is_two_presses() {
        let mut d = a_block("one-editor-review-picture");
        let block = selected(&d).expect("the block");
        let at = on_the_body(&mut d, block);
        // The block whole, so the tool opens on it with no face picked.
        click(&mut d, "Extrude 1");
        open(&mut d, ToolKind::Shell);
        click_at(&mut d, at);
        let one = d.dump();
        assert!(one.contains("1 picked face"), "the premise: {one}");
        click_at(&mut d, at);
        assert!(
            !d.dump().contains("1 picked face"),
            "the premise: {}",
            d.dump()
        );
        click(&mut d, "Cancel");
        click(&mut d, "Extrude 1");
        open(&mut d, ToolKind::Shell);
        d.move_to(at);
        for _ in 0..2 {
            d.step(vec![button(at, true)]);
            d.step(vec![button(at, false)]);
        }
        d.settle().expect("settles");
        assert!(
            !d.dump().contains("1 picked face"),
            "one pick: {}",
            d.dump()
        );
    }

    /// What the hover of `label` adds to the screen says something goes.
    fn hover_warns(d: &mut Driver, label: &str) -> bool {
        d.hover(label, 0).expect("hovers");
        d.dump().contains(" will be discarded")
    }

    /// **Undo's hover says beforehand what it takes back first**, where
    /// it lets go of what an editor holds instead of stepping.
    #[test]
    fn undos_hover_says_what_it_lets_go_of() {
        let mut quiet = Vec::new();
        let mut d = a_block("one-editor-review-undo-mate");
        let block = selected(&d).expect("the block");
        let at = on_the_body(&mut d, block);
        open(&mut d, ToolKind::Place);
        click_at(&mut d, at);
        click_at(&mut d, at);
        if !hover_warns(&mut d, "Undo") {
            quiet.push("a half-made mate");
        }
        click(&mut d, "Undo");
        assert!(says_it_went(&d), "the premise: {}", d.dump());
        let mut d = a_block("one-editor-review-undo-outline");
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add path loop");
        if !hover_warns(&mut d, "Undo") {
            quiet.push("an unfinished outline");
        }
        click(&mut d, "Undo");
        assert!(says_it_went(&d), "the premise: {}", d.dump());
        assert!(quiet.is_empty(), "Undo's hover does not say: {quiet:?}");
    }

    /// **Picks a new plane lets go of are not said to go by another
    /// placement**: no placement was being edited.
    #[test]
    fn picks_left_for_a_new_plane_say_why() {
        let mut d = a_boolean_holding_a_pick("one-editor-review-plane");
        click(&mut d, "Add");
        click(&mut d, "New plane");
        assert!(says_it_went(&d), "said: {}", d.dump());
        assert!(!d.dump().contains("another placement"), "{}", d.dump());
    }

    /// **A re-pick whose node goes says so once**, not that the tool
    /// closed and again that its pick went with it.
    #[test]
    fn a_repick_whose_node_goes_is_said_once() {
        let mut d = empty("one-editor-review-repick");
        for _ in 0..2 {
            click(&mut d, "Add");
            click(&mut d, "New profile");
            click(&mut d, "Add rectangle loop");
        }
        click(&mut d, "Extrude");
        click(&mut d, "Reads (Profile 2)");
        click(&mut d, "Re-pick tool…");
        click(&mut d, "Fit");
        click(&mut d, "Profile 1");
        click(&mut d, "Undo");
        assert!(!d.shows("Commit re-pick"), "closed: {}", d.dump());
        let dump = d.dump();
        let line = dump
            .lines()
            .find(|line| line.contains("re-pick tool: "))
            .expect("said");
        assert_eq!(line.matches("re-pick tool: ").count(), 1, "{line}");
    }

    /// **A double click on a menu's entry only opens its tool**: the menu
    /// goes with the first click, and the second takes no pick of the
    /// body the menu covered.
    #[test]
    fn a_double_click_on_a_menus_entry_picks_nothing_behind_it() {
        let zoomed_in = |label: &str| {
            let mut d = a_block(label);
            // Selected, a profile is no member: the tool opens on none.
            click(&mut d, "Fit");
            click(&mut d, "Profile 1");
            let middle = d.in_viewport(0.5, 0.5).expect("a viewport");
            d.scroll(middle, egui::vec2(0.0, 1500.0)).expect("zooms");
            click(&mut d, "Combine");
            d
        };
        let mut picked = Vec::new();
        for gap in 0..4 {
            let mut d = zoomed_in("one-editor-review-menu");
            let at = d.find("Boolean tool…", 0).expect("the entry");
            d.move_to(at);
            for _ in 0..2 {
                d.step(vec![button(at, true)]);
                d.step(vec![button(at, false)]);
                for _ in 0..gap {
                    d.step(Vec::new());
                }
            }
            d.settle().expect("settles");
            assert!(d.shows("Commit boolean"), "opened: {}", d.dump());
            if d.shows("member 1: Extrude 1") {
                picked.push(gap);
            }
            if gap == 0 {
                let mut d = zoomed_in("one-editor-review-menu-once");
                click(&mut d, "Boolean tool…");
                click_at(&mut d, at);
                assert!(d.shows("member 1: Extrude 1"), "the premise: {}", d.dump());
            }
        }
        assert!(
            picked.is_empty(),
            "picked the body, frames between: {picked:?}"
        );
    }
}
