//! Reviewer's rows for `open_on_selection`: every selection the tools can
//! open on beside a click on the same thing, what a person did beside what
//! a tool opened on, the body offered after further features, and the
//! strip's owed pan beside a pan by hand.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use common::len;
use pncad::document::{BodyRead, Doc, RecipeNodeId};
use viewer::pickindex::PickIndex;
use viewer::session::{
    BooleanSpec, DocSession, EdgeSelection, PatternRuleSpec, Selection, SessionOp,
};
use viewer::tools::{ToolKind, Tools, Way};

fn square() -> pncad::trace::Chain {
    viewer::test_support::rectangle_chain([0.01, 0.0], 0.004, 0.004)
}

/// A plate and a boss on its top face.
struct Bench {
    session: DocSession,
    plate: RecipeNodeId,
    profile: RecipeNodeId,
    boss: RecipeNodeId,
}

fn bench(tag: &str) -> Bench {
    let tol = pncad::tolerance::witness();
    let mut session = common::inline_without_door(Doc::empty_derived(tag, tol), tol);
    let plate = common::xy_box_in(&mut session, [0.16, 0.04, 0.01]);
    session.pump();
    let top = {
        let index = common::plate_index(&session);
        common::displayed_face_at(&session, &index, &common::down_at(0.0, 0.0))
    };
    let (profile, boss) = common::drawn_boss(&mut session, top, square(), 0.005);
    session.pump();
    Bench {
        session,
        plate,
        profile,
        boss,
    }
}

impl Bench {
    fn boolean(&mut self, spec: BooleanSpec) -> RecipeNodeId {
        let op = common::named(&self.session, spec);
        common::session_insert(&mut self.session, op)
    }

    fn under(&self) -> Option<RecipeNodeId> {
        viewer::world::stands_on(self.session.committed_doc(), self.boss).map(|on| on.node())
    }
}

fn whole(node: RecipeNodeId) -> BodyRead<pncad::document::Formula> {
    BodyRead::plain(node)
}

fn edge_of(index: &PickIndex, node: RecipeNodeId, at: usize) -> Selection {
    Selection::Edge(EdgeSelection {
        name: index
            .edge_name_of(index.edges_in(node, 0)[at])
            .expect("a named edge")
            .clone(),
        node,
        body: 0,
    })
}

fn clicked(tools: &mut Tools, session: &DocSession, index: &PickIndex, picks: &[Selection]) {
    for pick in picks {
        let _ = tools.feed(session.doc(), Ok(index), &[SessionOp::Select(pick.clone())]);
    }
}

fn opened(session: &DocSession, index: &PickIndex, kind: ToolKind, on: &Selection) -> Tools {
    let mut tools = Tools::new();
    tools.open_on(kind, on);
    let _ = tools.feed(session.doc(), Ok(index), &[]);
    tools
}

