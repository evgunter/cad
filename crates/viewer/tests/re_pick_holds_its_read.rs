//! **The re-pick tool opens holding what its slot reads**
//! (`crates/viewer/README.md`, "The re-pick tool writes a live node's
//! operand slot"): over every node of the corpus, and through the app as a
//! person meets it.

#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use std::collections::BTreeMap;

use pncad::document::{Doc, OperandSlot, ProfileProgram, RecipeNodeId};
use pncad::geom_core::Tol;
use viewer::combine::RepickTool;
use viewer::seats::SeatError;
use viewer::session::SessionOp;

/// What the re-pick tool opened on, over every operand slot of a document.
#[derive(Default)]
struct Opened {
    /// How many slots it held the read of, by what is held there.
    held: BTreeMap<&'static str, usize>,
    /// The slots it opened empty on, each with what it reads.
    empty: Vec<String>,
}

/// **The pick the tool holds as it opens, committed, leaves the slot
/// reading what it read**, in the words it was written in and through the
/// role or at the indices it was read, and the tool
/// itself withholds that commit; asked of every slot of `doc` that a
/// re-pick writes.
fn opened_over(opened: &mut Opened, name: &str, doc: &Doc<ProfileProgram>, tol: Tol) {
    let mut session = crate::common::inline_without_door(doc.clone(), tol);
    session.pump();
    for node in doc.ids() {
        let Some(at) = doc.node(node) else { continue };
        for (slot, var) in at.operand_rows() {
            let Some(tool) = RepickTool::aimed(doc, node, slot, tol) else {
                continue;
            };
            let tool = tool.reading(doc, session.evaluation());
            let was = (
                doc.written_operand(var),
                at.seat_role(slot),
                indices(doc, node, slot),
            );
            let named = format!("{name} {node:?} {}", slot.label());
            let Some(pick) = tool.reads(doc, session.evaluation()) else {
                opened.empty.push(format!("{named}: {:?}", was.0));
                continue;
            };
            *opened.held.entry(slot_kind(slot)).or_default() += 1;
            assert_eq!(
                tool.op(doc, session.evaluation()),
                Err(SeatError::AsRead),
                "{named}"
            );
            let outcome = session.perform(SessionOp::Repick { node, slot, pick });
            assert!(outcome.refusal.is_none(), "{named}: {:?}", outcome.refusal);
            let after = session.committed_doc().clone();
            let now = after.node(node).and_then(|held| {
                let (_, var) = (held.operand_rows().into_iter()).find(|(at, _)| *at == slot)?;
                Some((
                    after.written_operand(var),
                    held.seat_role(slot),
                    indices(&after, node, slot),
                ))
            });
            assert_eq!(now, Some(was), "{named}");
            if after != *doc {
                session.perform(SessionOp::Undo);
            }
        }
    }
}

/// What the indices `slot` reads a member at are defined as.
fn indices(doc: &Doc<ProfileProgram>, node: RecipeNodeId, slot: OperandSlot) -> Vec<String> {
    doc.node(node)
        .and_then(|at| at.body_read(slot))
        .map(|read| {
            (read.at.iter())
                .map(|&index| format!("{:?}", doc.var(index).map(|var| var.def())))
                .collect()
        })
        .unwrap_or_default()
}

/// A row of two boxes, each split, and a union that reads one half of one
/// member.
fn split_each(tol: Tol) -> Doc<ProfileProgram> {
    use pncad::document::{Operand, TargetAxis};
    use viewer::session::{EachMember, PatternDirection, PatternRuleSpec};
    let doc = Doc::empty_derived("re-pick-split-each", tol);
    let mut session = crate::common::inline_without_door(doc, tol);
    let raw = crate::common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    let (doc, body) = crate::common::world_copy(session.committed_doc(), raw, tol);
    let mut session = crate::common::inline_without_door(doc, tol);
    session.pump();
    let row = SessionOp::AddPattern {
        input: body.into(),
        count: 2,
        rule: PatternRuleSpec::Linear {
            direction: PatternDirection::Axis(TargetAxis::X),
            spacing: crate::common::len(0.05),
        },
    };
    let row = crate::common::session_insert(&mut session, row);
    session.pump();
    let plane = crate::common::cut_across(&session, body, 0.004);
    let split = SessionOp::EachMember(EachMember::Split {
        target: row.into(),
        plane,
    });
    let split = crate::common::session_insert(&mut session, split);
    session.pump();
    let half = |port, member| {
        pncad::document::BodyRead::indexed(
            Operand::output(split, port),
            vec![pncad::document::Formula::count(member)],
        )
    };
    let union = SessionOp::AddBoolean {
        spec: viewer::session::BooleanSpec::Union(vec![half(0, 1), half(1, 0)]),
        relates: Vec::new(),
    };
    crate::common::session_insert(&mut session, union);
    session.committed_doc().clone()
}

