//! **What the product door's button says, against what its press
//! writes**, and that what the create bar opens or makes is seen
//! (`crates/viewer/README.md`, *One place edits one thing*).

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use pncad::document::{Doc, Operand, ProfileProgram, RecipeNodeId, VarId};
use pncad::geom_core::Tol;
use pncad::prelude::{CapEnd, EntityKind, RoleSeg, StableName};
use viewer::session::{DocSession, SessionOp};

type D = Doc<ProfileProgram>;

fn cap(body: RecipeNodeId, end: CapEnd) -> StableName {
    StableName {
        kind: EntityKind::Face,
        node: body,
        path: vec![RoleSeg::Cap(end)],
    }
}

fn did(session: &mut DocSession, op: SessionOp) -> Option<RecipeNodeId> {
    let out = session.perform(op);
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    session.pump();
    out.made
}

fn placed(session: &mut DocSession, body: RecipeNodeId, name: &'static str) -> RecipeNodeId {
    let op = common::place_named(session.committed_doc(), body, name);
    did(session, op).expect("a copy")
}

fn labelled(session: &mut DocSession, node: RecipeNodeId, label: &str) {
    did(
        session,
        SessionOp::SetLabel {
            node,
            label: Some(pncad::document::Label::new(label).expect("a label")),
        },
    );
}

fn new_session(tag: &str) -> DocSession {
    let tol = Tol::witness();
    common::inline_without_door(Doc::empty_derived(tag, tol), tol)
}

/// `copy` of `of` stood on `on`'s end cap, in the space `on` is in.
fn rest_on(
    session: &mut DocSession,
    (copy, of): (RecipeNodeId, RecipeNodeId),
    (on, root): (RecipeNodeId, RecipeNodeId),
) {
    let home = session.committed_doc().node_space(on).expect("a body");
    if session.committed_doc().node_space(copy) != Some(home) {
        common::into_space(session, copy, home);
        session.pump();
    }
    common::commit_mate(
        session,
        SessionOp::AddMate {
            placement: copy,
            mate: Box::new(crate::fixture::rest(
                Operand::select(Operand::Node(of), vec![cap(of, CapEnd::Start)]),
                Operand::select(Operand::Node(on), vec![cap(root, CapEnd::End)]),
            )),
            values: Vec::new(),
        },
    );
}

/// The world's placements, each with the body it copies.
fn worlds(doc: &D) -> Vec<(RecipeNodeId, Option<VarId>)> {
    doc.placements()
        .into_iter()
        .filter(|&at| doc.node_space(at) == Some(VarId::WORLD))
        .map(|at| {
            let of = doc
                .copied_read(at)
                .map(|read| doc.through_sources(read).read);
            (at, of)
        })
        .collect()
}

/// The door's label on `node`, and the world before and after its press;
/// undone and redone on the way, and left undone.
#[allow(clippy::type_complexity)]
fn press(
    session: &mut DocSession,
    node: RecipeNodeId,
    body: Option<u32>,
) -> (
    String,
    Vec<(RecipeNodeId, Option<VarId>)>,
    Vec<(RecipeNodeId, Option<VarId>)>,
) {
    let act = session
        .tried_out(|session| session.product_act(node, body))
        .answer
        .expect("a body");
    assert_eq!(act.held, None, "{:?}", act.label);
    let before = session.committed_doc().clone();
    did(session, SessionOp::AddToProduct { node, body });
    let after = session.committed_doc().clone();
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    assert!(common::same_document(session.committed_doc(), &before));
    assert!(session.perform(SessionOp::Redo).refusal.is_none());
    assert!(common::same_document(session.committed_doc(), &after));
    assert!(session.perform(SessionOp::Undo).refusal.is_none());
    session.pump();
    (act.label, worlds(&before), worlds(&after))
}

/// A plate and a bolt mated to it in the plate's space, and the plate
/// standing in the world already.
fn plate_in_the_world(tag: &str) -> (DocSession, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let mut session = new_session(tag);
    let plate = common::xy_box_in(&mut session, [0.04, 0.04, 0.005]);
    let bolt = common::xy_box_in(&mut session, [0.005, 0.005, 0.02]);
    session.pump();
    labelled(&mut session, plate, "Plate");
    labelled(&mut session, bolt, "Bolt");
    let (doc, stands) = common::inserted(
        session.committed_doc(),
        common::world_place(Operand::Node(plate)),
        Tol::witness(),
    );
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    let copy = placed(&mut session, bolt, "bolt");
    rest_on(&mut session, (copy, bolt), (plate, plate));
    (session, plate, copy, stands)
}

