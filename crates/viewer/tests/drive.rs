//! **The scripted driver reaches the session through the chrome**:
//! a control found by its label and clicked where it was painted
//! performs what clicking it at the window performs, and a label that
//! is not on screen is refused rather than clicked at a guess.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_driver_coverage_here,
    absent = "coverage of the scripted driver",
);

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use pncad::document::{Axis3, SlotId};
    use viewer::app::drive::{DriveError, Driver};
    use viewer::session::Selection;

    /// The plate fixture, driven, over a preferences file of its own.
    fn started(label: &str) -> Driver {
        let tol = pncad::tolerance::witness();
        let (plate, _) = viewer::scene::plate_with_hole(tol).expect("the plate authors");
        Driver::start_on(common::tempdir(label).join("prefs.toml"), tol, Some(plate))
            .expect("the app starts")
    }

    /// **The viewer opens on nothing**: an untitled document with no
    /// node in it, so the first thing a person does is make a part
    /// rather than get rid of one.
    #[test]
    fn the_viewer_starts_on_an_empty_untitled_document() {
        let driver = Driver::start(
            common::tempdir("drive-empty-start").join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        assert!(
            driver.session().node_rows().is_empty(),
            "no node at startup: {:?}",
            driver.session().node_rows()
        );
        assert!(driver.session().path().is_none(), "nothing backs it yet");
        assert!(driver.shows("untitled"), "{}", driver.dump());
    }

    #[test]
    fn a_profile_added_through_the_chrome_lands_in_the_tree() {
        let mut driver = started("drive-profile");
        let before = driver.session().node_rows().len();
        assert!(
            !driver.shows("New profile"),
            "the creation menus start closed"
        );
        driver.click("Add", 0).expect("the menu opens");
        driver
            .click("New profile", 0)
            .expect("the profile is added");
        driver.settle().expect("settles");
        driver
            .click("Add rectangle loop", 0)
            .expect("the editor is open on it");
        driver.settle().expect("settles");
        let rows = driver.session().node_rows();
        assert_eq!(rows.len(), before + 1, "one node per New profile");
        let added = viewer::nodes::spelled(&rows.last().expect("a row").spoken);
        assert!(
            added.contains("Profile 2"),
            "the new row is the profile the insert named: {added}"
        );
        assert!(
            driver.dump().contains("Profile 2"),
            "and the recipe graph on screen shows it"
        );
    }

    /// **A rectangle lofted to a circle refuses in its author's words**:
    /// Properties and the pane's own reads rows name the two profiles
    /// alike, the circle is given no vertices to count, and nothing is
    /// offered that would build a twisted loft. Red where a section is
    /// said by the kernel's index, or the circle's two arcs are counted.
    #[test]
    fn a_rectangle_lofted_to_a_circle_refuses_by_the_profiles_names() {
        let mut driver = Driver::start(
            common::tempdir("drive-loft-mismatch").join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        driver.resize(egui::vec2(2400.0, 1600.0));
        for shape in ["Add rectangle loop", "Add circle loop"] {
            driver.click("Add", 0).expect("the menu opens");
            driver
                .click("New profile", 0)
                .expect("the profile is added");
            driver.settle().expect("settles");
            driver.click(shape, 0).expect("the loop is added");
            driver.settle().expect("settles");
        }
        driver.click("Add", 0).expect("the menu opens");
        driver.click("Loft tool…", 0).expect("the tool opens");
        driver.settle().expect("settles");
        let boxes: Vec<egui::Pos2> = ["Profile 1", "Profile 2"]
            .into_iter()
            .map(|label| {
                driver
                    .screen()
                    .iter()
                    .filter(|landed| landed.text == label)
                    .find_map(|landed| landed.visible().map(|rect| rect.center()))
                    .expect("the profile's graph box is on screen")
            })
            .collect();
        for at in boxes {
            driver
                .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                .expect("the profile is picked");
            driver.settle().expect("settles");
        }
        driver.click("Commit loft", 0).expect("the loft lands");
        driver.settle().expect("settles");
        let session = driver.session();
        let Selection::Node(loft) = session.selection() else {
            panic!("the loft is selected: {:?}", session.selection())
        };
        let evaluation = session.evaluation().expect("a landed run");
        let error = evaluation.node_error(*loft).expect("the loft refuses");
        let doc = session.doc();
        let headline: String = error
            .failure(doc, pncad::document::Speaker::of(doc))
            .headline(pncad::geom_core::Notation::CANONICAL)
            .runs()
            .iter()
            .map(|run| match run {
                pncad::document::Run::Mention(mention) => mention
                    .node()
                    .and_then(|node| node.label())
                    .expect("a labelled profile")
                    .to_string(),
                pncad::document::Run::Words(words) => words.clone(),
                other => panic!("a run by tag or told: {other:?}"),
            })
            .collect();
        assert_eq!(
            headline,
            "a loft joins its sections vertex by vertex, in order from where each outline \
             starts, but Profile 1 has 4 vertices and Profile 2 is a circle, with no vertices \
             of its own to join them to. Recourse: write Profile 2 as a split circle of 4 \
             arcs, turned to start where it should join the start of Profile 1"
        );
        // The viewport's card paints the same sentence, so each surface
        // is told by where it stands.
        let viewport = driver.viewport().expect("the viewport is drawn");
        let sentences: Vec<(bool, &str)> = driver
            .screen()
            .iter()
            .filter(|landed| landed.text.contains("vertex by vertex"))
            .map(|landed| {
                let at = landed.visible().expect("the sentence is on screen");
                (viewport.contains_rect(at), landed.text.as_str())
            })
            .collect();
        let in_properties = format!("Loft 1 failed: {headline}");
        assert_eq!(
            sentences,
            [(false, in_properties.as_str()), (true, headline.as_str())],
            "Properties, then the card"
        );
    }

    /// **A failed feature takes away its own picture and no other's**
    /// — the replay of `work/chrome/a-failed-feature-hides-every-later-edit.md`.
    /// A revolve that refuses (its axis point's x written 0, so the axis
    /// is the profile's own y axis, across the semicircle) leaves its
    /// copy undrawn; a second revolve of the same profile, its heading
    /// written 0, so the axis runs along the semicircle's diameter, is
    /// the sphere, and it is drawn and picked. Before, the first
    /// failure refused the whole index and the sphere never reached the
    /// picture.
    ///
    /// Over the slow-set bar, but `app`-gated, which the slow-set name
    /// check cannot see
    /// (`work/green/the-slow-set-name-check-cannot-see-app-feature-tests.md`).
    #[test]
    fn a_failed_revolve_does_not_hide_the_sphere_revolved_after_it() {
        let mut driver = started("drive-partial-picture");
        driver.resize(egui::vec2(2400.0, 1600.0));
        driver.click("New…", 0).expect("the new-document form");
        driver.click("document name", 0).expect("the name field");
        driver.type_text("ball").expect("typed");
        driver.click("Create document", 0).expect("created");
        driver.settle().expect("settles");
        driver.click("Add", 0).expect("the menu opens");
        driver
            .click("New profile", 0)
            .expect("the profile is added");
        driver.settle().expect("settles");
        // A half disc on the x axis: a path loop's blank row made an
        // `at`, an arc picked after it (to the leg `+x` off the origin,
        // bulged to a semicircle), and a line picked after that, which
        // is placed on the start.
        driver
            .click("Add path loop", 0)
            .expect("the path loop's blank row");
        driver.settle().expect("settles");
        let pick = |driver: &mut Driver, add: Option<usize>, verb: &str| {
            if let Some(after) = add {
                driver.click("☰", after).expect("the row's menu");
                driver.settle().expect("settles");
                driver
                    .click("Insert step after", 0)
                    .expect("a blank row added");
                driver.settle().expect("settles");
            }
            driver
                .click("pick a verb", 0)
                .expect("the blank row's verbs");
            driver.settle().expect("settles");
            driver.click(verb, 0).expect("the verb picked");
            driver.settle().expect("settles");
        };
        pick(&mut driver, None, "start at");
        pick(&mut driver, Some(0), "arc");
        driver.click("0.5", 0).expect("the arc's bulge");
        driver.type_text("1").expect("typed");
        driver
            .key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        driver.settle().expect("settles");
        // The line is placed a quarter turn off the arc's end and as
        // long as its chord, which is the start: it closes on it.
        pick(&mut driver, Some(1), "line to");
        assert!(
            driver.shows("Start (close)"),
            "the line placed off the arc's end closes on the start"
        );
        for slot in [SlotId::Origin(Axis3::X), SlotId::AxisHeading] {
            // The strip has the last node made in view; all of it, then.
            driver.click("Fit", 0).expect("the graph's Fit");
            driver.settle().expect("settles");
            // The profile's name on screen, by its label.
            let row = driver
                .screen()
                .iter()
                .filter(|landed| landed.text == "Profile 1")
                .find_map(|landed| landed.visible().map(|rect| rect.center()))
                .expect("the profile's graph box is on screen");
            driver
                .click_at(row, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                .expect("the profile is selected");
            driver.settle().expect("settles");
            let selected = |driver: &Driver| match driver.session().selection() {
                Selection::Node(node) => *node,
                other => panic!("a node is selected: {other:?}"),
            };
            selected(&driver);
            driver.click("Revolve", 0).expect("the profile is revolved");
            driver.settle().expect("settles");
            let revolve = selected(&driver);
            let row = viewer::props::slot_rows(driver.session().doc(), revolve)
                .into_iter()
                .find(|row| row.slot == slot)
                .expect("the revolve's row");
            // The slot's field is the run just right of its label, on
            // the label's line (`slot_group_ui`'s scalar row).
            let label = driver
                .screen()
                .iter()
                .filter(|landed| landed.text == row.label)
                .find_map(|landed| landed.visible())
                .unwrap_or_else(|| panic!("the {:?} row's label is on screen", row.label));
            let field = driver
                .screen()
                .iter()
                .filter_map(|landed| landed.visible())
                .filter(|rect| {
                    rect.left() > label.right() && (rect.center().y - label.center().y).abs() < 4.0
                })
                .min_by(|a, b| a.left().total_cmp(&b.left()))
                .expect("the slot's field, right of its label")
                .center();
            driver
                .click_at(
                    field,
                    egui::PointerButton::Primary,
                    egui::Modifiers::NONE,
                    1,
                )
                .expect("the slot's field");
            driver.type_text("0").expect("typed");
            driver
                .key(egui::Key::Enter, egui::Modifiers::NONE)
                .expect("entered");
            driver.settle().expect("settles");
        }

        let rows = driver.session().node_rows();
        let said: Vec<String> = rows
            .iter()
            .map(|row| format!("{} {:?}", viewer::nodes::spelled(&row.spoken), row.status))
            .collect();
        let row = |label: &str| {
            rows.iter()
                .find(|row| viewer::nodes::spelled(&row.spoken) == label)
                .unwrap_or_else(|| panic!("a {label} row: {said:#?}"))
        };
        assert!(
            matches!(
                row("Revolve 1").status,
                viewer::nodes::RowStatus::Failed { .. }
            ),
            "the first revolve fails: {said:#?}"
        );
        assert!(
            matches!(row("Revolve 2").status, viewer::nodes::RowStatus::Ok),
            "the second is the sphere: {said:#?}"
        );
        let (doc, _) = driver.session().landed_pair().expect("landed");
        // Each revolve lands unplaced and is drawn itself.
        let copies: Vec<_> =
            viewer::world::drawn_nodes(doc, &viewer::world::RunStanding::healthy())
                .into_iter()
                .filter(|&node| {
                    matches!(doc.node(node), Some(pncad::document::Node::Revolve { .. }))
                })
                .collect();
        assert_eq!(copies.len(), 2, "both revolves are drawn: {said:#?}");
        let index = driver
            .index()
            .expect("the index builds over the failed copy");
        assert_eq!(
            index
                .undrawn()
                .iter()
                .map(|copy| copy.node())
                .collect::<Vec<_>>(),
            vec![copies[0]],
            "the failed revolve's copy, and only it, is undrawn"
        );
        assert!(
            !index.ids_of_node(copies[1]).is_empty(),
            "the sphere's copy is indexed"
        );
        assert!(
            driver.scene().stats().triangles > 0,
            "and the sphere is on screen"
        );
        assert_eq!(
            driver.index_badge(),
            None,
            "the graph's FAILED row is the notice; the toolbar adds none"
        );
        // The document's first body was the first revolve at its
        // default axis, which the camera was fitted to before its axis
        // was written across the profile.
        driver.click("Zoom to fit", 0).expect("the sphere framed");
        driver.settle().expect("settles");
        let centre = driver.in_viewport(0.5, 0.5).expect("the viewport");
        driver
            .click_at(
                centre,
                egui::PointerButton::Primary,
                egui::Modifiers::NONE,
                1,
            )
            .expect("clicked");
        driver.settle().expect("settles");
        match driver.session().selection() {
            viewer::session::Selection::Face(face) => {
                assert_eq!(face.node, copies[1], "the pick lands on the sphere");
            }
            other => panic!("a click on the sphere picks a face of it: {other:?}"),
        }
    }

    /// **A click that meets nothing while a tool is open says so**: the
    /// boolean tool takes no pick from the ground around the plate, and
    /// the line says that rather than leaving `no picks yet` as the only
    /// answer to the click.
    #[test]
    fn a_click_on_nothing_with_a_tool_open_says_no_pick_was_taken() {
        let mut driver = started("drive-missed-pick");
        driver.click("Combine", 0).expect("the menu opens");
        driver.settle().expect("settles");
        driver.click("Boolean tool…", 0).expect("the tool opens");
        driver.settle().expect("settles");
        let corner = driver.in_viewport(0.02, 0.02).expect("the viewport");
        driver
            .click_at(
                corner,
                egui::PointerButton::Primary,
                egui::Modifiers::NONE,
                1,
            )
            .expect("clicked");
        driver.settle().expect("settles");
        assert!(
            driver.shows("none picked"),
            "the premise: the click took nothing"
        );
        assert!(
            driver.shows("boolean tool: nothing under the cursor — no pick taken"),
            "the miss is said on the line: {}",
            driver.dump()
        );
    }

    /// **The picture is the window's**: as many pixels as the window
    /// has, and inside the viewport the startup part is drawn — the
    /// pane's pixels are not all the ground it is painted on.
    #[test]
    fn a_picture_shows_the_window_with_the_part_drawn() {
        let driver = started("drive-picture");
        let (device, queue) = pollster::block_on(viewer::app::drive::picture_device())
            .expect("a device to render on");
        let picture = driver.picture(&device, &queue).expect("the window renders");
        let window = driver.window();
        assert_eq!(
            picture.size,
            [window.x as u32, window.y as u32],
            "one pixel per point at the driver's scale"
        );
        let viewport = driver.viewport().expect("the viewport was drawn");
        let pixel = |x: f32, y: f32| {
            let at = (y as usize * picture.size[0] as usize + x as usize) * 4;
            &picture.rgba[at..at + 4]
        };
        // The corner is ground: the startup view frames the part with
        // a margin around it.
        let ground = pixel(viewport.left() + 2.0, viewport.top() + 2.0);
        let (mut drawn, mut all) = (0_usize, 0_usize);
        for y in (viewport.top() as u32..viewport.bottom() as u32).step_by(4) {
            for x in (viewport.left() as u32..viewport.right() as u32).step_by(4) {
                all += 1;
                if pixel(x as f32, y as f32) != ground {
                    drawn += 1;
                }
            }
        }
        assert!(
            drawn * 10 > all,
            "the startup part covers more than a tenth of the viewport: {drawn} of {all} \
             sampled pixels are not the ground"
        );
    }

    #[test]
    fn a_label_not_on_screen_is_refused_with_what_was_meant() {
        let mut driver = started("drive-refusal");
        match driver.click("add", 0) {
            Err(DriveError::NotOnScreen { shown, near, .. }) => {
                assert_eq!(shown, 0, "labels match exactly, case included");
                assert!(
                    near.iter().any(|label| label == "Add"),
                    "the refusal names the label it was near: {near:?}"
                );
            }
            other => panic!("a mis-cased label was not refused: {other:?}"),
        }
        assert!(
            matches!(
                driver.find("Add", 1),
                Err(DriveError::NotOnScreen { shown: 1, .. })
            ),
            "a second painting of a label painted once is not on screen"
        );
    }
}

/// Review rows for PR 6239: the miss notice's negative and lifetime
/// halves, which the PR's own row does not pin.
#[cfg(feature = "app")]
mod missed_pick_bounds {
    use crate::common;
    use viewer::app::drive::Driver;

    fn started(label: &str) -> Driver {
        let tol = pncad::tolerance::witness();
        let (plate, _) = viewer::scene::plate_with_hole(tol).expect("the plate authors");
        Driver::start_on(common::tempdir(label).join("prefs.toml"), tol, Some(plate))
            .expect("the app starts")
    }

    fn vclick(driver: &mut Driver, fx: f32, fy: f32) {
        let at = driver.in_viewport(fx, fy).expect("the viewport");
        driver
            .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        driver.settle().expect("settles");
    }

    /// **With no tool open a miss stays quiet**: it is a deselect.
    #[test]
    fn a_miss_with_no_tool_open_says_nothing() {
        let mut driver = started("missed-pick-no-tool");
        vclick(&mut driver, 0.02, 0.02);
        assert!(
            !driver.dump().contains("no pick taken"),
            "{}",
            driver.dump()
        );
    }

    /// **The miss names what the tool's pick kind did not find**: under
    /// the blend tool, which picks edges only, a click on the plate's
    /// material away from every edge met a face, not nothing.
    #[test]
    fn an_edges_only_tool_says_no_edge_was_under_the_cursor() {
        let mut driver = started("missed-pick-blend");
        driver.click("Reshape", 0).expect("the menu opens");
        driver.settle().expect("settles");
        driver.click("Blend tool…", 0).expect("the tool opens");
        driver.settle().expect("settles");
        vclick(&mut driver, 0.35, 0.5);
        let dump = driver.dump();
        assert!(
            dump.contains("blend tool: no edge under the cursor — no pick taken"),
            "{dump}"
        );
        assert!(!dump.contains("nothing under the cursor"), "{dump}");
    }

    /// **The viewport does not move while a tool talks**: a miss puts
    /// the tool's line on the status strip and a pick takes it away
    /// again, and neither moves the viewport, so the next click lands
    /// where the picture said it would.
    #[test]
    fn a_tool_line_coming_and_going_leaves_the_viewport_where_it_was() {
        let mut driver = started("steady-viewport");
        driver.click("Combine", 0).expect("the menu opens");
        driver.settle().expect("settles");
        driver.click("Boolean tool…", 0).expect("the tool opens");
        driver.settle().expect("settles");
        let before = driver.viewport().expect("the viewport was drawn");
        vclick(&mut driver, 0.02, 0.02);
        let dump = driver.dump();
        assert!(dump.contains("no pick taken"), "the premise: {dump}");
        assert_eq!(
            driver.viewport(),
            Some(before),
            "the tool's line appearing moved the viewport: {dump}"
        );
        // Beside the plate's central hole, on its material.
        vclick(&mut driver, 0.35, 0.5);
        let dump = driver.dump();
        assert!(
            dump.contains("member 1: the copy of "),
            "the premise: {dump}"
        );
        assert!(!dump.contains("no pick taken"), "the pick retired the line");
        assert_eq!(
            driver.viewport(),
            Some(before),
            "the pick, and the line going, moved the viewport: {dump}"
        );
    }

    /// **Closing the tool retires its miss**: once the boolean tool is
    /// cancelled, nothing on screen says it took no pick.
    #[test]
    fn closing_the_tool_retires_its_miss() {
        let mut driver = started("missed-pick-close");
        driver.click("Combine", 0).expect("the menu opens");
        driver.settle().expect("settles");
        driver.click("Boolean tool…", 0).expect("the tool opens");
        driver.settle().expect("settles");
        vclick(&mut driver, 0.02, 0.02);
        assert!(driver.dump().contains("no pick taken"), "the premise");
        driver.click("Cancel", 0).expect("the tool closes");
        driver.settle().expect("settles");
        let dump = driver.dump();
        assert!(!dump.contains("no pick taken"), "{dump}");
    }

    /// **Repeated misses say it once, and a pick retires it**: the line
    /// carries one telling however many misses, and the click that
    /// seats something clears it.
    #[test]
    fn repeated_misses_say_it_once_and_a_pick_retires_it() {
        let mut driver = started("missed-pick-repeat");
        driver.click("Combine", 0).expect("the menu opens");
        driver.settle().expect("settles");
        driver.click("Boolean tool…", 0).expect("the tool opens");
        driver.settle().expect("settles");
        vclick(&mut driver, 0.02, 0.02);
        vclick(&mut driver, 0.03, 0.03);
        vclick(&mut driver, 0.04, 0.02);
        let dump = driver.dump();
        assert_eq!(dump.matches("no pick taken").count(), 1, "{dump}");
        // Beside the plate's central hole, on its material.
        vclick(&mut driver, 0.35, 0.5);
        let dump = driver.dump();
        // A pick on the plate's copy seats the copy (Ev, PR 6353).
        assert!(
            dump.contains("member 1: the copy of "),
            "the premise: {dump}"
        );
        assert!(!dump.contains("no pick taken"), "{dump}");
    }
}

/// **The inspector's surfaces, driven at 1400 × 900**: what the Place
/// tool says of the selection, and what selecting a variable moves.
#[cfg(feature = "app")]
mod inspector_surfaces {
    use crate::common;
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    /// An empty document's driver at 1400 × 900, settled.
    fn empty(label: &str) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("starts");
        d.resize(egui::vec2(1400.0, 900.0));
        d.settle().expect("settles");
        d
    }

    /// A rectangle profile revolved through the chrome; the revolve.
    fn revolved(d: &mut Driver) -> pncad::document::RecipeNodeId {
        d.click("Add", 0).expect("the Add menu");
        d.click("New profile", 0).expect("New profile");
        d.settle().expect("settles");
        d.click("Add rectangle loop", 0).expect("a loop");
        d.settle().expect("settles");
        d.click("Revolve", 0).expect("Revolve");
        d.settle().expect("settles");
        match d.session().selection() {
            Selection::Node(node) => *node,
            other => panic!("the revolve is selected: {other:?}"),
        }
    }

    /// **The Place tool opened on a node does not spell its tag**
    /// (GUI-DESIGN G4): the line naming what the placement is into
    /// says the space by its node's label.
    #[test]
    fn the_place_tool_does_not_spell_the_selected_nodes_tag() {
        let mut d = empty("inspector-place-tag");
        let revolve = revolved(&mut d);
        let tag = test_utils::refusal::tag(revolve.0.digest());
        d.click("Assemble", 0).expect("the Assemble menu");
        d.click("Place…", 0).expect("the Place tool");
        d.settle().expect("settles");
        let offer = (d.screen().iter())
            .map(|landed| landed.text.clone())
            .find(|text| text.starts_with("Place Revolve 1 into"))
            .expect("the tool opened on the revolve offers it");
        assert!(!offer.contains(&tag), "tag {tag} in {offer}");
        d.click(&offer, 0).expect("the offer");
        d.settle().expect("settles");
        assert!(
            matches!(d.session().selection(), Selection::Node(n) if *n != revolve),
            "the premise: the press placed it, and the placement is selected"
        );
        let dump = d.dump();
        assert!(dump.contains("editing the copy of Revolve 1."), "{dump}");
        assert!(!dump.contains(&tag), "tag {tag} in plain view: {dump}");
    }

    /// **Selecting a variable by its row moves no row of the
    /// Variables pane**: the selected variable is renamed in the
    /// inspector, not under its row.
    #[test]
    fn selecting_a_variable_by_its_row_does_not_move_the_pane() {
        let mut d = empty("inspector-var-row");
        d.click("New variable…", 0).expect("the form");
        d.settle().expect("settles");
        d.click("name", 0).expect("the name field");
        d.type_text("t").expect("types");
        d.settle().expect("settles");
        d.click("length", 0).expect("a length");
        d.settle().expect("settles");
        d.click("Create variable", 0).expect("declares");
        d.settle().expect("settles");
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("lets the field go");
        d.settle().expect("settles");
        d.click("Add", 0).expect("the Add menu");
        d.click("New profile", 0).expect("New profile");
        d.settle().expect("settles");
        let before = d.find("Variables", 0).expect("the pane's heading");
        d.click("t = ", 0).expect("t's row");
        d.settle().expect("settles");
        assert!(matches!(d.session().selection(), Selection::Variable(_)));
        let after = d.find("Variables", 0).expect("the pane's heading");
        assert!(
            (after.y - before.y).abs() < 1.0,
            "the pane moved: {before:?} -> {after:?}"
        );
    }
}

/// **The inspector under a pointer and in a narrow pane**: what a
/// refusal arriving moves, what a narrow pane shows of Delete, and what
/// an open path's sweep says.
#[cfg(feature = "app")]
mod inspector_holds {
    use crate::common;
    use viewer::app::drive::Driver;

    fn empty(label: &str, size: egui::Vec2) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("starts");
        d.resize(size);
        d.settle().expect("settles");
        d
    }

    fn profile_with(d: &mut Driver, loop_button: &str) {
        d.click("Add", 0).expect("Add");
        d.click("New profile", 0).expect("New profile");
        d.settle().expect("settles");
        d.click(loop_button, 0).expect("a loop");
        d.settle().expect("settles");
    }

    /// The centre of the first visible run right of `label` on its line.
    fn right_of(d: &Driver, label: &str) -> egui::Pos2 {
        let at = d.find(label, 0).expect("the label");
        d.screen()
            .iter()
            .filter_map(|l| Some((l.visible()?, l.text.clone())))
            .filter(|(r, t)| {
                (r.center().y - at.y).abs() < 6.0
                    && r.center().x > at.x + 5.0
                    && !t.trim().is_empty()
            })
            .min_by(|(a, _), (b, _)| a.center().x.total_cmp(&b.center().x))
            .map(|(r, _)| r.center())
            .expect("a run right of the label")
    }

    /// The run painted exactly `text`, nth, whole: its allocated rect
    /// and the part of it on screen.
    fn painted(d: &Driver, text: &str) -> (egui::Rect, Option<egui::Rect>) {
        let run = d
            .screen()
            .iter()
            .find(|l| l.text == text)
            .unwrap_or_else(|| panic!("{text} painted: {}", d.dump_all()));
        (run.allocated, run.visible())
    }

    /// **A refusal arriving in a profile row moves no control under the
    /// pointer** (`pane::hold`, PR 9033): the row's refused sentence
    /// arrives under the row, above the loop's `Clear`, where the
    /// pointer rests. The row's doors open from its handle, so no door
    /// line stands under it.
    #[test]
    fn a_refusal_in_a_profile_row_moves_no_control_under_the_pointer() {
        let mut d = empty("rev-d-hold-profile", egui::vec2(1400.0, 900.0));
        profile_with(&mut d, "Add rectangle loop");
        let width = right_of(&d, "width = ");
        d.click_at(
            width,
            egui::PointerButton::Primary,
            egui::Modifiers::default(),
            1,
        )
        .expect("the width field");
        d.key(
            egui::Key::A,
            egui::Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            },
        )
        .expect("select all");
        // The pointer on the loop's `Clear`, under the row.
        let clear = d.find("Clear", 0).expect("the loop's Clear");
        d.move_to(clear);
        d.settle().expect("settles");
        let before = d.find("Clear", 0).expect("still there");
        d.type_text("zz").expect("types");
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("commits");
        assert!(
            d.dump().contains("zz"),
            "premise: the refused text stands\n{}",
            d.dump()
        );
        let after = d.find("Clear", 0).expect("the Clear, after");
        assert!(
            (after.y - before.y).abs() <= 1.0,
            "the control under the pointer stayed put: {before:?} -> {after:?}\n{}",
            d.dump()
        );
    }

    /// **the re-rested hold drive can go
    /// red.** [`a_refusal_in_a_profile_row_moves_no_control_under_the_pointer`]
    /// checks only that `Clear` stays put and that `zz` stands; it
    /// passes as well if no sentence ever arrives between the row and
    /// `Clear`. Here the same refusal is committed twice: once with the
    /// pointer on the row's own `width = ` label (above what arrives,
    /// so nothing is held), where `Clear` must move down — the sentence
    /// arrives between them — and once with the pointer on `Clear`,
    /// where it must not.
    #[test]
    fn the_profile_row_refusal_arrives_above_clear_and_is_held_only_under_the_pointer() {
        let shift = |rest_on: &str| -> f32 {
            let mut d = empty("rev6-hold-profile", egui::vec2(1400.0, 900.0));
            profile_with(&mut d, "Add rectangle loop");
            let width = right_of(&d, "width = ");
            let rest = d.find(rest_on, 0).expect("the resting place");
            d.click_at(
                width,
                egui::PointerButton::Primary,
                egui::Modifiers::default(),
                1,
            )
            .expect("the width field");
            d.key(
                egui::Key::A,
                egui::Modifiers {
                    ctrl: true,
                    command: true,
                    ..Default::default()
                },
            )
            .expect("select all");
            d.move_to(rest);
            d.settle().expect("settles");
            let before = d.find("Clear", 0).expect("the loop's Clear");
            d.type_text("zz").expect("types");
            d.key(egui::Key::Enter, egui::Modifiers::NONE)
                .expect("commits");
            assert!(d.dump().contains("zz"), "premise: {}", d.dump());
            let after = d.find("Clear", 0).expect("the Clear, after");
            eprintln!(
                "rest on {rest_on}: Clear {before:?} -> {after:?}\n{}",
                d.dump()
            );
            after.y - before.y
        };
        let unheld = shift("width = ");
        assert!(
            unheld > 1.0,
            "control: with the pointer above it, Clear moves down as the row's \
             sentence arrives between them (moved {unheld})"
        );
        let held = shift("Clear");
        assert!(
            held.abs() <= 1.0,
            "with the pointer on it, Clear stays put (moved {held})"
        );
    }

    /// Type `text` in the rectangle's width field, then press the button
    /// `label` and let go of it, each on a frame of its own as a hand
    /// does, with frames between. The press is what lands the text.
    fn typed_then_pressed(d: &mut Driver, text: &str, label: &str) {
        let width = right_of(d, "width = ");
        d.click_at(
            width,
            egui::PointerButton::Primary,
            egui::Modifiers::NONE,
            1,
        )
        .expect("the width field");
        d.key(
            egui::Key::A,
            egui::Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            },
        )
        .expect("select all");
        d.type_text(text).expect("types");
        let at = d.find(label, 0).expect("the button");
        d.rest_at(at);
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        d.step(vec![button(true)]);
        d.step(vec![]);
        d.step(vec![]);
        let held = d.find(label, 0).expect("the button, held");
        assert!(
            (held.y - at.y).abs() <= 1.0,
            "the button pressed stays put: {at:?} -> {held:?}"
        );
        d.step(vec![button(false)]);
        d.settle().expect("settles");
    }

    /// **The press that lands a typed number presses the button too**,
    /// where the release comes frames later: the number is written and
    /// the button does what it says. Red where the button greys while the
    /// number lands. (That nothing drawn above it renames it is
    /// `in_ids_of_its_own`'s, held by its own unit test.)
    #[test]
    fn a_press_that_lands_a_typed_number_presses_the_button_under_it() {
        let mut d = empty("drive-press-lands", egui::vec2(1400.0, 900.0));
        profile_with(&mut d, "Add rectangle loop");
        let steps = d.session().history().len();
        typed_then_pressed(&mut d, "20 mm", "Draw on…");
        let dump = d.dump();
        assert_eq!(
            d.session().history().len(),
            steps + 1,
            "the number landed: {dump}"
        );
        assert!(
            d.shows("Cancel"),
            "and the tool the button opens is open: {dump}"
        );
    }

    /// The same where the text is refused, whose sentence arrives above
    /// the button as it is pressed.
    #[test]
    fn a_press_that_refuses_typed_text_presses_the_button_under_it() {
        let mut d = empty("drive-press-refuses", egui::vec2(1400.0, 900.0));
        profile_with(&mut d, "Add rectangle loop");
        typed_then_pressed(&mut d, "zz", "Clear");
        let dump = d.dump();
        assert!(
            !d.shows("width = "),
            "the loop is cleared by the press: {dump}"
        );
    }

    /// **A slot row's refused note is a block of its own**
    /// (`pane::hold`), so the fold under an extrude's distance row is
    /// held when a refusal arrives above it.
    #[test]
    fn a_refusal_in_a_slot_row_moves_no_fold_under_the_pointer() {
        let mut d = empty("rev-d-hold-slot", egui::vec2(1400.0, 900.0));
        profile_with(&mut d, "Add rectangle loop");
        d.click("Extrude", 0).expect("extrude");
        d.settle().expect("settles");
        let field = right_of(&d, "distance");
        d.click_at(
            field,
            egui::PointerButton::Primary,
            egui::Modifiers::default(),
            1,
        )
        .expect("the distance field");
        d.key(
            egui::Key::A,
            egui::Modifiers {
                ctrl: true,
                command: true,
                ..Default::default()
            },
        )
        .expect("select all");
        let fold = d.find("Reads (Profile 1)", 0).expect("the Reads fold");
        d.move_to(fold);
        d.settle().expect("settles");
        let before = d.find("Reads (Profile 1)", 0).expect("still there");
        d.type_text("zz").expect("types");
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("commits");
        let after = d.find("Reads (Profile 1)", 0).expect("the fold, after");
        assert!(
            (after.y - before.y).abs() <= 1.0,
            "the fold under the pointer stayed put: {before:?} -> {after:?}\n{}",
            d.dump()
        );
    }

    /// **The selection's Delete is whole in a narrow pane**: it is in
    /// the pane's scroll, so a Delete wider than the pane can be
    /// scrolled to rather than cut at the pane's edge.
    #[test]
    fn the_selections_delete_is_whole_in_a_narrow_pane() {
        let mut d = empty("rev-d-s5", egui::vec2(1400.0, 900.0));
        profile_with(&mut d, "Add rectangle loop");
        d.click("Revolve", 0).expect("revolve");
        d.settle().expect("settles");
        // The strip has the revolve in view; its profile is above it.
        d.click("Fit", 0).expect("the graph's Fit");
        d.settle().expect("settles");
        d.click("Profile 1", 0).expect("the profile's box");
        d.settle().expect("settles");
        d.resize(egui::vec2(600.0, 900.0));
        d.settle().expect("settles");
        let label = "Delete and 1 dependent feature";
        let (whole, shown) = painted(&d, label);
        let shown = shown.unwrap_or(egui::Rect::NOTHING);
        assert!(
            shown.width() + 1.0 >= whole.width(),
            "{label} is whole on screen: {shown:?} of {whole:?}\n{}",
            d.dump_all()
        );
    }

    /// **A new profile whose only loop is an open path greys Extrude
    /// with the editor's own reason**, not "no loop yet".
    #[test]
    fn an_open_path_only_profile_greys_the_sweep_with_the_editors_reason() {
        let mut d = empty("rev-d-s2", egui::vec2(1400.0, 900.0));
        profile_with(&mut d, "Add path loop");
        assert!(
            d.dump().contains("loop 0 is not closed"),
            "premise: {}",
            d.dump()
        );
        d.hover("Extrude", 0).expect("the inspector's Extrude");
        let dump = d.dump();
        assert!(
            !dump.contains("the profile has no loop yet"),
            "Extrude says the editor's reason, not no loop: {dump}"
        );
    }
}