/// **What the tool opens on writes what the slot reads**, over every
/// document of the corpus, and one with a split of each member. The only
/// slots it opens empty on are those that no pick writes: the planes that
/// are a pose moved off a face or an edge, and the read by which each
/// member's split reads its own.
///
/// *Breaks if* a read is turned into the pick of another entity or body:
/// the read committed is then another.
#[test]
fn what_the_tool_opens_on_writes_what_the_slot_reads() {
    let tol = Tol::witness();
    let mut opened = Opened::default();
    for d in crate::corpus::documents() {
        opened_over(&mut opened, d.name, &d.doc, tol);
    }
    opened_over(&mut opened, "a split of each member", &split_each(tol), tol);
    let moved =
        |line: &String| line.contains("tool: Pose(Slide") || line.contains("tool: Pose(Spin");
    // Each member's split reads its own member, which no one pick writes.
    let own =
        |line: &String| line.starts_with("a split of each member ") && line.contains(" target: ");
    assert!(
        opened.empty.iter().all(|line| moved(line) || own(line)),
        "{}",
        opened.empty.join("\n")
    );
    for kind in ["body", "profile", "path", "plane", "reference", "edges"] {
        assert!(opened.held.contains_key(kind), "{kind}: {:?}", opened.held);
    }
}

/// **A sweep reads another path picked for it**: the L's square swept
/// along the S. Red if the pick is refused, or the L read still.
#[test]
fn a_sweep_reads_another_path_picked_for_it() {
    use pncad::document::Node;
    use viewer::session::Selection;
    let tol = Tol::witness();
    let doc = crate::corpus::path_sweeps::document().doc;
    let mut session = crate::common::inline_without_door(doc, tol);
    session.pump();
    let doc = session.committed_doc().clone();
    let all = |of: fn(&Node<ProfileProgram>) -> bool| -> Vec<RecipeNodeId> {
        (doc.ids().into_iter())
            .filter(|&id| doc.node(id).is_some_and(of))
            .collect()
    };
    let sweep = all(|node| matches!(node, Node::Sweep { .. }))[0];
    let path = all(|node| matches!(node, Node::Path(_)))[1];
    let mut tools = viewer::tools::Tools::new();
    tools.open_repick(
        RepickTool::aimed(&doc, sweep, OperandSlot::Path, tol)
            .expect("a sweep's path re-picks")
            .reading(&doc, session.evaluation()),
    );
    let said = tools.feed(
        &doc,
        Err(viewer::pickcache::NotIndexed::Absent),
        &[SessionOp::Select(Selection::Node(path))],
    );
    assert!(said.is_empty(), "{said:?}");
    let op = tools
        .repick()
        .expect("open")
        .op(&doc, session.evaluation())
        .expect("a path is held");
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    session.pump();
    let after = session.committed_doc();
    let read = (after.node(sweep).into_iter())
        .flat_map(Node::operand_rows)
        .find_map(|(slot, var)| (slot == OperandSlot::Path).then_some(var))
        .expect("a sweep reads a path");
    assert_eq!(after.operation_of(read), Some(path));
}

/// **The same of the reads the corpus has none of**, in the document
/// `session` holds: `kinds` are held, and nothing opens empty.
pub(crate) fn assert_opens_on_what_it_reads(session: &viewer::session::DocSession, kinds: &[&str]) {
    let mut opened = Opened::default();
    opened_over(
        &mut opened,
        "a document",
        session.committed_doc(),
        session.tol(),
    );
    assert_eq!(opened.empty, Vec::<String>::new());
    for kind in kinds {
        assert!(opened.held.contains_key(kind), "{kind}: {:?}", opened.held);
    }
}

