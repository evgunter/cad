//! **A tool opens on what is selected, and a commit shows what it made**
//! (`crates/viewer/README.md`, "One open tool"): what is selected is the
//! first pick of any tool that takes it, through the door a click goes
//! through, and is not work lost when the tool closes; the Boolean tool
//! offers the body its one pick stands on.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;
use common::len;
use pncad::document::{Doc, RecipeNodeId};
use pncad::topo::BooleanOp;
use viewer::pickindex::PickIndex;
use viewer::session::{
    BooleanSpec, DocSession, EdgeSelection, PatternRuleSpec, Selection, SessionOp,
};
use viewer::tools::{ToolKind, Tools, Way};

/// A plate with a boss drawn on its top face, a free profile, a pattern of
/// a second box, and a datum.
struct Bench {
    session: DocSession,
    index: PickIndex,
    plate: RecipeNodeId,
    boss: RecipeNodeId,
    /// One selection of every kind a person can make.
    selections: Vec<(&'static str, Selection)>,
}

/// A 4 mm square, 10 mm along the face it is drawn on.
fn square() -> pncad::trace::Chain {
    viewer::test_support::rectangle_chain([0.01, 0.0], 0.004, 0.004)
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
    let free = common::rectangle_in(&mut session, 0.01, 0.01);
    let patterned = common::xy_box_in(&mut session, [0.01, 0.01, 0.01]);
    let pattern = common::session_insert(
        &mut session,
        SessionOp::AddPattern {
            input: patterned.into(),
            count: 2,
            rule: PatternRuleSpec::Linear {
                direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
                spacing: len(0.02),
            },
        },
    );
    let datum = common::session_insert(
        &mut session,
        SessionOp::AddDatum {
            space: pncad::document::VarId::WORLD,
            seat: None,
        },
    );
    session.pump();
    let index = common::plate_index(&session);
    let (_, eval) = session.landed_pair().expect("landed");
    let face = index
        .face_at_for(eval, &common::down_at(0.01, 0.0), &session.display_view())
        .expect("the pick answers")
        .expect("the ray meets the boss's top");
    assert_eq!(face.node, boss, "the premise: the boss is on top");
    let edge = EdgeSelection {
        name: index
            .edge_name_of(index.edges_in(boss, 0)[0])
            .expect("a named edge")
            .clone(),
        node: boss,
        body: 0,
    };
    let doc = session.committed_doc();
    let selections = vec![
        ("nothing", Selection::None),
        ("the plate", Selection::Node(plate)),
        ("the boss", Selection::Node(boss)),
        ("a free profile", Selection::Node(free)),
        ("a profile on a face", Selection::Node(profile)),
        ("a pattern", Selection::Node(pattern)),
        ("a datum", Selection::Node(datum)),
        (
            "a frame",
            Selection::Variable(doc.output(datum, 0).expect("the datum's frame")),
        ),
        ("a face", Selection::Face(face)),
        ("an edge", Selection::Edge(edge)),
    ];
    Bench {
        session,
        index,
        plate,
        boss,
        selections,
    }
}

impl Bench {
    /// `picks` clicked, one a frame.
    fn click(&self, tools: &mut Tools, picks: &[Selection]) {
        for pick in picks {
            let _ = tools.feed(
                self.session.doc(),
                Ok(&self.index),
                &[SessionOp::Select(pick.clone())],
            );
        }
    }

    /// `kind` opened with `selected` selected, one frame on.
    fn opened(&self, kind: ToolKind, selected: &Selection) -> Tools {
        let mut tools = Tools::new();
        tools.open_on(kind, selected);
        self.click(&mut tools, &[]);
        let _ = tools.feed(self.session.doc(), Ok(&self.index), &[]);
        tools
    }

    /// `kind` opened with nothing selected and `picks` clicked.
    fn clicked(&self, kind: ToolKind, picks: &[Selection]) -> Tools {
        let mut tools = Tools::new();
        tools.open(kind);
        self.click(&mut tools, picks);
        tools
    }