/// The inspector's doors, driven: where they stand as the range state
/// arrives, and in short windows.
#[cfg(feature = "app")]
mod inspector_doors {
    use crate::common;
    use viewer::app::drive::Driver;

    fn empty(label: &str, size: egui::Vec2) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("starts");
        d.resize(size);
        d.settle().expect("settles");
        d
    }

    fn profile_with(d: &mut Driver, loop_button: &str) {
        d.click("Add", 0).expect("Add");
        d.click("New profile", 0).expect("New profile");
        d.settle().expect("settles");
        d.click(loop_button, 0).expect("a loop");
        d.settle().expect("settles");
    }

    /// The `…` painted on `label`'s line.
    fn doors_on(d: &Driver, label: &str) -> egui::Pos2 {
        let at = d.find(label, 0).expect("the label");
        d.screen()
            .iter()
            .filter_map(|l| Some((l.visible()?, l.text.clone())))
            .filter(|(r, t)| t == "…" && (r.center().y - at.y).abs() < 8.0)
            .map(|(r, _)| r.center())
            .next()
            .unwrap_or_else(|| panic!("the doors on {label}'s line: {}", d.dump()))
    }

    /// **A used `range…` door's state, arriving on its row, moves none
    /// of the row's doors**, in a wide window and a narrow one: the `…`
    /// the person opened it from stands where it stood.
    #[test]
    fn a_range_state_arriving_on_its_row_moves_no_door() {
        let mut report = Vec::new();
        for width in [1400.0_f32, 1000.0, 800.0] {
            let mut d = empty(&format!("rev2-range-{width}"), egui::vec2(width, 900.0));
            profile_with(&mut d, "Add rectangle loop");
            d.click("Extrude", 0).expect("extrude");
            d.settle().expect("settles");
            let before = doors_on(&d, "distance");
            let dump_before = d.dump();
            d.click_at(
                before,
                egui::PointerButton::Primary,
                egui::Modifiers::default(),
                1,
            )
            .expect("opens the doors");
            d.click("range…", 0).expect("the range door");
            d.settle().expect("settles");
            d.move_to(before);
            d.settle().expect("settles");
            let after = doors_on(&d, "distance");
            report.push(format!(
                "width {width}: … {before:?} -> {after:?}\nBEFORE\n{dump_before}\nAFTER\n{}",
                d.dump()
            ));
            if (after.x - before.x).abs() > 1.0 || (after.y - before.y).abs() > 1.0 {
                panic!("the doors moved:\n{}", report.join("\n"));
            }
        }
        println!("{}", report.join("\n"));
    }

    /// **The inspector draws in a short window**, 450 and 350 px high,
    /// with an extrude selected, and its distance row's doors open and
    /// close there. It asserts nothing of the layout: what it holds is
    /// that the frames paint, which every painted frame's tag check
    /// reads too.
    #[test]
    fn the_inspector_draws_in_a_short_window() {
        for height in [450.0_f32, 350.0] {
            let mut d = empty(&format!("rev2-short-{height}"), egui::vec2(1400.0, 900.0));
            profile_with(&mut d, "Add rectangle loop");
            d.click("Extrude", 0).expect("extrude");
            d.settle().expect("settles");
            d.resize(egui::vec2(1400.0, height));
            d.settle().expect("settles");
            println!("=== {height}: extrude selected\n{}", d.dump_all());
            let doors = doors_on(&d, "distance");
            d.click_at(
                doors,
                egui::PointerButton::Secondary,
                egui::Modifiers::default(),
                1,
            )
            .ok();
            d.key(egui::Key::Escape, egui::Modifiers::NONE).ok();
            println!("=== {height}: after\n{}", d.dump());
        }
    }
}

