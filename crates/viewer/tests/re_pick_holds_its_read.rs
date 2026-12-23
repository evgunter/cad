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
/// reading what it read**, in the words it was written in, and the tool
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
            let was = (doc.written_operand(var), indices(doc, node, slot));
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
            // The op gates a sweep's path as a body, whatever is picked:
            // `work/ux/a-sweeps-path-cannot-be-re-picked.md`.
            if slot == OperandSlot::Path {
                assert!(outcome.refusal.is_some(), "{named}: the row is fixed");
                continue;
            }
            assert!(outcome.refusal.is_none(), "{named}: {:?}", outcome.refusal);
            let after = session.committed_doc().clone();
            let now = after
                .node(node)
                .into_iter()
                .flat_map(|at| at.operand_rows())
                .find_map(|(at, var)| (at == slot).then_some(var))
                .map(|var| (after.written_operand(var), indices(&after, node, slot)));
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

/// **What the tool opens on writes what the slot reads**, over every
/// document of the corpus. The only slots it opens empty on are the planes
/// that are a pose moved off a face or an edge, which no pick writes.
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
    let moved =
        |line: &String| line.contains("tool: Pose(Slide") || line.contains("tool: Pose(Spin");
    assert!(
        opened.empty.iter().all(moved),
        "{}",
        opened.empty.join("\n")
    );
    for kind in ["body", "profile", "plane", "reference", "edges"] {
        assert!(opened.held.contains_key(kind), "{kind}: {:?}", opened.held);
    }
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
        O::Profile | O::Section(_) | O::Path => "profile",
        O::Tool | O::Plane => "plane",
        O::Frame => "frame",
        O::Traced(_) | O::Cleared(_) | O::Measured(..) => "reference",
        O::Selection => "edges",
        O::Open => "faces",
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
        // An edge let go of is still the selection, and lit as that, until
        // the next pick: the other edge, let go of and held again.
        vclick(&mut d, NEAR);
        vclick(&mut d, NEAR);
        held(&d, "selection: 1 edge on Extrude 1");
        assert!(
            !lit(&mut d, LEFT) && lit(&mut d, NEAR),
            "the first was let go"
        );

        click(&mut d, "Clear picks");
        held(&d, "none picked");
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
        for at in ["Reshape", "Shell tool…"] {
            click(&mut d, at);
        }
        let top = d.in_viewport(0.5, 0.42).expect("the viewport is drawn");
        vclick(&mut d, top);
        click(&mut d, "Commit shell");
        click(&mut d, "Reads (Extrude 1)");
        click(&mut d, "Re-pick tool…");
        let held = |d: &Driver| d.dump().contains("1 picked face to open on Extrude 1");
        assert!(held(&d), "{}", d.dump());
        assert!(striped(&mut d, top), "the open face is lit");
        vclick(&mut d, top);
        assert!(!held(&d), "a second click lets it go: {}", d.dump());
        assert!(!striped(&mut d, top), "and it is lit as held no more");
    }
}