/// What the tool holds at `slot`.
fn slot_kind(slot: OperandSlot) -> &'static str {
    use OperandSlot as O;
    match slot {
        O::Target | O::Body | O::From => "body",
        O::Profile | O::Section(_) => "profile",
        O::Path => "path",
        O::Tool | O::Plane | O::Neutral => "plane",
        O::Pull => "pull",
        O::Frame => "frame",
        O::Traced(_) | O::Cleared(_) | O::Measured(..) => "reference",
        O::Selection => "edges",
        O::Open | O::Walls => "faces",
        _ => "other",
    }
}

#[cfg(feature = "app")]
mod driven {
    use crate::common;
    use egui::{Modifiers, PointerButton, Vec2};
    use viewer::app::drive::Driver;
    use viewer::session::Selection;

    fn click(d: &mut Driver, label: &str) {
        d.click(label, 0)
            .unwrap_or_else(|error| panic!("{label}: {error}\n{}", d.dump()));
        d.settle().expect("settles");
    }

    fn vclick(d: &mut Driver, at: egui::Pos2) {
        d.click_at(at, PointerButton::Primary, Modifiers::NONE, 1)
            .expect("clicked");
        d.settle().expect("settles");
    }

    /// A plate of 60 by 40 by 30 mm in the running app, fitted.
    fn plate(label: &str) -> Driver {
        let mut d = Driver::start(
            common::tempdir(label).join("prefs.toml"),
            pncad::tolerance::witness(),
        )
        .expect("the app starts");
        d.resize(Vec2::new(1280.0, 800.0));
        d.settle().expect("settles");
        for at in ["Add", "New profile", "m", "mm", "Add rectangle loop"] {
            click(&mut d, at);
        }
        for (row, value) in [("width = ", "60"), ("height = ", "40")] {
            click(&mut d, row);
            d.type_text(value).expect("typed");
            d.key(egui::Key::Enter, Modifiers::NONE).expect("pressed");
            d.settle().expect("settles");
        }
        click(&mut d, "Extrude");
        d.type_text("30").expect("typed");
        d.key(egui::Key::Enter, Modifiers::NONE).expect("pressed");
        d.settle().expect("settles");
        click(&mut d, "Zoom to fit");
        d
    }

    /// Two of the plate's upright edges, where the fitted view draws them.
    const NEAR: egui::Pos2 = egui::pos2(578.0, 588.0);
    const LEFT: egui::Pos2 = egui::pos2(151.0, 444.0);

    /// The pixels within twelve of `at`, with the pointer off the
    /// picture, whose hover has a colour of its own.
    fn pixels(d: &mut Driver, at: egui::Pos2) -> Vec<[u8; 3]> {
        d.move_to(egui::pos2(1270.0, 700.0));
        d.settle().expect("settles");
        let (device, queue) = pollster::block_on(viewer::app::drive::picture_device())
            .expect("a device to render on");
        let picture = d.picture(&device, &queue).expect("the window renders");
        (-12..=12)
            .flat_map(|dy| (-12..=12).map(move |dx| (at.x as i32 + dx, at.y as i32 + dy)))
            .map(|(x, y)| {
                let i = (y as usize * picture.size[0] as usize + x as usize) * 4;
                [picture.rgba[i], picture.rgba[i + 1], picture.rgba[i + 2]]
            })
            .collect()
    }

    /// Whether the edge at `at` is drawn in the colour of a held pick.
    fn lit(d: &mut Driver, at: egui::Pos2) -> bool {
        let theme = viewer::theme::Theme::DEFAULT;
        let held = theme.held().over(theme.body).expect("a colour");
        let want = [held.r, held.g, held.b];
        (pixels(d, at).iter())
            .any(|px| (0..3).all(|c| (i32::from(px[c]) - i32::from(want[c])).abs() <= 6))
    }

    /// Whether the face round `at` is striped, as a held one is: any
    /// other flat face is one colour.
    fn striped(d: &mut Driver, at: egui::Pos2) -> bool {
        let all = pixels(d, at);
        all.iter().any(|px| *px != all[0])
    }