/// **The document's name and the Checks window**, on the empty
/// document the viewer starts on.
#[cfg(feature = "app")]
mod document_name_and_checks_window {
    use crate::common;
    use viewer::app::drive::Driver;

    /// The empty document the viewer starts on, driven.
    fn started_empty(label: &str) -> Driver {
        Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts")
    }

    /// Where `label` was laid out in the last frame.
    fn landed(driver: &Driver, label: &str) -> egui::Rect {
        driver
            .screen()
            .iter()
            .find(|landed| landed.text == label)
            .unwrap_or_else(|| panic!("{label} is on screen: {}", driver.dump()))
            .allocated
    }

    /// **The name typed at New… is the document's name on the
    /// toolbar** until a save gives it a file.
    #[test]
    fn the_name_typed_at_new_is_shown_on_the_toolbar() {
        let mut driver = started_empty("drive-new-name");
        driver.click("New…", 0).expect("the form opens");
        driver.type_text("  bracket ").expect("the name is typed");
        driver
            .click("Create document", 0)
            .expect("the document is made");
        driver.settle().expect("settles");
        assert!(
            matches!(
                driver.session().backing(),
                viewer::session::Backing::Named(name) if name.as_str() == "bracket"
            ),
            "the session keeps the trimmed name: {:?}",
            driver.session().backing()
        );
        assert!(driver.shows("bracket"), "{}", driver.dump());
        assert!(!driver.shows("untitled"), "{}", driver.dump());
    }

