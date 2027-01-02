//! **The recipe graph kept between frames is the one that would be built
//! then**, over the app's own threads and over a folder of part files.
//!
//! Module kind: **driver** — tests of the app driver.
use super::*;

/// The kept graph is the one built now, all of it, and its dressed rows are
/// the ones the list has, which nothing keeps.
fn is_as_built(session: &DocSession, at: &str) {
    assert!(session.kept_views_are_as_read(), "{at}");
    let failed = session.failed_rows();
    for graph in [
        session.recipe_graph(),
        session.recipe_graph_sharing(&failed),
    ] {
        let rows = session.node_rows();
        for held in graph.boxes() {
            let row = rows.iter().find(|row| row.id == held.id());
            assert_eq!(Some(&held.row), row, "{at}");
        }
    }
}

fn built() -> usize {
    crate::graph::BUILT.with(std::cell::Cell::get)
}

fn blocks(n: usize) -> (Doc<ProfileProgram>, Vec<RecipeNodeId>) {
    let tol = Tol::witness();
    let mut doc = Doc::empty_derived("graph-kept", tol);
    let mut extrudes = Vec::new();
    for at in 0..n {
        let (x, y) = ((at % 20) as f64 * 0.03, (at / 20) as f64 * 0.03);
        let (next, extrude) = block_of(&doc, [x, y], [0.02, 0.02, 0.02]);
        let place = Node::place(
            pncad::document::BodyRead::plain(pncad::document::Operand::from(extrude)),
            pncad::document::Operand::Var(pncad::document::VarId::WORLD),
            pncad::document::stand().bundle(),
        );
        doc = inserted(&next, place, tol).0;
        extrudes.push(extrude);
    }
    let doc = editor_core::test_support::assemble_world_copies(doc, tol);
    (doc, extrudes)
}