    /// **The re-pick tool opens on the blend's edges, lit, and an edge is
    /// added to them or let go of by a click**; `Select all edges` holds
    /// every one, and the changed fillet is selected after the commit.
    /// Red on `none picked` as the tool opens; on the first edge unlit once
    /// a second is held; and on an edge selected after the commit.
    #[test]
    fn a_blends_re_pick_opens_on_its_edges_and_leaves_it_selected() {
        let mut d = plate("re-pick-blend");
        for at in ["Reshape", "Blend tool…"] {
            click(&mut d, at);
        }
        vclick(&mut d, LEFT);
        click(&mut d, "Commit blend");
        let fillet = d.session().selection().clone();
        assert!(matches!(fillet, Selection::Node(_)), "the premise");
        click(&mut d, "Reads (Extrude 1)");
        click(&mut d, "Re-pick tool…");
        let held = |d: &Driver, words: &str| {
            assert!(d.shows(words), "{words}: {}", d.dump());
        };
        held(&d, "selection: 1 edge on Extrude 1");
        held(&d, "this is what it reads already: change what is picked");
        assert!(lit(&mut d, LEFT), "the edge the fillet reads is lit");
        assert!(!lit(&mut d, NEAR), "and no other");

        vclick(&mut d, NEAR);
        held(&d, "selection: 2 edges on Extrude 1");
        assert!(lit(&mut d, LEFT) && lit(&mut d, NEAR), "both are lit");
        vclick(&mut d, LEFT);
        held(&d, "selection: 1 edge on Extrude 1");
        assert!(
            !lit(&mut d, LEFT) && lit(&mut d, NEAR),
            "the first was let go of, and is lit no more"
        );

        vclick(&mut d, LEFT);
        click(&mut d, "Clear picks");
        held(&d, "none picked");
        assert!(!lit(&mut d, LEFT) && !lit(&mut d, NEAR), "none is lit");
        click(&mut d, "Select all edges");
        held(&d, "selection: 12 edges on Extrude 1");
        click(&mut d, "Commit re-pick");
        assert_eq!(d.session().selection(), &fillet, "{}", d.dump());
    }

    /// **An Undo under the open tool changes what it holds with what the
    /// slot reads**, and leaves the picks a person has changed. Red on two
    /// edges held after the Undo; and, for the picks, on `LEFT` lit.
    #[test]
    fn an_undo_under_a_re_pick_is_followed_unless_the_picks_were_changed() {
        const AS_READ: &str = "this is what it reads already: change what is picked";
        let mut d = plate("re-pick-undo");
        for at in ["Reshape", "Blend tool…"] {
            click(&mut d, at);
        }
        vclick(&mut d, LEFT);
        click(&mut d, "Commit blend");
        let reopen = |d: &mut Driver| {
            if !d.shows("Re-pick tool…") {
                click(d, "Reads (Extrude 1)");
            }
            click(d, "Re-pick tool…");
        };
        reopen(&mut d);
        vclick(&mut d, NEAR);
        click(&mut d, "Commit re-pick");
        reopen(&mut d);
        assert!(d.shows("selection: 2 edges on Extrude 1"), "{}", d.dump());
        click(&mut d, "Undo");
        assert!(d.shows("selection: 1 edge on Extrude 1"), "{}", d.dump());
        assert!(d.shows(AS_READ), "{}", d.dump());
        assert!(lit(&mut d, LEFT) && !lit(&mut d, NEAR));
        click(&mut d, "Redo");
        assert!(d.shows("selection: 2 edges on Extrude 1"), "{}", d.dump());

        // The person lets the first go: that is theirs, and stays.
        vclick(&mut d, LEFT);
        click(&mut d, "Undo");
        assert!(d.shows("selection: 1 edge on Extrude 1"), "{}", d.dump());
        assert!(!d.shows(AS_READ), "{}", d.dump());
        assert!(lit(&mut d, NEAR), "their pick is held");
        click(&mut d, "Cancel");
        assert!(d.dump().contains("discarded"), "{}", d.dump());
    }