/// Every tool on a wider set of selections: what it opens on beside what a
/// click on it leaves, notices included. Only a tool that opens holding
/// something else than the click leaves is red; one that opens on nothing
/// where a click would hold or say something is listed.
#[test]
fn review_every_selection_opens_as_its_click() {
    let mut bench = bench("review-matrix");
    let split = {
        let body = common::xy_box_in(&mut bench.session, [0.02, 0.02, 0.02]);
        bench.session.pump();
        let plane = common::cut_across(&bench.session, body, 0.01);
        common::session_insert(
            &mut bench.session,
            SessionOp::AddSplit {
                target: body.into(),
                plane,
            },
        )
    };
    let patterned = common::xy_box_in(&mut bench.session, [0.01, 0.01, 0.03]);
    let pattern = common::session_insert(
        &mut bench.session,
        SessionOp::AddPattern {
            input: patterned.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.02),
            },
        },
    );
    let placed_body = common::xy_box_in(&mut bench.session, [0.01, 0.01, 0.04]);
    let op = common::place_named(bench.session.committed_doc(), placed_body, "spot");
    let copy = common::session_insert(&mut bench.session, op);
    let datum = common::session_insert(
        &mut bench.session,
        SessionOp::AddDatum {
            space: pncad::document::VarId::WORLD,
            seat: None,
        },
    );
    bench.session.pump();
    let index = common::plate_index(&bench.session);
    let doc = bench.session.committed_doc();
    let mut picks: Vec<(String, Selection)> = vec![
        (
            "the plate, consumed by nothing".into(),
            Selection::Node(bench.plate),
        ),
        ("a split whole".into(), Selection::Node(split)),
        ("a pattern whole".into(), Selection::Node(pattern)),
        ("a body placed".into(), Selection::Node(placed_body)),
        ("its copy".into(), Selection::Node(copy)),
        ("a body the pattern read".into(), Selection::Node(patterned)),
        ("a datum".into(), Selection::Node(datum)),
        ("a profile".into(), Selection::Node(bench.profile)),
        ("an edge".into(), edge_of(&index, bench.boss, 0)),
    ];
    for node in doc.ids() {
        for (port, var) in doc.outputs(node).into_iter().enumerate() {
            picks.push((
                format!("output {port} of {}", viewer::tree::name_of(doc, node)),
                Selection::Variable(var),
            ));
        }
    }
    for part in index.parts() {
        picks.push((
            format!(
                "edge of {} body {}",
                viewer::tree::name_of(doc, part.node()),
                part.body()
            ),
            Selection::Edge(EdgeSelection {
                name: index
                    .edge_name_of(index.edges_in(part.node(), part.body())[0])
                    .expect("named")
                    .clone(),
                node: part.node(),
                body: part.body(),
            }),
        ));
    }
    let mut wrong = Vec::new();
    let mut silent = Vec::new();
    for kind in ToolKind::ALL {
        if matches!(kind, ToolKind::Repick | ToolKind::ProfileOnFace) {
            continue;
        }
        for (called, on) in &picks {
            let mut by_click = Tools::new();
            by_click.open(kind);
            let said = by_click.feed(
                bench.session.doc(),
                Ok(&index),
                &[SessionOp::Select(on.clone())],
            );
            let mut seeded = Tools::new();
            seeded.open_on(kind, on);
            let told = seeded.feed(bench.session.doc(), Ok(&index), &[]);
            let state = |tools: &mut Tools, said: &[viewer::tools::ToolNotice]| {
                format!(
                    "{:?} {:?} {:?} {said:?}",
                    tools.holding(),
                    tools.placement().map(|at| at.door().map(|on| on.placement)),
                    tools.take_place(bench.session.committed_doc())
                )
            };
            let (a, b) = (state(&mut seeded, &told), state(&mut by_click, &said));
            if a != b {
                let nothing = told.is_empty() && seeded.holding().is_none();
                let row = format!("{kind:?} on {called}:\n   opened {a}\n   clicked {b}");
                if nothing {
                    silent.push(row);
                } else {
                    wrong.push(row);
                }
            }
        }
    }
    println!("OPENED ON NOTHING, CLICK ANSWERS:\n{}", silent.join("\n"));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A blend opened on an edge, and a shell on a face, then that same thing