/// The app over its own threads, `doc` open in it.
fn threaded(doc: Doc<ProfileProgram>) -> Driver {
    static RUN: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let prefs = std::env::temp_dir().join(format!(
        "graph-kept-{}-{}",
        std::process::id(),
        RUN.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    let mut driver = Driver::start_on(prefs, Tol::witness(), Some(doc)).expect("starts");
    driver.resize(egui::vec2(1280.0, 800.0));
    driver.settle().expect("settles");
    driver.settle().expect("settles");
    driver
}

fn preview(node: RecipeNodeId, mm: f64) -> SessionOp {
    SessionOp::PreviewGesture {
        node,
        slot: SlotId::Distance,
        value: mm * 1e-3,
    }
}

fn pointer(driver: &mut Driver, at: egui::Pos2) {
    driver.step(vec![egui::Event::PointerMoved(at)]);
}

/// Over the app's own threads: a drag of a value builds one graph for each
/// landing, and a drag of the view, a change of selection and a pointer
/// going over the window build none.
#[test]
fn only_a_landing_builds_a_graph_over_the_threads() {
    let (doc, extrudes) = blocks(6);
    let mut driver = threaded(doc);
    let rest = built();

    for step in 0..60 {
        let along = step as f32 / 60.0;
        pointer(&mut driver, egui::pos2(1280.0 * along, 800.0 * along));
    }
    assert_eq!(built() - rest, 0, "a pointer over the window");
    for &node in &extrudes {
        driver.select(node).expect("selected");
    }
    assert_eq!(built() - rest, 0, "a change of selection");
    let [from, to] = [0.4, 0.6].map(|at| driver.in_viewport(at, at).expect("shown"));
    for button in [egui::PointerButton::Middle, egui::PointerButton::Secondary] {
        (driver.drag(from, to, button, egui::Modifiers::NONE, 10)).expect("settles");
    }
    driver.scroll(from, egui::vec2(0.0, 40.0)).expect("settles");
    assert_eq!(built() - rest, 0, "a drag of the view");

    let node = extrudes[2];
    let state = |driver: &Driver| driver.session().landed_run().expect("a run").state().0;
    let mut last = state(&driver);
    let mut landings = 0;
    let slot = SlotId::Distance;
    (driver.app).perform_batch(vec![SessionOp::BeginGesture { node, slot }]);
    for step in 0..80 {
        (driver.app).perform_batch(vec![preview(node, 20.0 + f64::from(step))]);
        driver.step(Vec::new());
        let now = state(&driver);
        landings += usize::from(now != last);
        last = now;
        std::thread::sleep(std::time::Duration::from_millis(4));
    }
    assert!(landings > 0, "the premise");
    assert_eq!(built() - rest, landings, "a drag of a value");
}

/// **The document shown is the one that its run was asked of and that lands**:
/// at rest, in a drag held still, once it is let go, and undone.
///
/// *Red if* either has a copy of its own: what is worked out of the document
/// and kept in it (`Doc::copy_index`) is then worked out again in a frame.
#[test]
fn the_document_shown_is_the_one_that_lands() {
    let (doc, extrudes) = blocks(2);
    let mut driver = threaded(doc);
    let one = |driver: &mut Driver, at: &str| {
        for _ in 0..200 {
            driver.step(Vec::new());
            let session = driver.session();
            if session.landed_generation() == Some(session.generation()) {
                let (landed, _) = session.landed_pair().expect("landed");
                assert!(std::ptr::eq(session.doc(), landed), "{at}");
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("nothing landed {at}");
    };
    one(&mut driver, "at rest");
    let (node, slot) = (extrudes[1], SlotId::Distance);
    let drag = vec![SessionOp::BeginGesture { node, slot }, preview(node, 30.0)];
    driver.app.perform_batch(drag);
    one(&mut driver, "in a drag");
    (driver.app).perform_batch(vec![SessionOp::CommitGesture { node, slot }]);
    one(&mut driver, "let go");
    driver.app.perform_batch(vec![SessionOp::Undo]);
    one(&mut driver, "undone");
}

/// Over the app's own threads, whatever is done and however quickly: the
/// kept graph is the one built now in every frame.
#[test]
fn the_kept_graph_is_the_one_built_now_over_the_threads() {
    let mut drawn = 0x2545_f491_4f6c_dd1d_u64;
    let mut draw = |below: usize| {
        drawn ^= drawn << 13;
        drawn ^= drawn >> 7;
        drawn ^= drawn << 17;
        usize::try_from(drawn >> 33).expect("31 bits") % below
    };
    let folder = std::env::temp_dir().join(format!("graph-kept-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let path = folder.join("walk.pncad");
    let (doc, extrudes) = blocks(5);
    let mut driver = threaded(doc);
    driver.save(&path).expect("saved");
    let mut log = Vec::new();
    for step in 0..250_u32 {
        let node = extrudes[draw(extrudes.len())];
        let slot = SlotId::Distance;
        let mm = 5.0 + f64::from(step % 50);
        let ops = match draw(11) {
            0 | 1 => vec![SessionOp::SetSlot {
                node,
                slot,
                value: crate::props::SlotValue::Continuous(mm * 1e-3),
            }],
            2 => vec![
                SessionOp::BeginGesture { node, slot },
                preview(node, mm),
                preview(node, mm + 1.0),
            ],
            3 => vec![SessionOp::CommitGesture { node, slot }],
            4 => vec![SessionOp::CancelGesture],
            5 => vec![SessionOp::Undo],
            6 => vec![SessionOp::Undo, SessionOp::Redo],
            7 => vec![SessionOp::CancelEvaluation],
            8 => vec![SessionOp::DeleteNode { node }],
            // A length no body has: a failed node.
            9 => vec![SessionOp::SetSlot {
                node,
                slot,
                value: crate::props::SlotValue::Continuous(0.0),
            }],
            _ if draw(4) == 0 => vec![SessionOp::CancelGesture, SessionOp::Open(path.clone())],
            _ => vec![SessionOp::Reevaluate],
        };
        log.push(format!("{ops:?}"));
        driver.app.perform_batch(ops);
        for _ in 0..draw(4) {
            driver.step(Vec::new());
            is_as_built(
                driver.session(),
                &format!("{:#?}", &log[log.len().saturating_sub(6)..]),
            );
        }
    }
    (driver.app).perform_batch(vec![SessionOp::CancelGesture]);
    driver.settle().expect("settles");
    is_as_built(driver.session(), "at the end");
    std::fs::remove_dir_all(&folder).expect("its own folder");
}

/// **A part's file renamed, damaged, taken away and put back, with the folder
/// read again and nothing landing**: the kept graph names the part as the
/// read does, and so does the window's next frame.
#[test]
fn the_kept_graph_names_a_part_as_the_folder_was_last_read() {
    let tol = Tol::witness();
    let folder = std::env::temp_dir().join(format!("graph-parts-{}", std::process::id()));
    std::fs::create_dir_all(&folder).expect("a folder");
    let (part, _) = blocks(1);
    let file = pncad::workspace::Workspace::open(&folder)
        .expect("a folder")
        .create(&part, &[], pncad::workspace::Missing::Refuse, tol)
        .expect("stored");

    let mut driver = threaded(
        blocks(1)
            .0
            .under_identity(pncad::workspace::random_document_id().expect("an id")),
    );
    driver.save(&folder.join("host.pncad")).expect("saved");
    (driver.app).perform_batch(vec![SessionOp::AddInstance { id: part.id() }]);
    driver.settle().expect("settles");
    let session = driver.session();
    let instance = |session: &DocSession| {
        let doc = session.committed_doc();
        (doc.ids().into_iter())
            .find(|&id| matches!(doc.node(id), Some(Node::InstantiatePart { .. })))
            .expect("an instance")
    };
    let instance = instance(session);
    let which = |driver: &Driver| {
        let graph = driver.session().recipe_graph();
        graph
            .node_box(instance)
            .and_then(|held| held.row.which.clone())
    };
    let first = which(&driver).expect("a name");
    assert_eq!(
        Some(&*first),
        file.file_name().and_then(|name| name.to_str())
    );
    let landed = driver.session().landed_run().expect("a run").state().0;

    let renamed = file.with_file_name("renamed-part.pncad");
    let read = |driver: &mut Driver, at: &str| {
        let before = built();
        driver.app.perform_batch(vec![SessionOp::ReadFolder]);
        // Once built to be drawn, and no more while it stays.
        for _ in 0..3 {
            driver.step(Vec::new());
        }
        let builds = built() - before;
        is_as_built(driver.session(), at);
        assert_eq!(
            driver.session().landed_run().expect("a run").state().0,
            landed,
            "the premise: nothing landed, {at}"
        );
        builds
    };
    assert_eq!(read(&mut driver, "read again as it was"), 0);
    std::fs::rename(&file, &renamed).expect("renames");
    assert_eq!(read(&mut driver, "renamed"), 1);
    assert_eq!(which(&driver).as_deref(), Some("renamed-part.pncad"));
    let aside = folder.with_extension("aside");
    std::fs::rename(&renamed, &aside).expect("moves out");
    assert_eq!(read(&mut driver, "gone"), 1);
    assert_eq!(
        which(&driver).as_deref(),
        Some(crate::parts::PartFiles::NO_FILE)
    );
    std::fs::rename(&aside, &file).expect("moves back");
    assert_eq!(read(&mut driver, "back"), 1);
    assert_eq!(which(&driver), Some(first));
    // Undone and redone: the names go with the instance, and come back.
    for op in [SessionOp::Undo, SessionOp::Redo] {
        driver.app.perform_batch(vec![op]);
        for _ in 0..20 {
            driver.step(Vec::new());
            is_as_built(driver.session(), "undo and redo");
        }
        driver.settle().expect("settles");
        is_as_built(driver.session(), "undo and redo");
    }
    // The folder away: a scan that refuses.
    let away = folder.with_extension("away");
    std::fs::rename(&folder, &away).expect("moves away");
    driver.app.perform_batch(vec![SessionOp::ReadFolder]);
    driver.step(Vec::new());
    is_as_built(driver.session(), "no folder");
    assert_eq!(
        which(&driver).as_deref(),
        Some(crate::parts::PartFiles::REFUSED)
    );
    std::fs::remove_dir_all(&away).expect("its own folder");
}