    /// **A shell's open faces are lit as the tool opens on them**, and a
    /// second click lets one go. Red on `none picked`.
    #[test]
    fn a_shells_re_pick_opens_on_its_faces() {
        let mut d = plate("re-pick-shell");
        let top = d.in_viewport(0.5, 0.42).expect("the viewport is drawn");
        let plain = pixels(&mut d, top);
        for at in ["Reshape", "Shell tool…"] {
            click(&mut d, at);
        }
        vclick(&mut d, top);
        assert_ne!(pixels(&mut d, top), plain, "the picked face is lit");
        vclick(&mut d, top);
        assert_eq!(pixels(&mut d, top), plain, "let go of, it is lit no more");
        vclick(&mut d, top);
        click(&mut d, "Commit shell");
        click(&mut d, "Reads (Extrude 1)");
        click(&mut d, "Re-pick tool…");
        let held = |d: &Driver| d.dump().contains("1 picked face to open on Extrude 1");
        assert!(held(&d), "{}", d.dump());
        assert!(striped(&mut d, top), "the open face is lit");
        vclick(&mut d, top);
        assert!(!held(&d), "a second click lets it go: {}", d.dump());
        assert_eq!(pixels(&mut d, top), plain, "and it is lit no more");
    }

    /// **An edge the blend tool lets go of is lit no more**, and the other
    /// one held still is. Red on the first still lit, as the selection.
    #[test]
    fn an_edge_the_blend_tool_lets_go_of_is_not_lit() {
        let mut d = plate("blend-let-go");
        for at in ["Reshape", "Blend tool…"] {
            click(&mut d, at);
        }
        let body = d.session().selection().clone();
        assert!(matches!(body, Selection::Node(_)), "the premise");
        vclick(&mut d, LEFT);
        vclick(&mut d, NEAR);
        assert!(lit(&mut d, LEFT) && lit(&mut d, NEAR), "the premise");
        vclick(&mut d, LEFT);
        assert!(!lit(&mut d, LEFT), "the edge let go of is lit no more");
        assert!(lit(&mut d, NEAR), "the other is held still");
        assert_eq!(d.session().selection(), &body, "its body is selected");
    }

    /// How many pixels of the viewport are within `near` of `want`, the
    /// pointer off the picture.
    fn count(d: &mut Driver, want: [u8; 3], near: i32) -> usize {
        d.move_to(egui::pos2(1270.0, 700.0));
        d.settle().expect("settles");
        let (device, queue) = pollster::block_on(viewer::app::drive::picture_device())
            .expect("a device to render on");
        let picture = d.picture(&device, &queue).expect("the window renders");
        let pane = d.viewport().expect("the viewport is drawn");
        let mut found = 0;
        for y in pane.top() as usize..pane.bottom() as usize {
            for x in pane.left() as usize..pane.right() as usize {
                let i = (y * picture.size[0] as usize + x) * 4;
                let px = &picture.rgba[i..i + 3];
                let close = |c: usize| (i32::from(px[c]) - i32::from(want[c])).abs() <= near;
                found += usize::from((0..3).all(close));
            }
        }
        found
    }

    /// **A held edge looks held whatever lies on it**: with every edge of
    /// the plate held, none of its profile's outline shows, and the picture
    /// is the same with the profile selected, whose outline is lit along
    /// four of them. The profile is shown by its toggle first, since the
    /// plate is built from it. Red on the outline's green between a held
    /// edge's rails; and on a selected outline drawn over the held edges.
    #[test]
    fn a_held_edge_looks_held_with_an_outline_along_it() {
        let mut d = plate("held-over-outline");
        let theme = viewer::theme::Theme::DEFAULT;
        let green = [theme.profile.r, theme.profile.g, theme.profile.b];
        let profile = (d.session().doc().ids().into_iter())
            .find(|&id| {
                (d.session().doc().node(id))
                    .is_some_and(|node| matches!(node, pncad::document::Node::Profile(_)))
            })
            .expect("the plate's profile");
        let Selection::Node(plate) = d.session().selection().clone() else {
            panic!("the premise: the plate is selected");
        };
        assert_eq!(
            count(&mut d, green, 6),
            0,
            "the plate's profile is left out"
        );
        d.select(profile).expect("selected");
        d.settle().expect("settles");
        if !d.shows("shown in viewport") {
            click(&mut d, "Display");
        }
        click(&mut d, "shown in viewport");
        d.select(plate).expect("selected");
        d.settle().expect("settles");
        assert!(count(&mut d, green, 6) > 100, "the outline is drawn");
        for at in ["Reshape", "Blend tool…", "Select all edges"] {
            click(&mut d, at);
        }
        assert_eq!(count(&mut d, green, 6), 0, "every edge it lies on is held");
        let held = theme.held().over(theme.body).expect("a colour");
        let held = [held.r, held.g, held.b];
        let lit = count(&mut d, held, 6);
        d.select(profile).expect("selected");
        d.settle().expect("settles");
        assert_eq!(d.session().selection(), &Selection::Node(profile));
        assert!(d.shows("Clear picks"), "the tool is open still");
        assert_eq!(count(&mut d, held, 6), lit, "no more is lit than was held");
    }