    fn pick(&self, called: &str) -> Selection {
        self.selections
            .iter()
            .find_map(|(name, pick)| (*name == called).then(|| pick.clone()))
            .expect("a selection of the bench")
    }
}

/// What the open tool holds, and for the Place tool what it asked for.
fn held(tools: &mut Tools, doc: &Doc<pncad::document::ProfileProgram>) -> String {
    format!(
        "{:?} {:?} {:?}",
        tools.holding(),
        tools
            .placement()
            .map(|tool| tool.door().map(|door| door.placement)),
        tools.take_place(doc)
    )
}

/// **Every tool opened with something selected holds what a click on it
/// holds.** Over every tool there is and every kind of selection. Red
/// where a tool is left out, or where one opens on a thing its click does
/// not hold; the count is red where nothing is seeded at all.
#[test]
fn every_tool_opens_on_the_selection_as_a_click_on_it_would_be_held() {
    let bench = bench("open-on-every-tool");
    let doc = bench.session.committed_doc();
    let mut seeded = Vec::new();
    for kind in ToolKind::ALL {
        // Opened on a slot, and by the create bar's own latch.
        if matches!(kind, ToolKind::Repick | ToolKind::ProfileOnFace) {
            continue;
        }
        let empty = held(&mut bench.clicked(kind, &[]), doc);
        let mut takes = 0;
        for (called, selection) in &bench.selections {
            let opened = held(&mut bench.opened(kind, selection), doc);
            let clicked = held(
                &mut bench.clicked(kind, std::slice::from_ref(selection)),
                doc,
            );
            if opened != empty {
                assert_eq!(opened, clicked, "{kind:?} opened on {called}");
                takes += 1;
            }
        }
        seeded.push((kind, takes));
    }
    let took = |kind| {
        seeded
            .iter()
            .find_map(|(each, takes)| (*each == kind).then_some(*takes))
    };
    for (kind, takes) in [
        // Two bodies, the pattern, and the face and the edge for theirs.
        (ToolKind::Boolean, 5),
        (ToolKind::Pattern, 5),
        (ToolKind::Assertion, 5),
        // The pattern and the datum, which have a placement to edit; a
        // body is offered, and not held.
        (ToolKind::Place, 2),
        // A datum and its frame are planes too.
        (ToolKind::Split, 7),
        (ToolKind::Mirror, 7),
        // The pattern alone is several.
        (ToolKind::Part, 1),
        (ToolKind::Loft, 2),
        (ToolKind::Sweep, 2),
        (ToolKind::Blend, 1),
        // Three nodes with a body, and the face, which opens it.
        (ToolKind::Shell, 4),
        // The face, the datum and its frame, each a plane.
        (ToolKind::Draft, 3),
    ] {
        assert_eq!(took(kind), Some(takes), "{kind:?}: {seeded:?}");
    }
}

/// **A selection a tool cannot take opens it as today**: a profile is no
/// member, a body no section, a face no edge. Red where the wrong node is
/// seated.
#[test]
fn a_tool_with_nothing_it_takes_selected_opens_holding_nothing() {
    let bench = bench("open-on-nothing");
    for (kind, called) in [
        (ToolKind::Boolean, "a free profile"),
        (ToolKind::Boolean, "a datum"),
        (ToolKind::Loft, "the boss"),
        (ToolKind::Sweep, "the boss"),
        (ToolKind::Blend, "a face"),
        (ToolKind::Part, "the boss"),
        (ToolKind::Shell, "a free profile"),
        (ToolKind::Draft, "the boss"),
    ] {
        let tools = bench.opened(kind, &bench.pick(called));
        assert_eq!(tools.open_kind(), Some(kind));
        assert_eq!(tools.holding(), None, "{kind:?} opened on {called}");
    }
}

/// **What a tool opened on is not work lost**: closing it says nothing,
/// before and after; one pick more, and both are said. Red where the
/// seed counts as a pick, or a real pick after it does not.
#[test]
fn closing_a_tool_holding_only_what_it_opened_on_loses_nothing() {
    let bench = bench("open-on-untouched");
    for kind in ToolKind::ALL {
        for (called, selection) in &bench.selections {
            let mut tools = bench.opened(kind, selection);
            assert!(
                tools.leaving_loses(Way::Close, None).is_empty(),
                "{kind:?} opened on {called}"
            );
            tools.close();
            assert!(!tools.has_dropped(), "{kind:?} opened on {called}");
        }
    }
    // Clicked by the person too, it is theirs, whether that click adds a
    // pick or puts the same one back in its seat.
    for kind in [
        ToolKind::Boolean,
        ToolKind::Split,
        ToolKind::Pattern,
        ToolKind::Mirror,
    ] {
        let boss = Selection::Node(bench.boss);
        let mut tools = bench.opened(kind, &boss);
        bench.click(&mut tools, &[boss]);
        assert_eq!(tools.leaving_loses(Way::Close, None).len(), 1, "{kind:?}");
    }
    let mut tools = bench.opened(ToolKind::Boolean, &Selection::Node(bench.boss));
    bench.click(&mut tools, &[Selection::Node(bench.plate)]);
    assert_eq!(tools.leaving_loses(Way::Close, None).len(), 1);
    tools.close();
    let lost = format!("{:?}", tools.take_dropped(None));
    assert!(
        lost.contains("member 1") && lost.contains("member 2"),
        "{lost}"
    );
}

/// **Picking everything after opening answers what it does with nothing
/// selected**, in whichever order. Red where the thing picked again is
/// held twice, or keeps the place it opened in.
#[test]
fn picking_what_the_tool_opened_on_holds_it_once_where_it_was_picked() {
    let bench = bench("open-on-repicked");
    let (plate, boss) = (Selection::Node(bench.plate), Selection::Node(bench.boss));
    let (free, on_face) = (
        bench.pick("a free profile"),
        bench.pick("a profile on a face"),
    );
    for (kind, one, other) in [
        (ToolKind::Boolean, &boss, &plate),
        (ToolKind::Assertion, &boss, &plate),
        (ToolKind::Pattern, &boss, &plate),
        (ToolKind::Loft, &free, &on_face),
    ] {
        for picks in [[one.clone(), other.clone()], [other.clone(), one.clone()]] {
            let mut tools = bench.opened(kind, one);
            bench.click(&mut tools, &picks);
            assert_eq!(
                tools.holding(),
                bench.clicked(kind, &picks).holding(),
                "{kind:?} opened on {one:?}, then {picks:?}"
            );
        }
    }
    // Picked again after that, it is a pick like any other.
    let mut tools = bench.opened(ToolKind::Boolean, &boss);
    bench.click(&mut tools, &[boss.clone(), boss]);
    assert_eq!(tools.boolean().expect("open").picks(), [bench.boss; 2]);
}

/// **Two faces of the body a measure opened on are two seats**: the
/// second face is not the first picked again.
#[test]
fn a_second_face_of_the_same_body_is_the_assertions_second_seat() {
    let bench = bench("open-on-two-faces");
    let first = bench.pick("a face");
    let second = Selection::Face(common::displayed_face_at(
        &bench.session,
        &bench.index,
        &common::along_x(1.0, 0.0, 0.012),
    ));
    assert_eq!(first.seat_node(), second.seat_node(), "the premise");
    let mut tools = bench.opened(ToolKind::Assertion, &first);
    bench.click(&mut tools, std::slice::from_ref(&second));
    let tool = tools.assertion().expect("open");
    assert_eq!((tool.face(0), tool.face(1)), (first.face(), second.face()));
}

/// **The Boolean tool offers the body its one pick stands on**, and the
/// offer taken holds that body first, so a subtraction keeps it. Red
/// where it is offered for a body on nothing, with two held, or second.
#[test]
fn the_boolean_tool_offers_the_body_its_pick_stands_on() {
    let bench = bench("open-on-stands-on");
    let doc = bench.session.committed_doc();
    let standing = bench.session.run_standing();
    let mut tools = bench.opened(ToolKind::Boolean, &Selection::Node(bench.boss));
    let under = tools
        .stands_on(doc, &standing)
        .expect("the boss stands on the plate");
    assert_eq!((under.node(), under.body()), (bench.plate, 0));
    tools.pick_under(doc, under);
    assert_eq!(
        tools.boolean().expect("open").picks(),
        [bench.plate, bench.boss]
    );
    assert_eq!(tools.stands_on(doc, &standing), None, "two are held");
    tools
        .boolean_mut()
        .expect("open")
        .set_operation(BooleanOp::Subtract);
    assert_eq!(
        tools.boolean().expect("open").picks(),
        [bench.plate, bench.boss],
        "the plate is kept"
    );
    let on_nothing = bench.opened(ToolKind::Boolean, &Selection::Node(bench.plate));
    assert_eq!(on_nothing.stands_on(doc, &standing), None);
}

/// **A click on the body the tool's own pick stands on seats it as the
/// offer does**, first, under every operation, so that a subtraction
/// keeps it, whether chosen before the click or after; and it is the
/// person's pick from then on, so what they pick next goes after both.
/// Red where the click fills the next seat.
#[test]
fn a_click_on_the_body_stood_on_goes_ahead_of_the_tools_own_pick() {
    let bench = bench("open-on-click-under");
    for &op in BooleanOp::ALL {
        let mut tools = bench.opened(ToolKind::Boolean, &Selection::Node(bench.boss));
        tools.boolean_mut().expect("open").set_operation(op);
        bench.click(&mut tools, &[Selection::Node(bench.plate)]);
        assert_eq!(
            tools.boolean().expect("open").picks(),
            [bench.plate, bench.boss],
            "{op:?}"
        );
        let other = bench
            .selections
            .iter()
            .find(|(name, _)| *name == "a pattern");
        let (_, other) = other.expect("a pattern").clone();
        bench.click(&mut tools, core::slice::from_ref(&other));
        let picks = tools.boolean().expect("open").picks();
        assert_eq!(picks[..2], [bench.plate, bench.boss], "{op:?}");
        assert_eq!(picks.len(), 3, "{op:?}");
        tools
            .boolean_mut()
            .expect("open")
            .set_operation(BooleanOp::Subtract);
        assert_eq!(tools.boolean().expect("open").picks(), picks, "{op:?}");
    }
}

/// **A click on a split's other half is not a click on the half stood
/// on**: the pick keeps its place, and that half goes after it. Red where
/// the click is matched by its node alone, which seats the half under the
/// boss for a click on the one beside it.
#[test]
fn a_click_on_the_other_half_is_a_pick_of_its_own() {
    let tol = pncad::tolerance::witness();
    let doc = Doc::empty_derived("open-on-other-half", tol);
    let mut session = common::inline_without_door(doc, tol);
    let block = common::xy_box_in(&mut session, [0.16, 0.04, 0.02]);
    session.pump();
    let plane = common::cut_across(&session, block, 0.01);
    let target = block.into();
    let split = common::session_insert(&mut session, SessionOp::AddSplit { target, plane });
    session.pump();
    let faces = |session: &viewer::session::DocSession| {
        let index = common::plate_index(session);
        [
            common::displayed_face_at(session, &index, &common::down_at(0.0, 0.0)),
            common::displayed_face_at(session, &index, &common::up_at(0.0, 0.0)),
        ]
    };
    let [top, _] = faces(&session);
    assert_eq!(top.node, split, "the premise");
    let (_, boss) = common::drawn_boss(&mut session, top, square(), 0.005);
    session.pump();
    let index = common::plate_index(&session);
    let [top, under] = faces(&session);
    assert_ne!(top.body, under.body, "the premise: two halves");
    for (half, first) in [(top, split), (under, boss)] {
        let mut tools = Tools::new();
        tools.open_on(ToolKind::Boolean, &Selection::Node(boss));
        let _ = tools.feed(session.doc(), Ok(&index), &[]);
        let click = SessionOp::Select(Selection::Face(half));
        let _ = tools.feed(session.doc(), Ok(&index), &[click]);
        let picks = tools.boolean().expect("open").picks();
        assert_eq!(picks.len(), 2);
        assert_eq!(picks[0], first);
    }
}

/// **Where the person picked both, their order holds**: in a tool opened
/// empty, and in one opened on the boss that they then picked themselves.
/// Red where every click on the plate goes first.
#[test]
fn two_bodies_a_person_picked_keep_their_order() {
    let bench = bench("open-on-both-picked");
    let picks = [Selection::Node(bench.boss), Selection::Node(bench.plate)];
    let mut on_boss = bench.opened(ToolKind::Boolean, &picks[0]);
    bench.click(&mut on_boss, &picks);
    let mut on_nothing = bench.clicked(ToolKind::Boolean, &picks);
    for tools in [&mut on_boss, &mut on_nothing] {
        tools
            .boolean_mut()
            .expect("open")
            .set_operation(BooleanOp::Subtract);
        assert_eq!(
            tools.boolean().expect("open").picks(),
            [bench.boss, bench.plate]
        );
    }
}

/// **What the body has gone into since is what is offered**, and nothing
/// once the two are together. Red where the plate a union already holds
/// is offered, which would leave that union beside the new one.
#[test]
fn the_body_offered_is_the_one_drawn_now() {
    let mut bench = bench("open-on-gone-into");
    let doc = bench.session.committed_doc().clone();
    let other = common::xy_box_in(&mut bench.session, [0.01, 0.01, 0.02]);
    assert_eq!(
        viewer::world::stands_on(&doc, &bench.session.run_standing(), other),
        None
    );
    let whole = |node: RecipeNodeId| pncad::document::BodyRead::plain(node);
    let spec = BooleanSpec::Union(vec![whole(bench.plate), whole(other)]);
    let op = common::named(&bench.session, spec);
    let union = common::session_insert(&mut bench.session, op);
    let doc = bench.session.committed_doc();
    let under = viewer::world::stands_on(doc, &bench.session.run_standing(), bench.boss)
        .expect("still on it");
    assert_eq!(under.node(), union);
    let spec = BooleanSpec::Union(vec![whole(union), whole(bench.boss)]);
    let op = common::named(&bench.session, spec);
    common::session_insert(&mut bench.session, op);
    assert_eq!(
        viewer::world::stands_on(
            bench.session.committed_doc(),
            &bench.session.run_standing(),
            bench.boss
        ),
        None,
        "the boss is in it already"
    );
}

/// The same, through the app: what a person sees and presses.
#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use egui::{Key, Modifiers, PointerButton, Vec2};
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn vclick(d: &mut Driver, fx: f32, fy: f32) {
        let at = d.in_viewport(fx, fy).expect("the viewport is drawn");
        d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    fn key(d: &mut Driver, key: Key) {
        d.key(key, Modifiers::NONE).expect("pressed");
        d.settle().expect("settles");
    }

    /// Tab until `label` has the keyboard.
    fn tab_to(d: &mut Driver, label: &str) {
        for _ in 0..80 {
            if d.focused().as_deref() == Some(label) {
                return;
            }
            // A frame each way, settling nothing: Tab changes no document.
            for pressed in [true, false] {
                d.step(vec![egui::Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }]);
            }
        }
        panic!("Tab reaches `{label}`: {}", d.dump());
    }