/// **A press that writes no new placement says it places nothing that is
/// there already**: the plate stands in the world, and the bolt mated to
/// it joins that copy.
///
/// *Breaks if* every body of a group is said to be placed.
#[test]
fn a_plate_in_the_world_already_is_not_said_to_be_placed_there() {
    let (mut session, plate, _, stands) = plate_in_the_world("door-words-one-member");
    let (label, before, after) = press(&mut session, plate, None);
    assert_eq!(
        before.len(),
        after.len(),
        "the premise: no placement is made"
    );
    assert!(before.iter().any(|(at, _)| *at == stands));
    assert!(
        !label.starts_with("Place Plate and "),
        "the plate is there already: {label:?}"
    );
}

/// The same, where the product holds the plate's copy already: the press
/// is said to add the group in place of it.
#[test]
fn a_plate_in_the_product_already_is_not_said_to_be_added() {
    let (mut session, _, _, stands) = plate_in_the_world("door-words-one-in-product");
    did(
        &mut session,
        SessionOp::AddToProduct {
            node: stands,
            body: None,
        },
    );
    let (label, before, after) = press(&mut session, stands, None);
    assert_eq!(
        before.len(),
        after.len(),
        "the premise: no placement is made"
    );
    assert!(
        !label.starts_with("Place Plate and "),
        "the plate is in the world and the product already: {label:?}"
    );
}

/// **Each lone body's door names the one body it puts there**: a split's
/// half, a family, and one of its members by itself.
#[test]
fn a_part_of_a_body_is_named_as_that_part() {
    let mut session = new_session("door-words-halves");
    let plate = common::xy_box_in(&mut session, [0.04, 0.04, 0.02]);
    session.pump();
    let plane = common::cut_across(&session, plate, 0.01);
    let split = did(
        &mut session,
        SessionOp::AddSplit {
            target: plate.into(),
            plane,
        },
    )
    .expect("a split");
    let (a, ..) = press(&mut session, split, Some(0));
    let (b, ..) = press(&mut session, split, Some(1));
    assert_ne!(a, b);
    let family = did(
        &mut session,
        SessionOp::AddPattern {
            input: Operand::Output {
                node: split,
                port: 0,
            },
            count: 3,
            rule: viewer::session::PatternRuleSpec::Linear {
                direction: viewer::session::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: common::len(0.05),
            },
        },
    )
    .expect("a family");
    let (c, ..) = press(&mut session, family, None);
    let (doc, member) = common::member_read(session.committed_doc(), family, 1, Tol::witness());
    let mut session = common::inline_without_door(doc, Tol::witness());
    session.pump();
    let (d, ..) = press(&mut session, member, None);
    for label in [a, b, c, d] {
        assert!(!label.contains("a body"), "{label:?}");
    }
}

#[cfg(feature = "app")]
pub(crate) mod driven {
    use super::*;
    use viewer::app::drive::{Driver, Landed};

    fn started(label: &str) -> Driver {
        let tol = pncad::tolerance::witness();
        let (doc, _) = viewer::scene::plate_with_hole(tol).expect("a plate");
        Driver::start_on(common::tempdir(label).join("prefs.toml"), tol, Some(doc))
            .expect("the app starts")
    }

    /// The Properties, or what stands in them, is in front: the graph
    /// over them draws its find field.
    fn in_front(driver: &Driver) -> bool {
        driver.shows("Find a node")
    }

    /// Presses `entry` of `menu` with the View tab in front, and answers
    /// whether the pane came forward; `None` where the entry is greyed.
    fn asked_behind_view(driver: &mut Driver, menu: &str, entry: &str) -> Option<bool> {
        driver.click("View", 0).expect("the tab");
        driver.settle().expect("settles");
        assert!(!in_front(driver), "the premise: the View tab covers it");
        driver.click(menu, 0).expect("the menu");
        driver.click(entry, 0).ok()?;
        driver.settle().expect("settles");
        Some(in_front(driver))
    }