    /// **A datum's Properties opens its editor**, once the one it was made
    /// in is closed, and a mate can be added there. Red if there is no such
    /// button, or it opens another editor.
    #[test]
    fn a_datums_properties_open_its_editor() {
        let mut d = plate("edit-datum");
        for at in ["Add", "New plane"] {
            click(&mut d, at);
        }
        let title = |d: &Driver| d.dump().contains("editing the datum");
        assert!(title(&d), "the premise: {}", d.dump());
        click(&mut d, "Close");
        assert!(!title(&d), "{}", d.dump());
        assert!(!d.shows("edit placement"), "a datum copies nothing");
        d.hover("edit datum", 0).expect("the button");
        d.settle().expect("settles");
        click(&mut d, "edit datum");
        assert!(title(&d), "{}", d.dump());
        assert!(d.shows("add a mate"), "{}", d.dump());
    }

    /// `json` with the entry that starts at `key` cut, or with `instead` in
    /// its place: to the close at the entry's own indent, the writer's form.
    fn cut(json: &str, key: &str, close: char, instead: &str) -> (String, String) {
        let at = json.find(key).unwrap_or_else(|| panic!("{key} is written"));
        let line = json[..at].rfind('\n').expect("a line of its own");
        let end = format!("{}{close}", &json[line..at]);
        let to = at + json[at..].find(&end).expect("it closes") + end.len();
        let to = to + usize::from(instead.is_empty() && json[to..].starts_with(','));
        let from = if instead.is_empty() { line } else { at };
        (
            format!("{}{instead}{}", &json[..from], &json[to..]),
            json[at..to].to_owned(),
        )
    }

    /// **A datum that holds nothing opens its editor too.** No edit leaves
    /// one, since every door asks that a bundle pin its frame, but a file
    /// that holds one opens. Red if the button waits for a constraint.
    #[test]
    fn a_datum_that_holds_nothing_opens_its_editor() {
        let mut d = plate("empty-datum");
        for at in ["Add", "New plane", "Close"] {
            click(&mut d, at);
        }
        let datum = |d: &Driver| {
            let doc = d.session().committed_doc();
            (doc.ids().into_iter())
                .rfind(|&id| matches!(doc.node(id), Some(pncad::document::Node::Datum { .. })))
                .expect("the datum")
        };
        let made = datum(&d);
        let path = common::tempdir("empty-datum-doc").join("doc.pncad");
        d.save(&path).expect("saves");
        let text = std::fs::read_to_string(&path).unwrap_or_else(|_| panic!("{}", d.dump()));
        let node = text.rfind("\"Datum\": {").expect("written");
        let (rest, bundle) = cut(
            &text[node..],
            "\"constraints\": [",
            ']',
            "\"constraints\": []",
        );
        let mut text = format!("{}{rest}", &text[..node]);
        // The values it wrote go with it, since a file may hold no
        // variable that nothing reads.
        let written = bundle.lines().filter(|l| !l.trim().starts_with("\"id\""));
        for id in written.flat_map(|l| l.split('"')).filter(|t| {
            t.split_once(':')
                .is_some_and(|(n, digest)| !n.is_empty() && digest.len() == 16)
        }) {
            text = cut(&text, &format!("\"{id}\": {{"), '}', "").0;
        }
        std::fs::write(&path, text).expect("writes");
        d.open(&path).expect("opens");
        d.settle().expect("settles");
        assert_eq!(datum(&d), made, "the file opened: {}", d.dump());
        let held = d.session().committed_doc();
        assert_eq!(
            held.node(made).and_then(|n| n.bundle()).map(<[_]>::len),
            Some(0),
            "the premise: it holds nothing"
        );
        d.select(made).expect("selected");
        d.settle().expect("settles");
        click(&mut d, "edit datum");
        assert!(d.dump().contains("editing the datum"), "{}", d.dump());
        assert!(d.shows("add a mate"), "{}", d.dump());
    }
}