    /// **The Checks window opens below the toolbar**, so the controls a
    /// reader of it reaches for next — Undo above all — stay in reach,
    /// and **Escape closes it** unless a field holds the keyboard.
    #[test]
    fn the_checks_window_sits_below_the_toolbar_and_escape_closes_it() {
        let mut driver = started_empty("drive-checks-window");
        driver
            .click("checks: clear", 0)
            .expect("the badge opens it");
        driver.settle().expect("settles");
        let title = landed(&driver, "Checks");
        for control in ["New…", "Undo", "checks: clear"] {
            let toolbar = landed(&driver, control);
            assert!(
                title.top() > toolbar.bottom(),
                "the window ({title:?}) is drawn below {control} ({toolbar:?})"
            );
        }

        // Escape taken by a field is the field's.
        driver.click("Find a node", 0).expect("the search field");
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("Escape");
        driver.settle().expect("settles");
        assert!(
            driver.shows("Checks"),
            "Escape in a field leaves the window open: {}",
            driver.dump()
        );

        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("Escape");
        driver.settle().expect("settles");
        assert!(
            !driver.shows("Checks"),
            "Escape closes the window: {}",
            driver.dump()
        );
    }

    /// The plate fixture, driven in a 1280×800 window, its first
    /// face picked so Properties shows the feature's `distance` row,
    /// and the Checks window open.
    fn plate_with_checks_open(label: &str) -> Driver {
        let tol = pncad::tolerance::witness();
        let (plate, _) = viewer::scene::plate_with_hole(tol).expect("the plate authors");
        let mut driver =
            Driver::start_on(common::tempdir(label).join("prefs.toml"), tol, Some(plate))
                .expect("the app starts");
        driver.resize(egui::vec2(1280.0, 800.0));
        driver.settle().expect("settles");
        // Beside the plate's central hole, on its material.
        let body = driver.in_viewport(0.35, 0.5).expect("the viewport");
        driver
            .click_at(body, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("picked");
        driver.settle().expect("settles");
        open_checks(&mut driver);
        driver
    }

    fn open_checks(driver: &mut Driver) {
        let badge = driver
            .screen()
            .iter()
            .find(|landed| landed.text.starts_with("checks:"))
            .unwrap_or_else(|| panic!("the checks badge: {}", driver.dump()))
            .text
            .clone();
        driver.click(&badge, 0).expect("the badge opens it");
        driver.settle().expect("settles");
        assert!(driver.shows("Checks"), "the premise: {}", driver.dump());
    }

    /// Where the `distance` row's value is drawn: just past its `=`.
    fn distance_value(driver: &Driver) -> egui::Pos2 {
        let label = landed(driver, "distance");
        let equals = driver
            .screen()
            .iter()
            .find(|landed| {
                landed.text.trim() == "="
                    && landed.allocated.left() > label.right()
                    && (landed.allocated.center().y - label.center().y).abs() < 2.0
            })
            .unwrap_or_else(|| panic!("the distance row's `=`: {}", driver.dump()))
            .allocated;
        egui::pos2(equals.right() + 6.0, equals.center().y)
    }

    fn key(key: egui::Key, pressed: bool) -> egui::Event {
        egui::Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }
    }

    fn button(at: egui::Pos2, button: egui::PointerButton, pressed: bool) -> egui::Event {
        egui::Event::PointerButton {
            pos: at,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }
    }

    /// **An Escape something else takes is not the windows'.** Each
    /// row below is one taker; the Checks window must survive each.
    ///
    /// (a) An open menu: the theme picker's.
    #[test]
    fn escape_closing_a_menu_leaves_checks_open() {
        let mut driver = started_empty("escape-menu");
        open_checks(&mut driver);
        let theme = driver
            .screen()
            .iter()
            .find(|landed| landed.text.starts_with("Theme: "))
            .unwrap_or_else(|| panic!("the theme picker: {}", driver.dump()))
            .text
            .clone();
        driver.click(&theme, 0).expect("the menu opens");
        driver.settle().expect("settles");
        let other = viewer::theme::Theme::ALL[1].name;
        assert!(driver.shows(other), "the premise: {}", driver.dump());
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("Escape");
        driver.settle().expect("settles");
        assert!(
            !driver.shows(other),
            "Escape closes the menu: {}",
            driver.dump()
        );
        assert!(
            driver.shows("Checks"),
            "and only the menu: {}",
            driver.dump()
        );
    }

    /// (b) Refused text standing in a field after Enter: Escape puts
    /// back the value held.
    #[test]
    fn escape_putting_back_refused_text_leaves_checks_open() {
        let mut driver = plate_with_checks_open("escape-refused-text");
        let value = distance_value(&driver);
        driver
            .click_at(
                value,
                egui::PointerButton::Primary,
                egui::Modifiers::NONE,
                1,
            )
            .expect("the field");
        driver.type_text("3 furlongs").expect("typed");
        driver
            .key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("Enter");
        driver.settle().expect("settles");
        assert!(driver.shows("3 furlongs"), "the premise: {}", driver.dump());
        driver
            .key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("Escape");
        driver.settle().expect("settles");
        assert!(
            !driver.shows("3 furlongs"),
            "Escape puts back the value held: {}",
            driver.dump()
        );
        assert!(
            driver.shows("Checks"),
            "and leaves the window open: {}",
            driver.dump()
        );
    }

    /// (c) A value drag, abandoned.
    #[test]
    fn escape_abandoning_a_value_drag_leaves_checks_open() {
        let mut driver = plate_with_checks_open("escape-value-drag");
        let from = distance_value(&driver);
        let to = from + egui::vec2(64.0, 0.0);
        driver.move_to(from);
        driver.step(vec![button(from, egui::PointerButton::Primary, true)]);
        for step in 1..=6 {
            driver.step(vec![egui::Event::PointerMoved(
                from.lerp(to, step as f32 / 6.0),
            )]);
        }
        driver.step(vec![key(egui::Key::Escape, true)]);
        driver.step(vec![key(egui::Key::Escape, false)]);
        driver.step(vec![button(to, egui::PointerButton::Primary, false)]);
        driver.settle().expect("settles");
        assert!(
            driver.shows("Checks"),
            "the Escape that abandoned the drag closed nothing else: {}",
            driver.dump()
        );
        assert!(
            driver
                .session()
                .doc()
                .bit_eq(driver.session().committed_doc()),
            "and the drag was cancelled: no preview is left in the session"
        );
    }

    /// (d) An orbit, a middle drag in the viewport.
    #[test]
    fn escape_during_an_orbit_leaves_checks_open() {
        let mut driver = plate_with_checks_open("escape-orbit");
        let from = driver.in_viewport(0.6, 0.6).expect("the viewport");
        let to = driver.in_viewport(0.7, 0.6).expect("the viewport");
        driver.move_to(from);
        driver.step(vec![button(from, egui::PointerButton::Middle, true)]);
        for step in 1..=4 {
            driver.step(vec![egui::Event::PointerMoved(
                from.lerp(to, step as f32 / 4.0),
            )]);
        }
        driver.step(vec![key(egui::Key::Escape, true)]);
        driver.step(vec![key(egui::Key::Escape, false)]);
        driver.step(vec![button(to, egui::PointerButton::Middle, false)]);
        driver.settle().expect("settles");
        assert!(
            driver.shows("Checks"),
            "an Escape under a held button is the drag's: {}",
            driver.dump()
        );
    }

    /// **A frame's Escape is one, however many presses it holds**: two
    /// in the frame a focused field takes Escape are both the field's.
    #[test]
    fn two_escapes_in_one_frame_are_one_escape() {
        let mut driver = started_empty("escape-twice");
        open_checks(&mut driver);
        driver.click("Find a node", 0).expect("the search field");
        driver.step(vec![
            key(egui::Key::Escape, true),
            key(egui::Key::Escape, false),
            key(egui::Key::Escape, true),
            key(egui::Key::Escape, false),
        ]);
        driver.settle().expect("settles");
        assert!(
            driver.shows("Checks"),
            "the field took the frame's Escape: {}",
            driver.dump()
        );
    }

    /// **Escape closes every floating window** (`app::Floating`), the
    /// question first and alone.
    #[test]
    fn escape_closes_every_floating_window() {
        use viewer::app::Floating;
        let mut driver = started_empty("escape-every-window");
        let text = driver.session().document_text().expect("saves");
        // Saved, so Add part… has a folder to list (it is greyed before
        // the first save).
        driver
            .save(&common::tempdir("escape-every-window-doc").join("doc.pncad"))
            .expect("the document saves");
        assert!(driver.session().path().is_some(), "the premise: saved");
        driver.click("Add", 0).expect("the Add menu opens");
        driver.settle().expect("settles");
        driver
            .click("New profile", 0)
            .expect("an edit the folder keeps");
        driver.settle().expect("settles");
        // Past a fork, which opening the file again does not reach, so
        // that a chosen file asks.
        for step in ["Undo", "Add", "New ring tube"] {
            driver.click(step, 0).expect("clicked");
            driver.settle().expect("settles");
        }
        for window in Floating::ALL {
            match window {
                Floating::Checks => open_checks(&mut driver),
                Floating::Controls => driver.click("Controls", 0).expect("the guide opens"),
                Floating::AddPart => {
                    driver
                        .click("Assemble", 0)
                        .expect("the create bar's Assemble menu opens");
                    driver.settle().expect("settles");
                    driver.click("Add part…", 0).expect("the chooser opens");
                }
                Floating::Leave => driver.in_page().chosen("other.pncad", text.as_bytes()),
            }
            driver.settle().expect("settles");
        }
        // A window's title is painted once by the window; the guide's is
        // also the toolbar button that opens it.
        let painted = |driver: &Driver, title: &str| {
            driver
                .screen()
                .iter()
                .filter(|landed| landed.text == title)
                .count()
        };
        let closed: Vec<usize> = Floating::ALL
            .iter()
            .map(|window| painted(&driver, window.title()))
            .collect();
        // The question first, and nothing with it; then the rest.
        for left in [true, false] {
            driver
                .key(egui::Key::Escape, egui::Modifiers::NONE)
                .expect("Escape");
            driver.settle().expect("settles");
            for (window, open) in Floating::ALL.iter().zip(&closed) {
                let stays = left && *window != Floating::Leave;
                assert_eq!(
                    painted(&driver, window.title()),
                    open - usize::from(!stays),
                    "{window:?}: {}",
                    driver.dump()
                );
            }
        }
    }

    /// **The theme picker says what it picks**, on its face and on
    /// hover, so it does not read as one more status badge.
    #[test]
    fn the_theme_picker_is_labelled_as_one() {
        let mut driver = started_empty("theme-label");
        let face = format!("Theme: {}", viewer::theme::Theme::ALL[0].name);
        assert!(driver.shows(&face), "{}", driver.dump());
        driver.hover(&face, 0).expect("hovered");
        assert!(driver.shows("choose the colour theme"), "{}", driver.dump());
    }

    /// **Every read of Escape in the crate's production code is
    /// `widgets::escape`'s**, which no reader removes the key through.
    ///
    /// What is seen, outside that file and outside test-only items
    /// (`test_utils::source::test_only_extents`): the token `Escape`
    /// (`Key::Escape`, a `use … Key::Escape`, an alias of it), any
    /// `from_name(` call (a key looked up by its spelling), and the
    /// literal `"Escape"` (a key's `name()` compared with it). What is
    /// NOT seen: a key whose identity comes from data at run time (a
    /// binding read from preferences, an event's key compared with a
    /// variable), or one looked up by some other function than
    /// `from_name`.
    #[test]
    fn every_escape_read_is_the_escape_modules() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let home = |site: &String| site.starts_with("widgets/escape.rs:");
        let mut sites = test_utils::source::production_sites(&src, &["Escape", "from_name"]);
        sites.extend(test_utils::source::production_literal_sites(
            &src,
            &["\"Escape\""],
        ));
        let (home_sites, elsewhere): (Vec<String>, Vec<String>) = sites.into_iter().partition(home);
        assert!(
            elsewhere.is_empty(),
            "read Escape through `widgets::escape`: {elsewhere:?}"
        );
        assert!(
            !home_sites.is_empty(),
            "the premise: the escape module reads the key"
        );
    }

    /// **Every floating window is built through `Floating::window`**, so
    /// Escape knows to close it and it keeps below the toolbar: the one
    /// `Window::new` in the crate's production code is that door's.
    ///
    /// It counts the spelling `Window::new`, so a window built through an
    /// alias of the type (`use egui::Window as W; W::new`) or through
    /// another constructor (`Window::from`) is not seen.
    #[test]
    fn every_floating_window_is_built_through_its_door() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let built = test_utils::source::production_sites(&src, &["Window::new"]);
        assert_eq!(
            built.len(),
            1,
            "one `Window::new`, `Floating::window`'s: {built:?}"
        );
        assert!(built[0].starts_with("app.rs:"), "{built:?}");
    }
}