    /// **What the create bar opens or makes is seen**, asked for a second
    /// time too: every entry with the View tab in front, and again with
    /// the tab put back. `Add part` opens a window of its own.
    ///
    /// *Breaks if* an entry opens a tool, or makes a node and selects it,
    /// behind the tab, the first time or with the tool open already.
    #[test]
    fn what_the_create_bar_opens_or_makes_is_seen() {
        let (mut unseen, mut pressed) = (Vec::new(), Vec::new());
        for menu in ["Add", "Combine", "Reshape", "Assemble", "Require"] {
            let mut driver = started("door-words-menus");
            let closed: Vec<String> = texts(&driver);
            driver.click(menu, 0).expect("the menu");
            let entries = texts(&driver)
                .into_iter()
                .filter(|run| !closed.contains(run) && !run.starts_with("Add part"));
            for entry in entries {
                let mut driver = started("door-words-tool");
                for time in 1..=2 {
                    // A sweep waits for a profile with a loop. The plate's
                    // own Extrude is in the graph, so that entry is not
                    // told apart by its text; Revolve is its twin.
                    if entry == "Revolve…" {
                        // Its pick is open from the time before, and is
                        // what the pane shows until it is left.
                        if time == 2 {
                            driver.click("Cancel", 0).expect("the way out");
                            driver.settle().expect("settles");
                        }
                        driver.click("Add", 0).expect("the menu");
                        driver.click("New profile", 0).expect("the entry");
                        driver.settle().expect("settles");
                        driver.click("Add rectangle loop", 0).expect("a loop");
                        driver.settle().expect("settles");
                    }
                    match asked_behind_view(&mut driver, menu, &entry) {
                        Some(true) => pressed.push(entry.clone()),
                        Some(false) => unseen.push((entry.clone(), time)),
                        None => break,
                    }
                }
            }
        }
        assert!(unseen.is_empty(), "unseen {unseen:?}, seen {pressed:?}");
        let twice = |entry: &str| pressed.iter().filter(|run| *run == entry).count() == 2;
        for entry in [
            "New profile",
            "Revolve…",
            "New plane",
            "New ring tube",
            "New elbow tube",
            "New hollow ring tube",
            "New hollow elbow tube",
        ] {
            assert!(twice(entry), "{entry} was pressed twice: {pressed:?}");
        }
    }

    /// **A document opened over an open tool brings nothing forward**: the
    /// tool starts over in it, behind the tab the person put there.
    ///
    /// *Breaks if* the tool starting over counts as asked for.
    #[test]
    fn a_document_opened_over_a_tool_leaves_the_view_tab_in_front() {
        let mut other = new_session("door-words-other");
        common::xy_box_in(&mut other, [0.04, 0.04, 0.005]);
        other.pump();
        let path = common::tempdir("door-words-replaced").join("other.pncad");
        did(&mut other, SessionOp::SaveAsNewDocument(path.clone()));
        let mut driver = started("door-words-replaces");
        driver.click("Combine", 0).expect("the menu");
        driver.click("Pattern tool…", 0).expect("the entry");
        driver.settle().expect("settles");
        driver.click("View", 0).expect("the tab");
        driver.settle().expect("settles");
        driver.open(&path).expect("opens");
        driver.settle().expect("settles");
        assert!(!in_front(&driver), "{}", driver.dump());
        driver.click("Model", 0).expect("the tab");
        driver.settle().expect("settles");
        assert!(
            driver.shows("Close") || driver.shows("Cancel"),
            "the premise: the tool is open still: {}",
            driver.dump()
        );
    }

    fn texts(driver: &Driver) -> Vec<String> {
        driver
            .screen()
            .iter()
            .filter(|landed| landed.visible().is_some())
            .map(|landed| landed.text.clone())
            .collect()
    }

    /// **The View tab put over an open tool stays there** while the
    /// person works the document beside it: a pick, an undo and a redo
    /// open nothing.
    #[test]
    fn nothing_but_a_tool_opening_takes_the_view_tab_back() {
        let mut driver = started("door-words-stays");
        driver.click("Add", 0).expect("the menu");
        driver.click("New plane", 0).expect("the entry");
        driver.settle().expect("settles");
        driver.click("View", 0).expect("the tab");
        driver.settle().expect("settles");
        let covered = |driver: &Driver, at: &str| {
            assert!(!driver.shows("Close"), "{at}: {}", driver.dump());
        };
        covered(&driver, "put over");
        let at = driver.in_viewport(0.35, 0.72).expect("a viewport");
        driver
            .click_at(at, egui::PointerButton::Primary, egui::Modifiers::NONE, 1)
            .expect("clicked");
        driver.settle().expect("settles");
        covered(&driver, "a pick");
        for what in ["Undo", "Undo", "Redo", "Redo"] {
            if driver.click(what, 0).is_ok() {
                driver.settle().expect("settles");
                covered(&driver, what);
            }
        }
    }

