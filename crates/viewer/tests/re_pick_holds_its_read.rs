//! **The re-pick tool opens holding what its slot reads**
//! (`crates/viewer/README.md`, "The re-pick tool writes a live node's
//! operand slot"): over every node of the corpus, and through the app as a
//! person meets it.

use pncad::geom_core::Tol;
use viewer::combine::RepickTool;
use viewer::session::{DocSession, SessionOp};

/// **What the tool opens on writes what the slot reads**: over every
/// operand slot of every corpus document that a re-pick writes, the pick
/// the tool holds as it opens, committed, leaves the slot reading what it
/// read, in the words it was written in, and the tool itself withholds
/// that commit. What it opens empty on is counted by what the slot reads.
///
/// *Breaks if* a read is turned into the pick of another entity, body or
/// member: the read committed is then another.
#[test]
fn what_the_tool_opens_on_writes_what_the_slot_reads() {
    let tol = Tol::witness();
    let mut held = std::collections::BTreeMap::<&str, usize>::new();
    let mut empty = Vec::new();
    let mut wrong = Vec::new();
    for d in crate::corpus::documents() {
        let mut session = DocSession::inline(d.doc.clone(), tol);
        let started = std::time::Instant::now();
        session.pump();
        eprintln!("{} {:?}", d.name, started.elapsed());
        let doc = d.doc.clone();
        for node in doc.ids() {
            let Some(at) = doc.node(node) else { continue };
            for (slot, var) in at.operand_rows() {
                let Some(tool) = RepickTool::aimed(&doc, node, slot, tol) else {
                    continue;
                };
                let tool = tool.reading(&doc, session.evaluation());
                let was = doc.written_operand(var);
                let named = format!("{} {node:?} {}", d.name, slot.label());
                let Some(pick) = tool.reads().cloned() else {
                    empty.push(format!("{named}: {was:?}"));
                    continue;
                };
                *held.entry(slot_kind(slot)).or_default() += 1;
                if tool.op() != Err(viewer::seats::SeatError::AsRead) {
                    wrong.push(format!("{named}: it offers to commit what it reads"));
                }
                let outcome = session.perform(SessionOp::Repick { node, slot, pick });
                if let Some(refusal) = outcome.refusal {
                    wrong.push(format!("{named}: refused {refusal:?}"));
                    continue;
                }
                let after = session.committed_doc().clone();
                if after != doc {
                    session.perform(SessionOp::Undo);
                }
                let now = after
                    .node(node)
                    .and_then(|at| {
                        at.operand_rows()
                            .into_iter()
                            .find_map(|(at, var)| (at == slot).then_some(var))
                    })
                    .map(|var| after.written_operand(var));
                if now.as_ref() != Some(&was) {
                    wrong.push(format!("{named}: was {was:?}, now {now:?}"));
                }
            }
        }
    }
    panic!(
        "{held:#?}\nEMPTY {}\n{}\nWRONG {}\n{}",
        empty.len(),
        empty.join("\n"),
        wrong.len(),
        wrong.join("\n")
    );
}

fn slot_kind(slot: pncad::document::OperandSlot) -> &'static str {
    use pncad::document::OperandSlot as O;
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

    /// Whether a pixel within twelve of `at` is the colour a held pick
    /// is lit in, with the pointer off the picture, whose hover has a
    /// colour of its own.
    fn lit(d: &mut Driver, at: egui::Pos2) -> bool {
        d.move_to(egui::pos2(1270.0, 700.0));
        d.settle().expect("settles");
        let (device, queue) = pollster::block_on(viewer::app::drive::picture_device())
            .expect("a device to render on");
        let picture = d.picture(&device, &queue).expect("the window renders");
        let theme = viewer::theme::Theme::DEFAULT;
        let held = theme.held().over(theme.body).expect("a colour");
        let want = [held.r, held.g, held.b];
        (-12..=12).any(|dy| {
            (-12..=12).any(|dx| {
                let (x, y) = (at.x as i32 + dx, at.y as i32 + dy);
                let i = (y as usize * picture.size[0] as usize + x as usize) * 4;
                (0..3).all(|c| (i32::from(picture.rgba[i + c]) - i32::from(want[c])).abs() <= 6)
            })
        })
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
            "the first was let go"
        );

        click(&mut d, "Clear picks");
        held(&d, "none picked");
        click(&mut d, "Select all edges");
        held(&d, "selection: 12 edges on Extrude 1");
        click(&mut d, "Commit re-pick");
        assert_eq!(d.session().selection(), &fillet, "{}", d.dump());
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
        assert!(
            d.shows("1 picked face to open on Extrude 1"),
            "{}",
            d.dump()
        );
        assert!(lit(&mut d, top), "the open face is lit");
        vclick(&mut d, top);
        assert!(!lit(&mut d, top), "a second click lets it go: {}", d.dump());
    }
}