    fn empty(label: &str) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(Vec2::new(1400.0, 1000.0));
        d.settle().expect("settles");
        d
    }

    /// The row's own steps: a plate, a profile on its top face, a circle
    /// in it, `Extrude`. The boss, `Extrude 2`, is selected.
    fn boss_on_a_plate(label: &str) -> Driver {
        let mut d = empty(label);
        for press in [
            "Add",
            "New profile",
            "Add rectangle loop",
            "Extrude",
            "Zoom to fit",
        ] {
            click(&mut d, press);
        }
        vclick(&mut d, 0.5, 0.4);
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

    /// The label of the node selected.
    fn selected(d: &Driver) -> String {
        match d.session().selection() {
            Selection::Node(node) => viewer::nodes::name_of(d.session().committed_doc(), *node),
            other => panic!("a node is selected: {other:?}"),
        }
    }

    /// Whether `label`'s box is in the graph strip, its name wholly on
    /// screen.
    fn in_the_strip(d: &Driver, label: &str) -> bool {
        common::box_in_strip(d, label).is_some_and(|landed| {
            let seen = landed.visible().expect("on screen");
            (seen.height() - landed.allocated.height()).abs() < 0.5
        })
    }

    /// **The boss joined to its plate in three presses**, the bodies
    /// neither picked again nor the result looked for. Red on what the
    /// tool holds as it opens, on the offer, and on the strip, where the
    /// new node's box stayed out of view.
    #[test]
    fn a_boss_is_joined_to_the_plate_it_stands_on_without_picking_either() {
        let mut d = boss_on_a_plate("open-on-boss");
        assert_eq!(selected(&d), "Extrude 2");
        assert!(in_the_strip(&d, "Extrude 2"), "{}", d.dump());
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        assert!(d.shows("member 1: Extrude 2"), "{}", d.dump());
        click(&mut d, "Pick Extrude 1 too");
        assert!(
            d.shows("member 1: Extrude 1; member 2: Extrude 2"),
            "{}",
            d.dump()
        );
        assert!(
            !d.dump().contains("Pick Extrude"),
            "it is taken: {}",
            d.dump()
        );
        click(&mut d, "Commit boolean");
        assert_eq!(selected(&d), "Union 1");
        assert!(in_the_strip(&d, "Union 1"), "{}", d.dump());
        assert_eq!(d.focused(), None, "nobody reached for a button");
    }

    /// **The plate clicked in the picture is the body kept**, as the offer
    /// has it, and the tool says so both before the click and after. Red
    /// where the click makes the plate the body removed.
    #[test]
    fn a_click_on_the_plate_keeps_it_and_cuts_the_boss() {
        let mut d = boss_on_a_plate("open-on-cut");
        for press in ["Combine", "Boolean tool…", "subtract"] {
            click(&mut d, press);
        }
        // Neither the line nor the prompt gives the boss a role that the
        // click takes away.
        assert!(d.shows("picked: Extrude 2"), "{}", d.dump());
        assert!(d.dump().contains("pick the other body"), "{}", d.dump());
        assert!(d.shows("no other body picked yet"), "{}", d.dump());
        assert!(!d.dump().contains("body kept"), "{}", d.dump());
        assert!(!d.dump().contains("body removed"), "{}", d.dump());
        assert!(!d.dump().contains("the body to keep"), "{}", d.dump());
        let turned = "picking Extrude 1 keeps Extrude 1 and removes Extrude 2";
        assert!(d.dump().contains(turned), "{}", d.dump());
        vclick(&mut d, 0.33, 0.66);
        let kept = "body kept: Extrude 1; body removed: Extrude 2";
        assert!(d.shows(kept), "{}", d.dump());
        assert!(!d.dump().contains("picking Extrude"), "{}", d.dump());
        let cut = "this cuts Extrude 2 out of Extrude 1, which stays";
        assert!(d.dump().contains(cut), "{}", d.dump());
        click(&mut d, "Clear picks");
        for (fx, fy) in [(0.5, 0.4), (0.33, 0.66)] {
            vclick(&mut d, fx, fy);
        }
        let own = "body kept: Extrude 2; body removed: Extrude 1";
        assert!(d.shows(own), "the person's order: {}", d.dump());
        let cut = "this cuts Extrude 1 out of Extrude 2, which stays";
        assert!(d.dump().contains(cut), "{}", d.dump());
    }

    /// **The Place tool offers the body it opens on, and places it on the
    /// press**, one step that undo takes back. Red where opening places
    /// it, and where the offer is not made or stays once taken.
    #[test]
    fn the_place_tool_offers_the_body_it_opens_on() {
        let mut d = boss_on_a_plate("open-on-place");
        let steps = d.session().history().len();
        click(&mut d, "Assemble");
        click(&mut d, "Place…");
        assert_eq!(d.session().history().len(), steps, "opening writes nothing");
        assert_eq!(selected(&d), "Extrude 2");
        click(&mut d, "Place Extrude 2 into the space of Extrude 1");
        assert_eq!(d.session().history().len(), steps + 1, "{}", d.dump());
        assert!(
            d.dump().contains("editing the copy of Extrude 2"),
            "{}",
            d.dump()
        );
        assert!(!d.dump().contains("Place Extrude 2 into"), "{}", d.dump());
        click(&mut d, "Undo");
        assert!(!d.dump().contains("editing the copy"), "{}", d.dump());
    }

    /// **A box scrolled up under the strip's header takes no click of the
    /// header's**: `Fit` over one fits, and selects nothing. Red where a
    /// box partly in view is hit where it is not drawn.
    #[test]
    fn a_box_scrolled_under_the_strips_header_leaves_fit_its_click() {
        let mut d = boss_on_a_plate("open-on-fit");
        click(&mut d, "Fit");
        assert_eq!(selected(&d), "Extrude 2");
    }

    /// **A tool opened and cancelled says nothing was lost**: the
    /// selection it opened on is still there. Red where the seed is said
    /// as a pick let go of.
    #[test]
    fn a_tool_opened_and_cancelled_says_no_pick_was_lost() {
        let mut d = boss_on_a_plate("open-on-cancel");
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        let quiet = d.dump();
        click(&mut d, "Cancel");
        assert_eq!(selected(&d), "Extrude 2");
        for word in ["let go", "pick lost", "picks", "member"] {
            assert!(!d.dump().contains(word), "`{word}`: {}\n{quiet}", d.dump());
        }
    }

    /// **Nothing in the strip moves under a pointer resting on it**: a
    /// boolean committed by the keyboard brings its node into view once
    /// the pointer has left. Red where the pan does not wait, and where
    /// it never comes.
    #[test]
    fn the_strip_waits_for_the_pointer_to_leave_before_it_pans() {
        let mut d = boss_on_a_plate("open-on-strip-rest");
        click(&mut d, "Combine");
        click(&mut d, "Boolean tool…");
        click(&mut d, "Pick Extrude 1 too");
        let on = d.find("Extrude 2", 0).expect("the box is in the strip");
        d.rest_at(on);
        tab_to(&mut d, "Commit boolean");
        // How far down the boss's box stands: joining two bodies sets their
        // boxes apart sideways, and the pan to the new one, which stands
        // under them, is down.
        let boss_at = |d: &Driver| {
            let boss = common::box_in_strip(d, "Extrude 2");
            boss.expect("in the strip").allocated.center().y
        };
        let before = boss_at(&d);
        key(&mut d, Key::Enter);
        assert_eq!(selected(&d), "Union 1");
        assert_eq!(d.focused(), None, "nobody reached for a button of it");
        assert!(!in_the_strip(&d, "Union 1"), "the premise: out of view");
        assert_eq!(boss_at(&d), before, "no box moves down or up");
        let away = d.in_viewport(0.05, 0.05).expect("the viewport");
        d.rest_at(away);
        d.settle().expect("settles");
        assert!(in_the_strip(&d, "Union 1"), "{}", d.dump());
    }

    /// **A blend opens on its steps, and a body picked in the graph is a
    /// body to `Select all edges`.** Red on the freeze note, which headed
    /// the form, and on the count, which stayed at none.
    #[test]
    fn a_blend_opens_on_its_steps_and_takes_a_body_picked_in_the_graph() {
        let mut d = boss_on_a_plate("open-on-blend");
        click(&mut d, "Fit");
        click(&mut d, "Extrude 1");
        assert_eq!(selected(&d), "Extrude 1");
        click(&mut d, "Reshape");
        click(&mut d, "Blend tool…");
        assert!(
            d.dump()
                .contains("pick the edges, commit, then type the size"),
            "{}",
            d.dump()
        );
        assert!(!d.dump().contains("freeze at commit"), "{}", d.dump());
        click(&mut d, "Select all edges");
        assert!(d.dump().contains("12 edges picked"), "{}", d.dump());
        click(&mut d, "If the body changes later");
        assert!(d.dump().contains("freeze at commit"), "{}", d.dump());
        click(&mut d, "Cancel");
        click(&mut d, "Reshape");
        click(&mut d, "Shell tool…");
        assert!(!d.dump().contains("freeze at commit"), "{}", d.dump());
    }

    /// **The keyboard is never on a button that took another's place**:
    /// from each button of the profile editor, Enter leaves it where it
    /// was or lets it go. Red on `Remove loop`, which `Add rectangle
    /// loop` and `Clear` handed it to, and on any other label.
    #[test]
    fn a_button_pressed_by_the_keyboard_hands_it_to_no_other() {
        let started = |label: &str| {
            let mut d = empty(label);
            for press in [
                "Add",
                "New profile",
                "Add rectangle loop",
                "Add circle loop",
            ] {
                click(&mut d, press);
            }
            d
        };
        let mut pressed = Vec::new();
        for (at, button) in [
            "Remove loop",
            "Clear",
            "Add circle loop",
            "Add rectangle loop",
            "Add path loop",
            "Delete",
        ]
        .into_iter()
        .enumerate()
        {
            let mut d = started(&format!("open-on-focus-{at}"));
            tab_to(&mut d, button);
            key(&mut d, Key::Enter);
            pressed.push((button, d.focused()));
        }
        for (button, focused) in &pressed {
            let kept = focused.as_deref() == Some(*button) && button.starts_with("Add");
            assert!(kept || focused.is_none(), "{pressed:?}");
        }
    }

    /// **A change of selection leaves the keyboard on no button of what
    /// is now selected**: a press that makes a node is not a reach for a
    /// button of that node. Red where the pane's buttons keep their ids
    /// across a selection.
    #[test]
    fn a_press_that_makes_a_node_leaves_the_keyboard_on_none_of_its_buttons() {
        let mut d = empty("open-on-focus-select");
        for press in ["Add", "New profile", "Add rectangle loop"] {
            click(&mut d, press);
        }
        for (press, made) in [("Extrude", "Extrude 1"), ("Commit blend", "Fillet 1")] {
            if press != "Extrude" {
                click(&mut d, "Reshape");
                click(&mut d, "Blend tool…");
                click(&mut d, "Select all edges");
            }
            tab_to(&mut d, press);
            key(&mut d, Key::Enter);
            assert_eq!(selected(&d), made);
            // The first value of what was made is the one place it goes.
            let focused = d.focused();
            assert!(
                focused.as_deref().is_none_or(|on| on.ends_with(" m")),
                "after {press}: {focused:?} {}",
                d.dump()
            );
        }
    }

    /// **A variable's row keeps the field a press reached for**, though
    /// the press selects the variable. Red where a change of selection
    /// takes the keyboard from whatever holds it.
    #[test]
    fn a_variables_row_keeps_the_field_that_was_pressed() {
        let mut d = empty("open-on-focus-variable");
        click(&mut d, "New variable…");
        click(&mut d, "name");
        d.type_text("width").expect("typed");
        for press in ["length", "Create variable", "Add", "New profile"] {
            click(&mut d, press);
        }
        let row = d
            .screen()
            .iter()
            .filter(|landed| landed.text.starts_with("width"))
            .find_map(|landed| landed.visible())
            .unwrap_or_else(|| panic!("the row: {}", d.dump()));
        d.click_at(row.center(), PointerButton::Primary, Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
        assert!(
            matches!(d.session().selection(), Selection::Variable(_)),
            "the premise: {:?}",
            d.session().selection()
        );
        // The row's value, open to be typed over.
        assert_eq!(d.focused().as_deref(), Some("0"), "{}", d.dump());
    }
}