    /// Where the runs that say the product's door landed.
    fn door(driver: &Driver) -> Vec<Landed> {
        driver
            .screen()
            .iter()
            .filter(|landed| landed.text.contains("to the product"))
            .cloned()
            .collect()
    }

    /// **A long name's button is read whole** in a window, in half of one
    /// and in one as wide as a phone: a lone body of 60 letters, and a
    /// group of five.
    #[test]
    fn a_long_label_is_read_whole_at_any_width() {
        let bad = cut_labels(&[1280.0, 760.0, 480.0, 360.0]);
        assert!(bad.is_empty(), "{bad:#?}");
    }

    /// Two documents saved in `dir`: one body, named in 60 letters, and
    /// five so named, four mated to the first; none of them is in the
    /// product.
    pub(crate) fn long_named(dir: &std::path::Path) -> (std::path::PathBuf, std::path::PathBuf) {
        let long = |n: usize| {
            format!("Bracket {n} for the left hand rear suspension mounting plate")
                .chars()
                .take(60)
                .collect::<String>()
        };
        let mut one = new_session("door-words-long");
        let body = common::xy_box_in(&mut one, [0.04, 0.04, 0.005]);
        one.pump();
        labelled(&mut one, body, &long(1));
        let saved = |session: &mut DocSession, name: &str| {
            let path = dir.join(name);
            did(session, SessionOp::SaveAsNewDocument(path.clone()));
            path
        };
        let one = saved(&mut one, "one.pncad");
        let mut five = new_session("door-words-five");
        let plate = common::xy_box_in(&mut five, [0.04, 0.04, 0.005]);
        five.pump();
        labelled(&mut five, plate, &long(1));
        for n in 2..=5 {
            let bolt = common::xy_box_in(&mut five, [0.005, 0.005, 0.002 * f64::from(n)]);
            five.pump();
            labelled(&mut five, bolt, &long(usize::try_from(n).expect("small")));
            let copy = placed(&mut five, bolt, "bolt");
            rest_on(&mut five, (copy, bolt), (plate, plate));
        }
        (one, saved(&mut five, "five.pncad"))
    }

    /// Where the product's door is painted cut, in the pane or in the
    /// Checks window, at each of `widths`.
    fn cut_labels(widths: &[f32]) -> Vec<String> {
        let (one, five) = long_named(&common::tempdir("door-words-docs"));
        let mut bad = Vec::new();
        for (what, doc) in [("one", one), ("five", five)] {
            for &w in widths {
                let mut driver = started("door-words-width");
                driver.open(&doc).expect("opens");
                driver.resize(egui::vec2(w, 800.0));
                driver.settle().expect("settles");
                // Clear of the bolts, on the plate.
                let middle = driver.in_viewport(0.55, 0.72).expect("a viewport");
                driver
                    .click_at(
                        middle,
                        egui::PointerButton::Primary,
                        egui::Modifiers::NONE,
                        1,
                    )
                    .expect("clicked");
                driver.settle().expect("settles");
                let runs = door(&driver);
                driver
                    .click(
                        if what == "one" {
                            "checks: 1 note"
                        } else {
                            "checks: 4 notes"
                        },
                        0,
                    )
                    .expect("the window");
                driver.settle().expect("settles");
                let checks = door(&driver).into_iter().filter(|run| {
                    runs.iter()
                        .all(|held| held.allocated.min != run.allocated.min)
                });
                let mut painted = 0;
                for run in runs.iter().cloned().chain(checks) {
                    painted += 1;
                    let seen = run.visible();
                    if seen.is_some_and(|seen| seen.width() + 1.0 < run.allocated.width()) {
                        bad.push(format!(
                            "{what} {w}: {seen:?} of {:?} {:?}",
                            run.allocated, run.text
                        ));
                    }
                }
                assert!(painted >= 2, "{what} {w}: the pane's and the window's");
            }
        }
        bad
    }
}