/// **A row of holes cut with an unfused pattern, as an author makes it**
/// (`work/ux/subtracting-a-pattern-takes-only-the-member-clicked.md`,
/// drive 2): a plate, a pin, a `Pattern` of the pin with `fused` off,
/// and the Boolean tool with the plate as the body kept and one pin
/// clicked in the viewport as the body removed. The tool seat is a
/// list seat, so the click reads the pattern whole, never the one member
/// clicked. The cut of every member that the same-space rows in
/// `subtract_tool_seat` assert waits here on the combine's re-target.
#[cfg(feature = "app")]
mod pattern_member_pick {
    use crate::common;
    use pncad::document::{CheckId, Node, RecipeNodeId};
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    /// A click in the viewport at its fractions `(fx, fy)`.
    fn vclick(driver: &mut Driver, fx: f32, fy: f32) {
        let at = driver.in_viewport(fx, fy).expect("the viewport");
        driver
            .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        driver.settle().expect("settles");
    }

    /// **What a click at each point of a grid over the viewport selects**,
    /// with no tool open: `(fx, fy, node, drawn body)` for every point
    /// that met a face. The selection is cleared after each click.
    fn scan(driver: &mut Driver) -> Vec<(f32, f32, RecipeNodeId, u32)> {
        let mut hits = Vec::new();
        for i in 1..12 {
            for j in 1..12 {
                let (fx, fy) = (i as f32 / 12.0, j as f32 / 12.0);
                vclick(driver, fx, fy);
                if let Selection::Face(face) = driver.session().selection() {
                    hits.push((fx, fy, face.node, face.body));
                }
                driver
                    .key(egui::Key::Escape, egui::Modifiers::NONE)
                    .expect("deselect");
            }
        }
        hits
    }