/// clicked: `Tools::open_on` says picking everything after opening
/// answers what it would have with nothing selected.
#[test]
fn review_the_seed_clicked_first_is_held_in_a_blend_and_a_shell() {
    let bench = bench("review-toggle");
    let index = common::plate_index(&bench.session);
    let edge = edge_of(&index, bench.boss, 0);
    let face = Selection::Face(common::displayed_face_at(
        &bench.session,
        &index,
        &common::down_at(0.01, 0.0),
    ));
    let mut wrong = Vec::new();
    for (kind, on) in [(ToolKind::Blend, edge), (ToolKind::Shell, face)] {
        let mut tools = opened(&bench.session, &index, kind, &on);
        clicked(
            &mut tools,
            &bench.session,
            &index,
            std::slice::from_ref(&on),
        );
        let mut fresh = Tools::new();
        fresh.open(kind);
        clicked(
            &mut fresh,
            &bench.session,
            &index,
            std::slice::from_ref(&on),
        );
        if tools.holding() != fresh.holding() {
            wrong.push(format!(
                "{kind:?}: opened on it and clicked {:?}, clicked alone {:?}",
                tools.holding(),
                fresh.holding()
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The seed cleared, then picked by hand: work, and picks like any others.
#[test]
fn review_a_seed_cleared_is_forgotten() {
    let bench = bench("review-cleared");
    let index = common::plate_index(&bench.session);
    let (plate, boss) = (Selection::Node(bench.plate), Selection::Node(bench.boss));
    let mut tools = opened(&bench.session, &index, ToolKind::Boolean, &boss);
    tools.boolean_mut().expect("open").clear();
    clicked(
        &mut tools,
        &bench.session,
        &index,
        &[boss.clone(), plate.clone()],
    );
    assert_eq!(tools.leaving_loses(Way::Close, None).len(), 1, "it is work");
    clicked(
        &mut tools,
        &bench.session,
        &index,
        std::slice::from_ref(&boss),
    );
    let mut fresh = Tools::new();
    fresh.open(ToolKind::Boolean);
    clicked(
        &mut fresh,
        &bench.session,
        &index,
        &[boss.clone(), plate, boss],
    );
    assert_eq!(
        tools.boolean().expect("open").picks(),
        fresh.boolean().expect("open").picks(),
        "after a clear, a pick is a pick"
    );
}

/// The plate cut away from another body leaves nothing for the boss to
/// stand on: what is left holds none of the plate.
#[test]
fn review_a_plate_cut_away_is_not_what_the_boss_stands_on() {
    let mut bench = bench("review-cutter");
    let top = {
        let index = common::plate_index(&bench.session);
        common::displayed_face_at(&bench.session, &index, &common::down_at(-0.05, 0.0))
    };
    let wide = viewer::test_support::rectangle_chain([0.0, 0.0], 0.2, 0.2);
    let (_, block) = common::drawn_boss(&mut bench.session, top, wide, 0.002);
    let (plate, boss) = (bench.plate, bench.boss);
    let cut = bench.boolean(BooleanSpec::Subtract {
        from: whole(block),
        tool: vec![whole(plate)],
    });
    let under = viewer::world::stands_on(bench.session.committed_doc(), boss);
    assert_ne!(
        under.map(|on| on.node()),
        Some(cut),
        "the block with the plate's room cut out holds none of the plate"
    );
}

/// The plate joined to a body of another space, by the commit the panel
/// offers: the union reads a copy of the plate, and the plate is in it.
/// `with_boss` joins the boss in the same press.
fn joined_across_spaces(tag: &str, with_boss: bool) -> (Bench, RecipeNodeId) {
    let mut bench = bench(tag);
    let other = common::xy_box_in(&mut bench.session, [0.01, 0.01, 0.02]);
    bench.session.pump();
    let mut members = vec![whole(other), whole(bench.plate)];
    if with_boss {
        members.push(whole(bench.boss));
    }
    let op = bench
        .session
        .combine_offer(&BooleanSpec::Union(members))
        .op
        .expect("the press lands");
    let union = common::session_insert(&mut bench.session, op);
    bench.session.pump();
    (bench, union)
}

/// The offer is the union, or nothing; the plate itself would be joined a
/// second time beside it.
#[test]
fn review_a_plate_joined_across_spaces_is_not_offered_again() {
    let (bench, _) = joined_across_spaces("review-across", false);
    assert_ne!(
        bench.under(),
        Some(bench.plate),
        "the plate is in the union already"
    );
}

/// The boss and the plate are together, so nothing is offered.
#[test]
fn review_nothing_is_offered_where_a_union_across_spaces_holds_both() {
    let (bench, _) = joined_across_spaces("review-across-both", true);
    assert_eq!(bench.under(), None, "the two are together in the union");
}

/// What is offered is a body the picture draws, as `world::stands_on`
/// says: a click on the plate where it stands picks its copy.
#[test]
fn review_the_body_offered_is_drawn_where_the_plate_is_placed() {
    let mut bench = bench("review-placed");
    let op = common::place_named(bench.session.committed_doc(), bench.plate, "spot");
    common::session_insert(&mut bench.session, op);
    bench.session.pump();
    let index = common::plate_index(&bench.session);
    let under = bench.under().expect("something is offered");
    assert!(
        index.parts().iter().any(|part| part.node() == under),
        "{} is offered and not drawn",
        viewer::tree::name_of(bench.session.committed_doc(), under)
    );
}

/// The offer taken, then the seed clicked: held once, where it was
/// clicked, as a click on it is before the offer.
#[test]
fn review_the_seed_clicked_after_the_offer_is_held_once() {
    let bench = bench("review-offer-then-seed");
    let index = common::plate_index(&bench.session);
    let boss = Selection::Node(bench.boss);
    let mut tools = opened(&bench.session, &index, ToolKind::Boolean, &boss);
    let doc = bench.session.committed_doc();
    let under = tools.stands_on(doc).expect("the plate");
    tools.pick_under(doc, under);
    clicked(
        &mut tools,
        &bench.session,
        &index,
        std::slice::from_ref(&boss),
    );
    assert_eq!(
        tools.boolean().expect("open").picks(),
        [bench.plate, bench.boss]
    );
}

/// The offer after each further feature on the plate, listed.
#[test]
fn review_the_offer_after_further_features() {
    let mut rows = Vec::new();
    let mut say = |what: &str, bench: &Bench| {
        let doc = bench.session.committed_doc();
        let index = common::plate_index(&bench.session);
        rows.push(format!(
            "{what}: {:?}, drawn {:?}; the picture: {:?}",
            bench.under().map(|on| viewer::tree::name_of(doc, on)),
            bench
                .under()
                .map(|on| index.parts().iter().any(|part| part.node() == on)),
            index
                .parts()
                .iter()
                .map(|part| viewer::tree::name_of(doc, part.node()))
                .collect::<Vec<_>>()
        ));
    };
    let mut b = bench("review-offer-fillet");
    say("plain", &b);
    let index = common::plate_index(&b.session);
    let Selection::Edge(edge) = edge_of(&index, b.plate, 0) else {
        unreachable!()
    };
    let fillet = |b: &mut Bench, radius: f64| {
        common::session_insert(
            &mut b.session,
            SessionOp::AddFillet {
                target: b.plate,
                radius: len(radius),
                selection: vec![edge.name.clone()],
            },
        )
    };
    fillet(&mut b, 0.001);
    b.session.pump();
    say("fillet", &b);
    let mut b = bench("review-offer-fillet");
    let made = fillet(&mut b, 5.0);
    b.session.pump();
    say("fillet that fails", &b);
    println!(
        "  its status {:?}",
        common::status_of(&b.session.tree_rows(), made)
    );
    let mut b = bench("review-offer-split");
    let plane = common::cut_across(&b.session, b.plate, 0.005);
    common::session_insert(
        &mut b.session,
        SessionOp::AddSplit {
            target: b.plate.into(),
            plane,
        },
    );
    b.session.pump();
    say("split", &b);
    let mut b = bench("review-offer-pattern");
    let plate = b.plate;
    common::session_insert(
        &mut b.session,
        SessionOp::AddPattern {
            input: plate.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.2),
            },
        },
    );
    b.session.pump();
    say("pattern", &b);
    let mut b = bench("review-offer-mirror");
    let plane = common::cut_across(&b.session, b.plate, 0.005);
    common::session_insert(
        &mut b.session,
        SessionOp::AddMirror {
            body: b.plate.into(),
            plane,
        },
    );
    b.session.pump();
    say("mirror", &b);
    let mut b = bench("review-offer-placed");
    let op = common::place_named(b.session.committed_doc(), b.plate, "spot");
    common::session_insert(&mut b.session, op);
    b.session.pump();
    say("plate placed", &b);
    let mut b = bench("review-offer-boss-placed");
    let op = common::place_named(b.session.committed_doc(), b.boss, "spot");
    let copy = common::session_insert(&mut b.session, op);
    b.session.pump();
    say("boss placed", &b);
    println!(
        "  of the boss's copy: {:?}",
        viewer::world::stands_on(b.session.committed_doc(), copy)
    );
    println!("{}", rows.join("\n"));
}

/// Through the app.
#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use egui::{Key, Modifiers, PointerButton, Vec2};
    use viewer::app::drive::Driver;

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn boss_on_a_plate(label: &str) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(Vec2::new(1400.0, 1000.0));
        d.settle().expect("settles");
        for press in [
            "Add",
            "New profile",
            "Add rectangle loop",
            "Extrude",
            "Zoom to fit",
        ] {
            click(&mut d, press);
        }
        let at = d.in_viewport(0.5, 0.4).expect("the viewport is drawn");
        d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
        for press in [
            "Add",
            "New profile on a face…",
            "New profile on a face",
            "Add circle loop",
            "Extrude",
        ] {
            click(&mut d, press);
        }
        d
    }

    /// Where the box `label` stands in the strip.
    fn box_at(d: &Driver, label: &str) -> Option<egui::Pos2> {
        let header = d.find("Find a node", 0).expect("the header").y;
        d.screen()
            .iter()
            .find(|landed| {
                landed.text == label
                    && (header + 10.0..header + 125.0).contains(&landed.allocated.center().y)
            })
            .map(|landed| landed.allocated.center())
    }

    fn commit_under_a_resting_pointer(label: &str, around: bool) -> (Driver, egui::Pos2) {
        let mut d = boss_on_a_plate(label);
        if around {
            click(&mut d, "Around the selection");
        }
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        click(&mut d, "Pick Extrude 1 too");
        let on = box_at(&d, "Extrude 2").expect("in the strip");
        d.rest_at(on);
        for _ in 0..80 {
            if d.focused().as_deref() == Some("Commit boolean") {
                break;
            }
            d.key(Key::Tab, Modifiers::NONE).expect("pressed");
        }
        assert_eq!(d.focused().as_deref(), Some("Commit boolean"));
        d.key(Key::Enter, Modifiers::NONE).expect("pressed");
        d.settle().expect("settles");
        (d, on)
    }

    /// The person pans the strip while the pan for the new node waits:
    /// theirs is the last word.
    #[test]
    fn review_a_pan_by_hand_outlives_the_pan_that_waited() {
        let (mut d, on) = commit_under_a_resting_pointer("review-strip-hand", false);
        let from = egui::pos2(on.x + 260.0, on.y);
        d.drag(
            from,
            from + Vec2::new(-60.0, 10.0),
            PointerButton::Primary,
            Modifiers::NONE,
            10,
        )
        .expect("dragged");
        d.settle().expect("settles");
        let panned = box_at(&d, "Extrude 2");
        assert!(panned.is_some(), "the premise: {}", d.dump());
        let away = d.in_viewport(0.05, 0.05).expect("the viewport");
        d.rest_at(away);
        d.settle().expect("settles");
        assert_eq!(box_at(&d, "Extrude 2"), panned, "where the person put it");
    }

    /// The same commit with the strip drawn around the selection.
    #[test]
    fn review_the_strip_around_the_selection_waits_for_the_pointer_too() {
        let (d, on) = commit_under_a_resting_pointer("review-strip-around-2", true);
        assert_eq!(
            box_at(&d, "Extrude 2").map(|at| at.y),
            Some(on.y),
            "no box moves down or up"
        );
    }

    /// Tab until `label` has the keyboard.
    fn tab_to(d: &mut Driver, label: &str) -> bool {
        for _ in 0..90 {
            if d.focused().as_deref() == Some(label) {
                return true;
            }
            d.key(Key::Tab, Modifiers::NONE).expect("pressed");
        }
        false
    }

    /// The keyboard on each of a selection's buttons, held blocks' and
    /// profile editor rows' among them, then another thing selected: by a
    /// click in the graph, a click in the picture, and an undo by its
    /// keys. It is on no button of what is selected then.
    #[test]
    fn review_a_new_selection_leaves_the_keyboard_on_none_of_its_buttons() {
        let mut passed = Vec::new();
        let mut d = boss_on_a_plate("review-keyboard-next");
        for (from, button) in [
            ("Extrude 2", "Delete"),
            ("Extrude 2", "Add to the product"),
            ("Profile 2", "Extrude"),
            ("Profile 2", "Remove loop"),
            ("Profile 2", "Add circle loop"),
        ] {
            for way in ["graph", "picture", "undo"] {
                click(&mut d, "Fit");
                click(&mut d, from);
                if !tab_to(&mut d, button) {
                    passed.push(format!("{button} is not reached on {from}"));
                    continue;
                }
                let before = d.session().selection().clone();
                match way {
                    "graph" => {
                        let to = if from == "Profile 2" {
                            "Profile 1"
                        } else {
                            "Extrude 1"
                        };
                        click(&mut d, "Fit");
                        click(&mut d, to);
                    }
                    "picture" => {
                        let at = d.in_viewport(0.35, 0.65).expect("drawn");
                        d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
                            .expect("clicked");
                        d.settle().expect("settles");
                    }
                    _ => {
                        let command = Modifiers {
                            ctrl: true,
                            command: true,
                            ..Modifiers::NONE
                        };
                        d.key(Key::Z, command).expect("pressed");
                        d.settle().expect("settles");
                    }
                }
                let moved = *d.session().selection() != before;
                let on = d.focused();
                println!("{from} / {button} / {way}: moved {moved}, on {on:?}");
                if moved && on.is_some() {
                    passed.push(format!("{from}, {button}, {way}: on {on:?}"));
                }
                if way == "undo" {
                    click(&mut d, "Redo");
                }
            }
        }
        assert!(passed.is_empty(), "{}", passed.join("\n"));
    }

    /// A fold open on one selection is open on the next.
    #[test]
    fn review_a_fold_stays_open_across_a_selection() {
        let mut d = boss_on_a_plate("review-fold");
        click(&mut d, "Display");
        let open = d.dump().lines().count();
        click(&mut d, "Display");
        let shut = d.dump().lines().count();
        assert!(open > shut, "the premise");
        click(&mut d, "Display");
        click(&mut d, "Fit");
        click(&mut d, "Extrude 1");
        let there = d.dump().lines().count();
        click(&mut d, "Display");
        assert!(
            there > d.dump().lines().count(),
            "it was open: {}",
            d.dump()
        );
    }

    /// The Place tool's offer goes with the body it is of, and comes to
    /// nothing after an undo; the press names the space it writes.
    #[test]
    fn review_the_place_offer_goes_with_its_body() {
        let mut d = boss_on_a_plate("review-place-offer");
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        assert!(d.dump().contains("Place Extrude 2 into"), "{}", d.dump());
        click(&mut d, "Undo");
        assert!(!d.dump().contains("Place Extrude 2 into"), "{}", d.dump());
        click(&mut d, "Redo");
        println!("after redo:\n{}", d.dump());
        click(&mut d, "Close");
    }

    /// The boss joined to its plate by the keyboard alone, from the boss
    /// made on.
    #[test]
    fn review_an_open_tool_joins_a_boss_by_the_keyboard() {
        let mut d = boss_on_a_plate("review-keys");
        // By the mouse: Enter on an entry of a menu does nothing on main.
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        for button in ["Pick Extrude 1 too", "Commit boolean"] {
            let mut tabs = 0;
            while d.focused().as_deref() != Some(button) {
                tabs += 1;
                assert!(tabs < 90, "Tab reaches {button}: {}", d.dump());
                d.key(Key::Tab, Modifiers::NONE).expect("pressed");
            }
            println!("{button}: {tabs} tabs");
            d.key(Key::Enter, Modifiers::NONE).expect("pressed");
            d.settle().expect("settles");
        }
        assert!(d.shows("Union 1"), "{}", d.dump());
        assert_eq!(d.focused(), None);
    }
}