    /// **Type `value` into the field after the `nth` painting of
    /// `label`** on its row (the value run nearest to its right): click
    /// it, select all, type, and enter.
    fn field(driver: &mut Driver, label: &str, nth: usize, value: &str) {
        let screen = driver.screen();
        let at = screen
            .iter()
            .filter(|landed| landed.text == label)
            .filter_map(|landed| landed.visible())
            .nth(nth)
            .unwrap_or_else(|| panic!("{label} is not on screen:\n{}", driver.dump()));
        let to = screen
            .iter()
            .filter_map(|landed| landed.visible())
            .filter(|rect| {
                (rect.center().y - at.center().y).abs() < 3.0 && rect.left() >= at.right()
            })
            .min_by(|a, b| a.left().total_cmp(&b.left()))
            .unwrap_or_else(|| panic!("no field after {label}:\n{}", driver.dump()))
            .center();
        driver
            .click_at(to, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        // Command, not Ctrl: egui's select-all reads `Modifiers::command`
        // (Ctrl on Linux and Windows, ⌘ on macOS), which a bare `CTRL`
        // does not set.
        driver
            .key(egui::Key::A, egui::Modifiers::COMMAND)
            .expect("select all");
        driver.type_text(value).expect("typed");
        driver
            .key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        driver.settle().expect("settles");
    }

    /// Click the first visible painting of `label`: exactly `label`, or
    /// where it ends in `*`, any text starting with the rest (the
    /// scripted driver's rule, `examples/drive.rs`).
    fn click(driver: &mut Driver, label: &str) {
        let at = match label.strip_suffix('*') {
            None => driver.find(label, 0).ok(),
            Some(prefix) => driver
                .screen()
                .iter()
                .filter(|landed| landed.text.starts_with(prefix))
                .find_map(|landed| landed.visible().map(|rect| rect.center())),
        };
        let at = at.unwrap_or_else(|| panic!("{label} is not on screen:\n{}", driver.dump()));
        driver
            .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        driver.settle().expect("settles");
    }

    /// **A plate, and a pin drawn through it on a free profile**: the
    /// plate's extrude, and a point of the viewport the pin is drawn at.
    fn plate_and_pin(driver: &mut Driver) -> (RecipeNodeId, (f32, f32)) {
        click(driver, "Add");
        click(driver, "New profile");
        click(driver, "Add rectangle loop");
        click(driver, "Extrude");
        click(driver, "Add");
        click(driver, "New profile");
        click(driver, "Add circle loop");
        field(driver, "radius = ", 0, "1 mm");
        field(driver, "x = ", 0, "-3 mm");
        click(driver, "Extrude");
        // The inspector's Extrude commits at once and selects the extrude,
        // whose distance is its creation default holding the keyboard, so
        // drawn as the text being edited: found by its row's name.
        field(driver, "distance", 0, "10 mm");
        click(driver, "Zoom to fit");

        // Where the plate and the pin are drawn, found by clicking.
        let plate = driver
            .session()
            .committed_doc()
            .ids()
            .iter()
            .copied()
            .find(|&id| {
                matches!(
                    driver.session().committed_doc().node(id),
                    Some(Node::Extrude { .. })
                )
            })
            .expect("the plate");
        let hits = scan(driver);
        let pin_at = hits
            .iter()
            .find(|hit| hit.2 != plate)
            .unwrap_or_else(|| panic!("the pin is drawn somewhere: {hits:?}"));
        (plate, (pin_at.0, pin_at.1))
    }

    #[test]
    fn a_pin_of_an_unfused_pattern_clicked_as_the_body_removed_reads_every_member() {
        let tol = pncad::tolerance::witness();
        let mut driver = Driver::start(
            common::tempdir("drive-pattern-member-pick").join("prefs.toml"),
            tol,
        )
        .expect("the app starts");
        let (plate, pin_at) = plate_and_pin(&mut driver);
        click(&mut driver, "Combine");
        click(&mut driver, "Pattern tool…");
        vclick(&mut driver, pin_at.0, pin_at.1);
        click(&mut driver, "Commit pattern");
        let pattern = driver
            .session()
            .committed_doc()
            .ids()
            .last()
            .copied()
            .expect("the pattern");

        // A point on the plate, and one on a member other than the one
        // standing where the pin stood.
        let hits = scan(&mut driver);
        let plate_at = hits
            .iter()
            .find(|hit| hit.2 == plate)
            .unwrap_or_else(|| panic!("the plate is drawn: {hits:?}"));
        let member_at = hits
            .iter()
            .find(|hit| hit.2 == pattern && hit.3 != 0)
            .unwrap_or_else(|| panic!("a member other than 0 is drawn: {hits:?}"));
        click(&mut driver, "Combine");
        click(&mut driver, "Boolean tool…");
        click(&mut driver, "subtract");
        vclick(&mut driver, plate_at.0, plate_at.1);
        vclick(&mut driver, member_at.0, member_at.1);
        assert!(
            driver.dump().contains(", every member"),
            "the pin clicked reads the pattern whole: {}",
            driver.dump()
        );
        // The pin was drawn on a free profile, so the pattern stands in
        // the pin's space and the plate in its own: the commit names the
        // move. What the press cuts is `named_press`'s.
        let said = driver.dump().replace('⏎', " ");
        assert!(
            said.contains("Move ") && said.contains(" and subtract"),
            "the commit names the move: {said}"
        );
    }

    /// **A plate with a row of holes is one correct part**: a fused
    /// pattern of a pin, subtracted. Its pins stand apart, and they are
    /// the cut's tool, not a piece of the part, so the connectedness
    /// check says nothing of them. Red where the check reads a copy of
    /// the tool as a subject.
    #[test]
    fn a_row_of_holes_is_no_part_in_pieces() {
        let tol = pncad::tolerance::witness();
        let mut driver = Driver::start(
            common::tempdir("drive-row-of-holes").join("prefs.toml"),
            tol,
        )
        .expect("the app starts");
        let (plate, pin_at) = plate_and_pin(&mut driver);
        click(&mut driver, "Combine");
        click(&mut driver, "Pattern tool…");
        vclick(&mut driver, pin_at.0, pin_at.1);
        click(&mut driver, "fused");
        click(&mut driver, "Commit pattern");
        let hits = scan(&mut driver);
        let plate_at = hits
            .iter()
            .find(|hit| hit.2 == plate)
            .unwrap_or_else(|| panic!("the plate is drawn: {hits:?}"));
        click(&mut driver, "Combine");
        click(&mut driver, "Boolean tool…");
        click(&mut driver, "subtract");
        vclick(&mut driver, plate_at.0, plate_at.1);
        vclick(&mut driver, pin_at.0, pin_at.1);
        // The pin was drawn on a free profile, so the pattern stands in a
        // space of its own, and the commit names where it goes.
        click(
            &mut driver,
            "Place Union 1 into the space of Extrude 1 and subtract",
        );
        assert!(
            driver
                .session()
                .committed_doc()
                .ids()
                .iter()
                .any(|&id| matches!(
                    driver.session().committed_doc().node(id),
                    Some(Node::Subtract { .. })
                )),
            "the premise, a subtract landed: {}",
            driver.dump()
        );
        let report = driver.session().checks().expect("the checks ran");
        assert!(
            !report.skipped.contains(&CheckId::Connectedness),
            "the premise, the check is on"
        );
        let said: Vec<String> = report
            .findings
            .iter()
            .filter(|finding| finding.check == CheckId::Connectedness)
            .map(ToString::to_string)
            .collect();
        assert!(said.is_empty(), "{said:?}");
    }
}

/// **One editor reads a click, and what one lets go is said**: the
/// profile-on-a-face form beside the tools, and the drafts an editor
/// holds as it closes.
#[cfg(feature = "app")]
mod one_reader {
    use crate::common;
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    fn plate(label: &str) -> Driver {
        let tol = pncad::tolerance::witness();
        let (plate, _) = viewer::scene::plate_with_hole(tol).expect("the plate authors");
        let mut d = Driver::start_on(common::tempdir(label).join("prefs.toml"), tol, Some(plate))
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

    /// A click on the plate's top face, beside its hole.
    fn pick_the_face(d: &mut Driver) {
        let at = d.in_viewport(0.35, 0.5).expect("the viewport");
        d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
        assert!(
            matches!(d.session().selection(), Selection::Face(_)),
            "the premise: a face is picked: {:?}",
            d.session().selection()
        );
    }

    /// The form's own commit, painted only while it is open.
    const FORM: &str = "New profile on a face";
    /// The boolean tool's.
    const BOOLEAN: &str = "Commit boolean";

    /// The Place tool on the plate's copy, holding a mate with one side
    /// picked: a change the document does not hold.
    fn a_half_made_mate(label: &str) -> Driver {
        let mut d = plate(label);
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        pick_the_face(&mut d);
        pick_the_face(&mut d);
        let dump = d.dump();
        assert!(
            dump.matches("plane: pick a flat face").count() == 1,
            "the premise: a mate with one side picked: {dump}"
        );
        d
    }

    /// **The form and a tool are never open together**, whichever is
    /// opened second, so one face click reaches one of them. Goes red if
    /// either door stops closing the other's editor.
    #[test]
    fn the_on_face_form_and_a_tool_never_read_one_click() {
        let mut d = plate("one-reader-form-and-tool");
        click(&mut d, "Add");
        click(&mut d, "New profile on a face…");
        assert!(d.shows(FORM), "the premise: the form is open");
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        assert!(d.shows(BOOLEAN), "the tool opened: {}", d.dump());
        assert!(!d.shows(FORM), "and closed the form: {}", d.dump());
        pick_the_face(&mut d);
        assert!(
            d.dump().contains("member 1: the copy of Extrude"),
            "{}",
            d.dump()
        );

        click(&mut d, "Add");
        click(&mut d, "New profile on a face…");
        assert!(d.shows(FORM), "the form opened: {}", d.dump());
        assert!(!d.shows(BOOLEAN), "and closed the tool: {}", d.dump());
    }

    /// **A placement's held change is said when another tool opens over
    /// it.**
    #[test]
    fn a_held_placement_change_is_said_when_another_tool_opens() {
        let mut d = a_half_made_mate("one-reader-tool-over-place");
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        let dump = d.dump();
        assert!(d.shows(BOOLEAN), "the premise: the tool opened: {dump}");
        assert!(
            dump.contains("the changes pending in the placement editor were discarded"),
            "{dump}"
        );
    }

    /// **The Place tool's way out reads Close, and says what goes**: its
    /// landed mates stay, so nothing is canceled; a change it holds is
    /// said on the button's hover before the click and on the line after.
    #[test]
    fn the_place_tool_closes_and_says_what_it_let_go() {
        let mut d = a_half_made_mate("one-reader-close-place");
        assert!(!d.shows("Cancel"), "{}", d.dump());
        d.hover("Close", 0).expect("the way out");
        assert!(
            d.dump()
                .contains("the changes pending in the placement editor will be discarded"),
            "the hover says what goes: {}",
            d.dump()
        );
        click(&mut d, "Close");
        let dump = d.dump();
        assert!(!dump.contains("editing the placement"), "closed: {dump}");
        assert!(
            dump.contains("the changes pending in the placement editor were discarded"),
            "{dump}"
        );
    }

    /// **Closed holding nothing, the Place tool says nothing**: on the
    /// hover or on the line.
    #[test]
    fn the_place_tool_closed_holding_nothing_says_nothing() {
        let mut d = plate("one-reader-close-place-quiet");
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        pick_the_face(&mut d);
        d.hover("Close", 0).expect("the way out");
        assert!(!d.dump().contains("discarded"), "{}", d.dump());
        click(&mut d, "Close");
        assert!(!d.dump().contains("discarded"), "{}", d.dump());
    }

    /// A path loop begun in the open profile editor and left one leg
    /// long, which no program holds; `above` rows stand over its first.
    fn begin_a_path(d: &mut Driver, above: usize) {
        click(d, "Add path loop");
        click(d, "pick a verb");
        click(d, "start at");
        d.click("☰", above).expect("the row's menu");
        d.settle().expect("settles");
        click(d, "Insert step after");
        click(d, "pick a verb");
        click(d, "line to");
    }

    /// **A failure's offer to set the field that caused it leaves the
    /// open tool for that field**: the field is on the failed node's rows,
    /// which the tool stands in place of. Red where the offer leaves the
    /// tool open over it.
    #[test]
    fn a_failures_field_offer_leaves_the_tool_for_the_field() {
        let mut d = plate("one-reader-lead-under-a-tool");
        pick_an_edge_for_a_blend(&mut d);
        press(&mut d, "Commit blend", 0);
        enter(&mut d, "900 mm", false);
        d.settle().expect("settles");
        let blend = selected_node(&d);
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        let dump = d.dump();
        click(&mut d, "radius…");
        assert!(!d.shows(BOOLEAN), "the tool is left: {}", d.dump());
        enter(&mut d, "0.3 mm", false);
        let size = literal(&d, blend, pncad::document::SlotId::Radius).expect("a size");
        assert!((size - 0.0003).abs() < 1e-12, "typed: {size}: {dump}");
    }

    /// **Each of two redos in a row says what it made** where an
    /// unfinished outline keeps the selection: the selection kept is no
    /// choice of the person's. Red where the second redo takes it for
    /// one, and makes its node without a word.
    #[test]
    fn a_second_redo_over_an_unfinished_outline_says_what_it_made() {
        let mut d = plate("one-reader-second-redo");
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Add rectangle loop");
        let profile = d.session().selection().clone();
        // Past the graph's box of that name.
        press(&mut d, "Extrude", 1);
        d.settle().expect("settles");
        click(&mut d, "Add");
        click(&mut d, "New profile");
        click(&mut d, "Undo");
        click(&mut d, "Undo");
        assert_eq!(*d.session().selection(), profile, "the premise");
        begin_a_path(&mut d, 1);
        for made in ["Extrude", "Profile"] {
            click(&mut d, "Redo");
            let dump = d.dump();
            let said = dump
                .lines()
                .find(|line| line.contains("made; the changes pending in the profile editor"));
            assert!(
                said.is_some_and(|line| line.contains(made)),
                "the {made} redone is said: {dump}"
            );
            assert_eq!(*d.session().selection(), profile, "it stands: {dump}");
        }
    }

    /// **"Draw on…" and "Draw free" wait for their own profile's
    /// outline**: while it is unfinished they are greyed, the hover says
    /// what they wait for, and a press loses nothing; discarded, they are
    /// live. Red where either answers a press over the outline.
    #[test]
    fn the_draw_doors_wait_for_an_unfinished_outline() {
        let mut d = plate("one-reader-draw-doors");
        click(&mut d, "Add");
        click(&mut d, "New profile on a face…");
        pick_the_face(&mut d);
        press(&mut d, FORM, 0);
        d.settle().expect("settles");
        assert!(
            d.shows("Draw free"),
            "the premise: it is on the face: {}",
            d.dump()
        );
        begin_a_path(&mut d, 0);
        let steps = d.session().history().len();
        let reads = d
            .screen()
            .iter()
            .find(|line| line.text.starts_with("Reads ("))
            .map(|line| line.text.clone())
            .expect("the fold");
        click(&mut d, &reads);
        let draw_on = d.dump().matches("Draw on…").count();
        assert_eq!(draw_on, 2, "the row's and the profile's: {}", d.dump());
        for (door, nth) in [("Draw on…", 0), ("Draw on…", 1), ("Draw free", 0)] {
            d.hover(door, nth).expect("the door");
            let dump = d.dump();
            assert!(
                dump.contains("has changes pending in the profile editor: finish them, or discard"),
                "{door} {nth} says what it waits for: {dump}"
            );
            press(&mut d, door, nth);
            d.settle().expect("settles");
            let dump = d.dump();
            assert!(!d.shows("Cancel"), "{door} {nth} opens nothing: {dump}");
            assert!(dump.contains("pending"), "the outline stands: {dump}");
            assert_eq!(d.session().history().len(), steps, "{door} {nth}: {dump}");
        }
        click(&mut d, "Discard pending changes");
        click(&mut d, "Draw on…");
        assert!(d.shows("Cancel"), "live again: {}", d.dump());
    }

    /// The Blend tool open, holding the first edge of the plate a scan of
    /// the picture meets.
    fn pick_an_edge_for_a_blend(d: &mut Driver) {
        click(d, "Reshape");
        click(d, "Blend tool…");
        let picked = (5..95).any(|i| {
            let at = d.in_viewport(0.35, i as f32 / 100.0).expect("the viewport");
            d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
                .expect("clicked");
            d.settle().expect("settles");
            matches!(d.session().selection(), Selection::Edge(_))
        });
        assert!(picked, "the premise: an edge is picked: {}", d.dump());
    }

    /// Two blocks side by side, and where on screen the top of each is
    /// clicked: two faces that every measure of two faces reads.
    fn two_blocks(label: &str) -> (Driver, [egui::Pos2; 2]) {
        let tol = pncad::tolerance::witness();
        let (doc, _, _) = viewer::test_support::two_blocks_apart(tol);
        let mut d = Driver::start_on(common::tempdir(label).join("prefs.toml"), tol, Some(doc))
            .expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        let mut found: Vec<(pncad::document::RecipeNodeId, egui::Pos2)> = Vec::new();
        for (y, x) in [10, 9, 11, 8, 12, 7, 13]
            .into_iter()
            .flat_map(|y| (2..18).map(move |x| (y, x)))
        {
            let at = d
                .in_viewport(x as f32 / 20.0, y as f32 / 20.0)
                .expect("the viewport");
            d.move_to(at);
            d.step(Vec::new());
            if let Some(viewer::session::Hovered::Face(face)) = d.session().hover()
                && format!("{:?}", face.name).contains("Cap(End)")
                && found.iter().all(|(body, _)| *body != face.node)
            {
                found.push((face.node, at));
            }
            if found.len() == 2 {
                break;
            }
        }
        found.sort_by(|(_, a), (_, b)| a.x.total_cmp(&b.x));
        let [left, right] = found[..] else {
            panic!("the premise: both blocks' tops are seen: {found:?}")
        };
        pick(&mut d, right.1);
        (d, [left.1, right.1])
    }

    fn pick(d: &mut Driver, at: egui::Pos2) {
        d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    /// The kind of the selected node, by its noun.
    fn selected_kind(d: &Driver) -> &'static str {
        let Selection::Node(node) = *d.session().selection() else {
            panic!("a node is selected: {:?}", d.session().selection())
        };
        pncad::document::node_kind_noun(d.session().doc().node(node).expect("live"))
    }

    // **A tool's commit button leaves the node it made selected**, so
    // the pane opens on its values, in place of the picks, which are the
    // selection until then. Each row is red where the selection stays on
    // what was picked.

    #[test]
    fn commit_boolean_selects_the_union() {
        let (mut d, [left, right]) = two_blocks("one-reader-boolean");
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        pick(&mut d, left);
        pick(&mut d, right);
        click(&mut d, "Commit boolean");
        assert_eq!(selected_kind(&d), "Union");
    }

    #[test]
    fn commit_assertion_selects_the_requirement() {
        let (mut d, [left, right]) = two_blocks("one-reader-assertion");
        click(&mut d, "Require");
        click(&mut d, "Assertion tool…");
        pick(&mut d, left);
        pick(&mut d, right);
        click(&mut d, "Commit assertion");
        assert_eq!(selected_kind(&d), "Assertion");
    }

    /// The bound of the selected requirement, as written, and the
    /// variable it reads.
    fn bound(d: &Driver) -> (pncad::document::Formula, pncad::document::VarId) {
        use pncad::document::SlotId;
        let (doc, node) = (d.session().committed_doc(), selected_node(d));
        let written = doc.slot_expansion(node, SlotId::Bound).expect("a bound");
        let read = doc.slot(node, SlotId::Bound).expect("a bound");
        (written, read)
    }

    /// The bound of the selected requirement evaluated, a length in
    /// metres or a count.
    fn bound_value(d: &Driver) -> f64 {
        let row = viewer::props::slot_rows(d.session().committed_doc(), selected_node(d))
            .into_iter()
            .find(|row| row.slot == pncad::document::SlotId::Bound)
            .expect("the bound is a row");
        row.value.expect("reads").one().expect("one value").as_f64()
    }

    /// **The bound of a requirement about a distance or a gap is typed
    /// on its own row**, as any value is: with a unit, as an expression,
    /// with a variable, and each undone.
    ///
    /// Red where the row is missing (its `0 mm` is not on the screen),
    /// where what is typed is not what the bound holds, or where one
    /// undo leaves it.
    #[test]
    fn a_distance_or_a_gap_has_its_bound_typed_on_its_row() {
        for measure in ["distance", "gap"] {
            let (mut d, [left, right]) = two_blocks("one-reader-bound");
            click(&mut d, "New variable…");
            enter_name(&mut d, "limit");
            click(&mut d, "length");
            click(&mut d, "Create variable");
            d.settle().expect("settles");
            click(&mut d, "Require");
            click(&mut d, "Assertion tool…");
            pick(&mut d, left);
            pick(&mut d, right);
            click(&mut d, measure);
            click(&mut d, "Commit assertion");
            // The value at the end of the row, past its label and any
            // formula written before it.
            let bound_field = |d: &Driver| {
                let label = d.find("bound", 0).expect("the bound's own row");
                d.screen()
                    .iter()
                    .filter(|run| run.text != "…" && run.text != "bound")
                    .filter(|run| !run.text.starts_with("= "))
                    .filter_map(|run| run.at(&run.text))
                    .find(|at| at.x > label.x && (at.y - label.y).abs() < 4.0)
                    .unwrap_or_else(|| panic!("{measure}'s bound: {}", d.dump()))
            };
            assert_eq!(bound_value(&d), 0.0, "{measure} starts at contact");

            // The field has the keyboard and its text is selected.
            enter(&mut d, "0.3 cm", true);
            assert!((bound_value(&d) - 0.003).abs() < 1e-12, "{}", d.dump());

            let at = bound_field(&d);
            pick(&mut d, at);
            enter(&mut d, "1 mm + 1 mm", false);
            assert!((bound_value(&d) - 0.002).abs() < 1e-12, "{}", d.dump());

            let at = bound_field(&d);
            pick(&mut d, at);
            enter(&mut d, "limit", false);
            let limit = d.session().committed_doc().var_named("limit");
            assert_eq!(Some(bound(&d).1), limit, "{measure}: {}", d.dump());

            click(&mut d, "Undo");
            assert!((bound_value(&d) - 0.002).abs() < 1e-12, "{}", d.dump());
            click(&mut d, "Undo");
            assert!((bound_value(&d) - 0.003).abs() < 1e-12, "{}", d.dump());

            // An angle bounds no length: the field keeps what was typed,
            // and says why under it.
            let at = bound_field(&d);
            pick(&mut d, at);
            enter(&mut d, "10 deg", false);
            assert!((bound_value(&d) - 0.003).abs() < 1e-12, "{}", d.dump());
            let dump = d.dump();
            assert!(dump.contains("10 deg"), "{measure}: {dump}");
            let why = "that is an angle, and this is a length";
            assert!(said(&dump, why), "{measure}: {dump}");
            d.key(egui::Key::Escape, egui::Modifiers::NONE)
                .expect("a key");
            d.settle().expect("settles");
            assert!(!said(&d.dump(), why), "{measure}: {}", d.dump());
        }
    }

    /// `name` typed in the variable form's field, which has the cursor.
    fn enter_name(d: &mut Driver, name: &str) {
        d.type_text(name).expect("typed");
        d.settle().expect("settles");
    }

    /// **What each measure is, on its hover, and the ones the picks
    /// rule out greyed with the reason**: two faces are not a body to
    /// count the solids of.
    ///
    /// Red where a choice says nothing, where `solids` is taken over two
    /// faces, or where its hover does not say why it is not.
    #[test]
    fn a_measure_says_what_it_is_and_one_the_picks_rule_out_says_why() {
        use viewer::combine::AssertionMeasure as M;
        let (mut d, [left, right]) = two_blocks("one-reader-measures");
        click(&mut d, "Require");
        click(&mut d, "Assertion tool…");
        for measure in M::ALL {
            d.hover(measure.label(), 0).expect("the choice");
            d.settle().expect("settles");
            let dump = d.dump();
            assert!(said(&dump, measure.meaning()), "{measure:?}: {dump}");
        }
        pick(&mut d, left);
        pick(&mut d, right);
        d.hover("solids", 0).expect("the choice");
        d.settle().expect("settles");
        let dump = d.dump();
        let why = "solids reads one body, and the first seat holds a face";
        assert!(said(&dump, why), "{dump}");
        assert!(said(&dump, M::Solids.meaning()), "{dump}");
        let pressed = d.click("solids", 0);
        assert!(
            matches!(
                pressed,
                Err(viewer::app::drive::DriveError::Disabled { .. })
            ),
            "greyed: {pressed:?}"
        );
        click(&mut d, "Commit assertion");
        let doc = d.session().committed_doc();
        let Some(pncad::document::Node::Assertion(claim)) = doc.node(selected_node(&d)) else {
            panic!("a requirement is selected: {}", d.dump())
        };
        assert!(
            matches!(claim, pncad::document::Claim::Clearance { .. }),
            "the greyed choice is not taken: {claim:?}"
        );
    }

    /// **A clearance's one bound and a value's are called alike**, each
    /// on a row of its own under the row that says how it bounds.
    ///
    /// Red where two rows of a requirement read alike, or a clearance
    /// held to one bound calls it the low end of a band.
    #[test]
    fn a_requirements_two_rows_are_called_by_what_each_sets() {
        for measure in ["clearance", "distance"] {
            let (mut d, [left, right]) = two_blocks("one-reader-rows");
            click(&mut d, "Require");
            click(&mut d, "Assertion tool…");
            pick(&mut d, left);
            pick(&mut d, right);
            click(&mut d, measure);
            click(&mut d, "Commit assertion");
            for label in ["must be", "bound"] {
                assert!(d.find(label, 0).is_ok(), "{measure}: {}", d.dump());
                assert!(d.find(label, 1).is_err(), "{measure}: {}", d.dump());
            }
            assert!(d.find("low bound", 0).is_err(), "{measure}: {}", d.dump());
        }
    }

    /// **Text of the wrong kind stays in its field**, with the reason
    /// under it, at a plain slot, a clearance's bound and a value's.
    /// Each field has the keyboard as the press that makes its node lands.
    ///
    /// Red where the field goes back to the value held and what was typed
    /// is gone.
    #[test]
    fn a_field_keeps_text_of_the_wrong_kind_and_says_why() {
        for at in ["Extrude", "clearance", "distance"] {
            let mut d = if at == "Extrude" {
                let mut d = plate("one-reader-kind");
                click(&mut d, "Add");
                click(&mut d, "New profile");
                click(&mut d, "Add rectangle loop");
                // Past the graph's box of that name.
                press(&mut d, "Extrude", 1);
                d
            } else {
                let (mut d, [left, right]) = two_blocks("one-reader-kind");
                click(&mut d, "Require");
                click(&mut d, "Assertion tool…");
                pick(&mut d, left);
                pick(&mut d, right);
                click(&mut d, at);
                click(&mut d, "Commit assertion");
                d
            };
            enter(&mut d, "10 deg", false);
            let dump = d.dump();
            assert!(dump.contains("10 deg"), "{at}: {dump}");
            let why = "that is an angle, and this is a length";
            assert!(said(&dump, why), "{at}: {dump}");
        }
    }

    /// **A name typed as a requirement's bound is joined to it**: the
    /// form offers the variable at the bound's own dimension and number,
    /// a length or a count, and Create declares it and enters it there
    /// as one step.
    ///
    /// Red where the form asks for the dimension, or where the variable
    /// is made and the bound does not read it.
    #[test]
    fn a_name_typed_as_a_bound_is_joined_to_it() {
        use pncad::document::{AssertionRelation, Formula, Operand};
        use viewer::session::{AssertedSeat, DocSession, SessionOp};
        for (text, offered, now) in [
            ("limit", "length, 0.3 cm", 0.003),
            ("2 * limit", "length, 0.3 cm", 0.006),
        ] {
            let (mut d, [left, right]) = two_blocks("bound-offer");
            click(&mut d, "Require");
            click(&mut d, "Assertion tool…");
            pick(&mut d, left);
            pick(&mut d, right);
            click(&mut d, "distance");
            click(&mut d, "Commit assertion");
            enter(&mut d, "0.3 cm", true);
            let steps = d.session().history().len();
            click(&mut d, "0.3 cm");
            enter(&mut d, text, false);
            assert!(d.dump().contains(offered), "{text}: {}", d.dump());
            click(&mut d, "Create variable");
            assert!((bound_value(&d) - now).abs() < 1e-12, "{}", d.dump());
            let limit = d.session().committed_doc().var_named("limit");
            let written = format!("{:?}", bound(&d).0);
            let read = format!("{:?}", limit.expect("declared"));
            assert!(written.contains(&read), "{text}: {written}");
            assert_eq!(d.session().history().len(), steps + 1, "one step");
            click(&mut d, "Undo");
            assert!((bound_value(&d) - 0.003).abs() < 1e-12, "{}", d.dump());
            assert_eq!(d.session().committed_doc().var_named("limit"), None);
        }

        let tol = pncad::tolerance::witness();
        let (doc, _, copies) = viewer::test_support::two_blocks_apart(tol);
        let mut made = DocSession::inline(doc, tol);
        let asserted = made.perform(SessionOp::AssertSolids {
            of: AssertedSeat::Body(Operand::Node(copies[0])),
            relation: AssertionRelation::AtLeast,
            bound: Formula::count(3),
        });
        assert!(asserted.refusal.is_none(), "{:?}", asserted.refusal);
        let node = asserted.made.expect("made");
        let prefs = common::tempdir("bound-offer-count").join("prefs.toml");
        let mut d = Driver::start_on(prefs, tol, Some(made.committed_doc().clone()))
            .expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        click(&mut d, "Assertion");
        assert_eq!(selected_node(&d), node, "{}", d.dump());
        click(&mut d, "3");
        enter(&mut d, "least", false);
        assert!(d.dump().contains("count, 3"), "{}", d.dump());
        click(&mut d, "Create variable");
        assert_eq!(bound_value(&d), 3.0, "{}", d.dump());
        let least = d.session().committed_doc().var_named("least");
        assert_eq!(Some(bound(&d).1), least, "{}", d.dump());
    }

    /// Whether `dump` says `words`, wherever its lines break.
    fn said(dump: &str, words: &str) -> bool {
        let flat = |text: &str| text.replace('⏎', " ");
        flat(dump).contains(&flat(words))
    }

    /// The pattern is its placement over an index, and a projection a
    /// read of one of its members.
    #[test]
    fn commit_pattern_then_commit_projection_select_what_each_made() {
        let (mut d, [left, _]) = two_blocks("one-reader-pattern");
        click(&mut d, "Combine");
        click(&mut d, "Pattern tool…");
        pick(&mut d, left);
        click(&mut d, "Commit pattern");
        assert_eq!(selected_kind(&d), "Place");
        let Selection::Node(pattern) = *d.session().selection() else {
            unreachable!("a node is selected")
        };
        click(&mut d, "Combine");
        click(&mut d, "Projection tool…");
        pick(&mut d, left);
        click(&mut d, "Commit projection");
        let Selection::Node(member) = *d.session().selection() else {
            panic!("the projection is selected: {:?}", d.session().selection())
        };
        assert_ne!(member, pattern, "the projection, not the pattern it reads");
    }

    /// `text` typed and entered: `at_once` on the first frame the field
    /// that was given the cursor draws, else once the picture settled.
    fn enter(d: &mut Driver, text: &str, at_once: bool) {
        if !at_once {
            d.settle().expect("settles");
        }
        d.type_text(text).expect("typed");
        d.key(egui::Key::Enter, egui::Modifiers::NONE)
            .expect("entered");
        d.settle().expect("settles");
    }

    /// `label`'s `nth` drawing pressed, up to the first frame the field it
    /// focuses reads what is typed.
    fn press(d: &mut Driver, label: &str, nth: usize) {
        let at = d.find(label, nth).expect("the button");
        press_at(d, at);
        // The pane draws the field and gives it the cursor.
        d.step(Vec::new());
    }

    /// `at` pressed, and the one frame that hears it.
    fn press_at(d: &mut Driver, at: egui::Pos2) {
        d.move_to(at);
        let button = |pressed| egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        d.step(vec![button(true), button(false)]);
    }

    // **A number the chrome focuses is typed over**, not run on after,
    // and none of it is dropped however soon it is typed: one row for
    // each door that focuses one, each once settled and once on the
    // first frame the focused field draws. Red where the focus arrives
    // with nothing selected (what is typed lands after the number and is
    // refused), and at once where the field takes what it holds then for
    // what the edit opened on.

    fn literal(
        d: &Driver,
        node: pncad::document::RecipeNodeId,
        slot: pncad::document::SlotId,
    ) -> Option<f64> {
        viewer::props::slot_literal(d.session().doc(), node, slot).ok()
    }

    fn selected_node(d: &Driver) -> pncad::document::RecipeNodeId {
        let Selection::Node(node) = *d.session().selection() else {
            panic!("a node is selected: {:?}", d.session().selection())
        };
        node
    }

    #[test]
    fn an_extrudes_distance_is_typed_over() {
        for at_once in [false, true] {
            let mut d = plate("one-reader-typed-extrude");
            click(&mut d, "Add");
            click(&mut d, "New profile");
            click(&mut d, "Add rectangle loop");
            // Past the graph's box of that name.
            press(&mut d, "Extrude", 1);
            enter(&mut d, "7 mm", at_once);
            let distance = literal(&d, selected_node(&d), pncad::document::SlotId::Distance);
            assert_eq!(distance, Some(0.007), "at once: {at_once}: {}", d.dump());
        }
    }

    #[test]
    fn a_blends_size_is_typed_over() {
        for at_once in [false, true] {
            let mut d = plate("one-reader-typed-blend");
            pick_an_edge_for_a_blend(&mut d);
            press(&mut d, "Commit blend", 0);
            enter(&mut d, "0.3 mm", at_once);
            let size = literal(&d, selected_node(&d), pncad::document::SlotId::Radius)
                .expect("a literal size");
            assert!(
                (size - 0.0003).abs() < 1e-12,
                "at once: {at_once}: the typed size replaced the default: {size}"
            );
        }
    }

    /// The variable's row is focused by its declaration landing, and by
    /// the `edit` door of a number that reads it.
    #[test]
    fn a_variables_value_is_typed_over() {
        let gap = |d: &Driver| {
            viewer::props::variable_rows(d.session().doc())
                .into_iter()
                .map(|row| format!("{:?}", row.value))
                .collect::<Vec<_>>()
        };
        for at_once in [false, true] {
            let mut d = plate("one-reader-typed-variable");
            click(&mut d, "New variable…");
            d.type_text("gap").expect("typed");
            click(&mut d, "length");
            press(&mut d, "Create variable", 0);
            enter(&mut d, "9 mm", at_once);
            assert!(
                gap(&d).iter().any(|value| value.contains("0.009")),
                "at once: {at_once}: declared: {:?}",
                gap(&d)
            );

            click(&mut d, "Add");
            click(&mut d, "New profile");
            click(&mut d, "Add rectangle loop");
            press(&mut d, "Extrude", 1);
            enter(&mut d, "gap", false);
            press(&mut d, "edit gap", 0);
            enter(&mut d, "8 mm", at_once);
            assert!(
                gap(&d).iter().any(|value| value.contains("0.008")),
                "at once: {at_once}: from its door: {:?}",
                gap(&d)
            );
        }
    }

    /// A step of the open profile clicked in the picture: the cursor is
    /// at its first number.
    #[test]
    fn a_clicked_steps_number_is_typed_over() {
        for at_once in [false, true] {
            let mut d = Driver::start(
                common::tempdir("one-reader-typed-step").join("prefs.toml"),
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
            assert_eq!(*d.session().selection(), Selection::None, "off the outline");
            let on_the_outline = (2..98)
                .map(|i| d.in_viewport(i as f32 / 100.0, 0.5).expect("the viewport"))
                .collect::<Vec<_>>()
                .into_iter()
                .find(|&at| {
                    pick(&mut d, at);
                    matches!(d.session().selection(), Selection::Node(_))
                })
                .unwrap_or_else(|| panic!("the premise: the outline is clicked: {}", d.dump()));
            // The first click selected the profile; this one, with its
            // editor open, opens the step in the frame that hears it.
            press_at(&mut d, on_the_outline);
            enter(&mut d, "3 mm", at_once);
            let dump = d.dump();
            assert!(
                dump.lines().any(|line| line.ends_with(" 3 mm")),
                "at once: {at_once}: the step's first number reads what was typed: {dump}"
            );
        }
    }

    // **Undo takes back the whole press, its selection included, and
    // redo puts it back.**

    /// Two unions' worth of steps: each undo goes back to what its press
    /// replaced, each redo selects what its press made.
    #[test]
    fn undo_and_redo_carry_the_selection_with_the_press() {
        let mut d = plate("one-reader-undo-selection");
        click(&mut d, "Add");
        click(&mut d, "New profile");
        let profile = d.session().selection().clone();
        click(&mut d, "Add rectangle loop");
        d.click("Extrude", 1).expect("the profile's button");
        d.settle().expect("settles");
        let extrude = d.session().selection().clone();
        assert_eq!(selected_kind(&d), "Extrude");
        // A press that made nothing leaves the selection to itself.
        enter(&mut d, "7 mm", false);
        click(&mut d, "Undo");
        assert_eq!(*d.session().selection(), extrude, "the distance undone");
        click(&mut d, "Undo");
        assert_eq!(*d.session().selection(), profile, "the extrude undone");
        click(&mut d, "Undo");
        click(&mut d, "Undo");
        assert_eq!(*d.session().selection(), Selection::None, "the profile too");
        click(&mut d, "Redo");
        assert_eq!(*d.session().selection(), profile, "the profile redone");
        click(&mut d, "Redo");
        click(&mut d, "Redo");
        assert_eq!(*d.session().selection(), extrude, "the extrude redone");
    }

    /// Something else selected after the undo stays selected by the redo.
    #[test]
    fn a_redo_leaves_what_was_selected_since_the_undo() {
        let (mut d, [left, right]) = two_blocks("one-reader-redo-selection");
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        pick(&mut d, left);
        pick(&mut d, right);
        let member = d.session().selection().clone();
        click(&mut d, "Commit boolean");
        click(&mut d, "Undo");
        assert_eq!(*d.session().selection(), member, "the face picked last");
        pick(&mut d, left);
        let since = d.session().selection().clone();
        assert_ne!(since, member, "the premise: the other block is picked");
        click(&mut d, "Redo");
        assert_eq!(*d.session().selection(), since, "it stands");
    }

    /// A redo is a selection the program makes, so it leaves an
    /// unfinished outline where it was too.
    #[test]
    fn a_redo_keeps_an_unfinished_outline() {
        let mut d = plate("one-reader-redo-outline");
        // Room for a second loop's rows under the first's.
        d.resize(egui::vec2(1600.0, 2400.0));
        d.settle().expect("settles");
        click(&mut d, "Add");
        click(&mut d, "New profile");
        let profile = d.session().selection().clone();
        click(&mut d, "Add rectangle loop");
        d.click("Extrude", 1).expect("the profile's button");
        d.settle().expect("settles");
        click(&mut d, "Undo");
        assert_eq!(*d.session().selection(), profile);
        begin_a_path(&mut d, 1);
        assert!(d.dump().contains("pending"), "the premise: {}", d.dump());
        click(&mut d, "Redo");
        let dump = d.dump();
        assert_eq!(*d.session().selection(), profile, "it stands: {dump}");
        assert!(!dump.contains("were discarded"), "{dump}");
        let stays = "made; the changes pending in the profile editor stay open on Profile";
        assert!(dump.contains(stays), "and the line says so: {dump}");
        // A creation too, whose press moves nothing in the pane.
        click(&mut d, "Add");
        click(&mut d, "New profile");
        let dump = d.dump();
        assert_eq!(*d.session().selection(), profile, "it stands: {dump}");
        assert!(dump.contains(stays), "said again: {dump}");
    }

    /// **An assertion stands in no space, so a datum made with it
    /// selected goes in the world**, and the button says so.
    #[test]
    fn a_datum_button_says_the_world_with_an_assertion_selected() {
        let (mut d, [left, right]) = two_blocks("one-reader-datum-world");
        click(&mut d, "Require");
        click(&mut d, "Assertion tool…");
        pick(&mut d, left);
        pick(&mut d, right);
        click(&mut d, "Commit assertion");
        click(&mut d, "Add");
        d.hover("New plane", 0).expect("the entry");
        assert!(d.dump().contains("a datum in the world"), "{}", d.dump());
    }

    /// **Discard is offered exactly when closing would lose something**:
    /// a row nothing was picked for is no change, and a side picked is.
    #[test]
    fn discard_is_offered_when_closing_would_lose_something() {
        let mut d = plate("one-reader-discard");
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        pick_the_face(&mut d);
        click(&mut d, "add a mate");
        assert!(
            d.dump().matches("plane: pick a flat face").count() == 2,
            "the premise: {}",
            d.dump()
        );
        assert!(!d.shows("Discard pending changes"), "{}", d.dump());
        d.hover("Close", 0).expect("the way out");
        assert!(!d.dump().contains("discarded"), "{}", d.dump());
        pick_the_face(&mut d);
        assert!(d.shows("Discard pending changes"), "{}", d.dump());
    }

    /// **The Undo button is live wherever the undo does something**: over
    /// a mate the placement editor holds, in a document with no history
    /// to step, it takes the mate back; with nothing held it is grey
    /// again. Red where the button reads the history alone.
    #[test]
    fn undo_is_live_over_a_held_placement_with_no_history() {
        let mut d = a_half_made_mate("one-reader-undo-placement");
        assert!(d.shows("Discard pending changes"), "{}", d.dump());
        click(&mut d, "Undo");
        assert!(!d.shows("Discard pending changes"), "{}", d.dump());
        d.hover("Undo", 0).expect("the button");
        assert!(d.dump().contains("nothing to undo"), "{}", d.dump());
    }

    /// The profile editor's, over an outline begun and not finished.
    #[test]
    fn undo_is_live_over_an_unfinished_outline_with_no_history() {
        let mut d = plate("one-reader-undo-outline");
        d.resize(egui::vec2(1600.0, 2400.0));
        d.settle().expect("settles");
        click(&mut d, "Profile");
        click(&mut d, "Add path loop");
        assert!(d.dump().contains("pick a verb"), "{}", d.dump());
        assert!(d.shows("Discard pending changes"), "{}", d.dump());
        click(&mut d, "Undo");
        assert!(!d.dump().contains("pick a verb"), "{}", d.dump());
        assert!(!d.shows("Discard pending changes"), "{}", d.dump());
    }

    /// **An undo and a redo of the datum being edited say nothing of its
    /// editor**, which only shows what they put back. Red where the
    /// editor's reload is told as a change from elsewhere.
    #[test]
    fn stepping_a_datums_own_edit_is_not_told_as_a_change_from_elsewhere() {
        let mut d = a_box("one-reader-datum-reload");
        pick_the_top(&mut d);
        click(&mut d, "Add");
        click(&mut d, "New plane");
        let steps = d.session().history().len();
        let field = field_beside(&d, "slide along z = ");
        d.click_at(
            field,
            egui::PointerButton::Primary,
            egui::Modifiers::NONE,
            1,
        )
        .expect("the field");
        let all = egui::Modifiers {
            ctrl: true,
            command: true,
            ..Default::default()
        };
        d.key(egui::Key::A, all).expect("select all");
        enter(&mut d, "5 mm", true);
        assert_eq!(d.session().history().len(), steps + 1, "{}", d.dump());
        for step in ["Undo", "Redo"] {
            click(&mut d, step);
            let dump = d.dump();
            assert!(
                !dump.contains("changed"),
                "{step} says nothing of the editor: {dump}"
            );
            let shown = dump.contains("5 mm");
            assert_eq!(shown, step == "Redo", "{step} is shown: {dump}");
        }
    }

    /// **A shell's wall is read off the body it hollows**: the box, 3 mm
    /// deep, is shelled at a tenth of that. Red at a fixed millimetre.
    #[test]
    fn a_shells_wall_is_a_tenth_of_the_shortest_edge() {
        let mut d = a_box("one-reader-shell-wall");
        click(&mut d, "Reshape");
        click(&mut d, "Shell tool…");
        pick_the_top(&mut d);
        click(&mut d, "Commit shell");
        let shell = selected_node(&d);
        let wall = literal(&d, shell, pncad::document::SlotId::ShellThickness);
        assert_eq!(wall, Some(0.0003), "{}", d.dump());
    }

    /// **A drag of 100 points doubles a 3 mm depth, and takes a zero as
    /// far as the box is wide**: 3 mm to 6, and an outline's `x` to 10.
    /// Red at the fixed half a millimetre a point, where they read 53
    /// and 50.
    #[test]
    fn a_drag_is_scaled_to_the_value_and_a_zero_to_the_picture() {
        let mut d = a_box("one-reader-drag-rate");
        let extrude = selected_node(&d);
        // The box's own distance is being typed over as it is made.
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("leaves the field");
        let drag = |d: &mut Driver, label: &str| {
            let from = field_beside(d, label);
            let (to, primary) = (from + egui::vec2(100.0, 0.0), egui::PointerButton::Primary);
            d.drag(from, to, primary, egui::Modifiers::NONE, 10)
                .expect("dragged");
        };
        drag(&mut d, "distance");
        let depth = literal(&d, extrude, pncad::document::SlotId::Distance);
        assert_eq!(depth, Some(0.006), "{}", d.dump());
        click(&mut d, "Fit");
        click(&mut d, "Profile 1");
        drag(&mut d, "x = ");
        let slid = field_beside(&d, "x = ");
        let read = d.screen().iter().any(|landed| {
            landed.text == "0.01 m" && landed.visible().is_some_and(|rect| rect.contains(slid))
        });
        assert!(read, "{}", d.dump());
    }

    /// The first thing painted right of `label` on its line: its field.
    fn field_beside(d: &Driver, label: &str) -> egui::Pos2 {
        let label = d.find(label, 0).expect("the row");
        d.screen()
            .iter()
            .filter_map(|landed| landed.visible())
            .map(|rect| rect.center())
            .filter(|at| (at.y - label.y).abs() < 6.0 && at.x > label.x + 5.0)
            .min_by(|a, b| a.x.total_cmp(&b.x))
            .expect("its field")
    }

    /// A click on [`a_box`]'s top.
    fn pick_the_top(d: &mut Driver) {
        let at = d.in_viewport(0.5, 0.5).expect("the viewport");
        d.click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    /// The box a rectangle and an extrude make at their own sizes, 10 mm
    /// square and 3 mm deep.
    fn a_box(label: &str) -> Driver {
        let prefs = common::tempdir(label).join("prefs.toml");
        let mut d = Driver::start(prefs, pncad::tolerance::witness()).expect("the app starts");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        for press in ["Add", "New profile", "Add rectangle loop", "Extrude"] {
            click(&mut d, press);
        }
        d
    }

    /// **A unit picked for a row of a profile is one undo step**: the menu
    /// of a `line to` sets the unit of both coordinates, and one Undo puts
    /// both back.
    ///
    /// *Breaks if* the row's menu writes one step for each number.
    #[test]
    fn a_unit_picked_for_a_profile_row_is_one_undo_step() {
        use pncad::geom_core::Point2;
        use pncad::profile::{Step, Target};
        let to = |x, y| Step::LineTo(Target::Point(Point2::new(x, y)));
        let tol = pncad::tolerance::witness();
        let doc = pncad::document::Doc::empty_derived("drive-row-unit", tol);
        let mut session = common::inline_without_door(doc, tol);
        let outline = common::shape(&[
            Step::At(Point2::new(0.0, 0.0)),
            to(0.02, 0.0),
            to(0.02, 0.01),
            Step::LineTo(Target::Start),
        ]);
        let loops = vec![outline];
        common::session_insert(
            &mut session,
            viewer::session::SessionOp::AddProfile { loops },
        );
        let home = common::tempdir("drive-row-unit");
        let file = home.join("row.pncad");
        let saved = session.perform(viewer::session::SessionOp::Save(file.clone()));
        assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
        let mut d = Driver::start(home.join("prefs.toml"), tol).expect("the app starts");
        d.open(&file).expect("opens");
        d.resize(egui::vec2(1600.0, 1200.0));
        d.settle().expect("settles");
        click(&mut d, "Profile");
        let in_cm = |d: &Driver| {
            let written = d.screen().iter().filter(|run| run.visible().is_some());
            written.filter(|run| run.text.ends_with(" cm")).count()
        };
        assert_eq!(in_cm(&d), 0, "{}", d.dump());
        let steps = d.session().history().len();
        // The third row: the line to (20, 10) mm.
        d.click("\u{2630}", 2).expect("the row's menu");
        d.settle().expect("settles");
        click(&mut d, "unit");
        click(&mut d, "cm");
        d.key(egui::Key::Escape, egui::Modifiers::NONE)
            .expect("closes the menu");
        d.settle().expect("settles");
        assert_eq!(in_cm(&d), 2, "both coordinates: {}", d.dump());
        assert_eq!(d.session().history().len(), steps + 1, "one step");
        click(&mut d, "Undo");
        assert_eq!(in_cm(&d), 0, "one Undo: {}", d.dump());
    }
}
