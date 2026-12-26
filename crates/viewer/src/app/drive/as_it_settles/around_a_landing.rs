//! What a person sees, frame by frame, around each landing.
//!
//! Module kind: **driver** — tests of the app driver.
use super::*;
use crate::nodes::Judged;

/// A certifier that answers when it is let.
#[derive(Clone, Default)]
struct Shuttable(std::sync::Arc<std::sync::Mutex<Certifier>>);

#[derive(Default)]
struct Certifier {
    inner: crate::evalseam::InlineCertifier,
    shut: bool,
}

impl crate::evalseam::CertifyService for Shuttable {
    fn submit(&mut self, request: crate::evalseam::CertifyRequest) {
        self.0.lock().unwrap().inner.submit(request);
    }
    fn cancel(&mut self) {
        self.0.lock().unwrap().inner.cancel();
    }
    fn poll(&mut self) -> Option<crate::evalseam::CertifyDone> {
        let mut held = self.0.lock().unwrap();
        if held.shut { None } else { held.inner.poll() }
    }
    fn forget(&mut self) {
        self.0.lock().unwrap().inner.forget();
    }
    fn busy(&self) -> bool {
        self.0.lock().unwrap().inner.busy()
    }
}

/// The bench with a clearance of `least` metres or more stated between the
/// cutter and the block, which are 0.005 and more apart.
fn with_clearance(least: f64) -> (Bench, Shuttable, RecipeNodeId) {
    let mut bench = Bench::at_rest();
    let certifier = Shuttable::default();
    let doc = bench.driver.session().doc().clone();
    bench.driver.app.session = DocSession::new(doc, Tol::witness(), Box::new(bench.paced.clone()))
        .with_certifier(Box::new(certifier.clone()));
    bench.driver.app.document_replaced();
    let made = bench.driver.app.session.perform(SessionOp::AddAssertion {
        a: crate::session::AssertedSeat::Body(bench.inputs[1].into()),
        b: crate::session::AssertedSeat::Body(bench.block.into()),
        claim: crate::session::AssertedClaim::Clearance(pncad::document::ClearanceBounds::AtLeast(
            len(least),
        )),
    });
    assert!(made.refusal.is_none(), "{:?}", made.refusal);
    bench.driver.settle().expect("settles");
    let node = made.made.expect("a node");
    let stands = if least <= 0.005 {
        Judged::Holds
    } else {
        Judged::Broken
    };
    assert_eq!(judged(&bench, node), Some(stands), "the premise");
    (bench, certifier, node)
}

fn judged(bench: &Bench, node: RecipeNodeId) -> Option<Judged> {
    let row = bench.driver.session().node_row(node).expect("a row");
    row.requirement().map(|requirement| requirement.judged())
}

/// Twelve plates, each hollowed, in a grid.
fn shelled_plates() -> Doc<ProfileProgram> {
    let tol = Tol::witness();
    let mut doc = Doc::empty_derived("plates", tol);
    let mut plates = Vec::new();
    for at in 0..12 {
        let corner = [f64::from(at % 4) * 0.03, f64::from(at / 4) * 0.03];
        let (with, plate) = block_of(&doc, corner, [0.02, 0.02, 0.01]);
        doc = with;
        plates.push(plate);
    }
    for plate in plates {
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let made = session.perform(SessionOp::AddShell {
            target: plate,
            thickness: len(0.001),
            open: Vec::new(),
        });
        assert!(made.refusal.is_none(), "{:?}", made.refusal);
        doc = session.committed_doc().clone();
    }
    doc
}

/// **A node made on a drawn body and worked out within a glance flashes
/// nothing**: what it reads keeps its shade, and no caption says that it
/// stands in for another.
///
/// *Red if* a node that never had a body is drawn as failed in the frames
/// before its first result.
#[test]
fn a_new_node_worked_out_within_a_glance_flashes_nothing() {
    for hold in 1..=3 {
        let mut bench = Bench::at_rest();
        let before = bench.shades();
        let made = bench.driver.app.session.perform(SessionOp::AddShell {
            target: bench.cut,
            thickness: len(0.001),
            open: Vec::new(),
        });
        let shell = made.made.expect("a shell");
        for frame in 0..hold + 4 {
            bench.paced.hold((frame < hold).then_some(shell));
            bench.frames(1);
            let at = format!("held {hold}, frame {frame}");
            assert_eq!(bench.shades(), before, "{at}");
            assert!(!bench.says("in place of Shell"), "{at}");
        }
    }
}

/// **A canceled run comes to rest**: nothing is said to be pending that
/// nothing will answer.
///
/// *Red if* what a stopped run did not reach is owed for ever.
#[test]
fn a_canceled_run_comes_to_rest() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    (bench.driver.app).perform_batch(vec![SessionOp::CancelEvaluation]);
    bench.frames(100);
    assert!(
        !bench.driver.session().checking(),
        "nothing answers what is owed"
    );
    assert!(!bench.says("checks: pending"), "{}", bench.driver.dump());
}

/// **A requirement of bodies that an edit leaves alone keeps its answer**
/// while the run of the edit goes on, and while it is certified again.
///
/// *Red if* a part-way landing drops the answers it has no row for yet.
#[test]
fn a_requirement_the_edit_leaves_alone_keeps_its_answer() {
    let (mut bench, certifier, requirement) = with_clearance(0.005);
    certifier.0.lock().unwrap().shut = true;
    let node = bench.plate;
    bench.driver.app.perform_batch(vec![SessionOp::SetSlot {
        node,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(0.009),
    }]);
    for frame in 0..8 {
        bench.paced.hold((frame < 3).then_some(bench.cut));
        bench.frames(1);
        assert_eq!(
            judged(&bench, requirement),
            Some(Judged::Holds),
            "frame {frame}"
        );
    }
}

/// **A canceled run says that its checks were not run, and still counts the
/// requirement that the edit leaves alone.**
///
/// *Red if* a stopped run's requirements go with its checks, or are
/// pending.
#[test]
fn a_canceled_run_still_counts_the_requirement_it_knows() {
    let (mut bench, ..) = with_clearance(0.5);
    let node = bench.plate;
    bench.paced.hold(Some(bench.cut));
    bench.driver.app.perform_batch(vec![SessionOp::SetSlot {
        node,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(0.009),
    }]);
    bench.until_held();
    (bench.driver.app).perform_batch(vec![SessionOp::CancelEvaluation]);
    bench.frames(PAST_A_GLANCE);
    let said = "checks: 1 requirement broken, others not run";
    assert!(bench.says(said), "{}", bench.driver.dump());
}

/// **All of a document that opens part by part is in the view it opens
/// at**, where nobody moved the camera meanwhile; and where somebody did, it
/// stays as they left it.
///
/// *Red if* the first body landed spends the fit, the view is that of the
/// bodies that came in first, or a later one takes the view from the person.
#[test]
fn a_document_that_opens_part_by_part_is_all_in_view() {
    for moved in [false, true] {
        let mut bench = Bench::at_rest();
        let steps = Box::new(PacedEvaluator::by_steps());
        bench.driver.app.session = DocSession::new(shelled_plates(), Tol::witness(), steps);
        bench.driver.app.picks = crate::pickcache::PickCache::inline();
        bench.driver.app.document_replaced();
        let mut left = None;
        if moved {
            while bench.driver.app.derived.opening_view == crate::app::OpeningView::No
                || bench.driver.app.pending_fit == crate::pane::viewport::Fit::Owed
            {
                bench.frames(1);
            }
            let closer = crate::camera::CameraOp::Dolly { factor: 0.9 };
            let camera = &mut bench.driver.app.camera;
            *camera = crate::camera::apply(camera, &closer).expect("a dolly");
            left = Some(*camera);
        }
        bench.driver.settle().expect("settles");
        if let Some(left) = left {
            assert_eq!(bench.driver.app.camera, left);
            continue;
        }
        let opened = bench.driver.app.camera;
        bench.driver.click("Zoom to fit", 0).expect("fitted");
        bench.driver.settle().expect("settles");
        assert_eq!(opened, bench.driver.app.camera, "the fit of all of it");
        let [from, to] = [0.0, 1.0].map(|at| bench.driver.in_viewport(at, at).expect("a viewport"));
        let view = egui::Rect::from_two_pos(from, to);
        let of = bench.driver.scene().bounds().expect("plates");
        for x in [of.min_x, of.max_x] {
            for y in [of.min_y, of.max_y] {
                let at = bench.driver.at_point(Point3::new(x, y, of.min_z));
                let at = at.expect("in front of the camera");
                assert!(view.contains(at), "out of view: {x}, {y}: {at:?}");
            }
        }
    }
}

/// **A body marked as out of date is drawn faded in every frame of a
/// drag**, its own last one and one that a replaced run finished alike.
///
/// *Red if* the mark reaches the bodies held from before alone.
#[test]
fn a_marked_body_is_drawn_faded_in_every_frame_of_a_drag() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.paced.finishes();
    let mut blinks = Vec::new();
    let mut marked = 0;
    for step in 1..=4_u32 {
        bench.heights(10.0 + f64::from(step));
        for frame in 0..5 {
            bench.frames(1);
            if bench.driver.app.drawn.marked().contains(&bench.cut) {
                marked += 1;
                let flag = crate::scene::SceneMesh::FLAG_FADED;
                if !bench.shades().iter().any(|flags| flags & flag != 0) {
                    blinks.push((step, frame));
                }
            }
        }
    }
    assert!(marked > 0, "the premise");
    assert_eq!(
        blinks,
        Vec::new(),
        "of {marked} marked frames, (step, frame)"
    );
}

/// **The control under a resting pointer stays there** through an edit that
/// takes longer than a glance, from its first frame to its last.
#[test]
fn a_control_under_a_resting_pointer_stays() {
    let mut bench = Bench::at_rest();
    let select = SessionOp::Select(Selection::Node(bench.inputs[0]));
    bench.driver.app.perform_batch(vec![select]);
    bench.driver.settle().expect("settles");
    let on = "Go to the original body, Extrude";
    let at = bench.driver.find(on, 0).expect("drawn");
    bench.driver.move_to(at);
    bench.frames(3);
    bench.paced.hold(Some(bench.plate));
    bench.heights(15.0);
    for frame in 0..20 {
        if frame == 12 {
            bench.paced.hold(None);
        }
        bench.frames(1);
        let now = bench.driver.find(on, 0).expect("drawn");
        assert!(
            (now - at).length() < 1.0,
            "frame {frame}: {at:?} to {now:?}"
        );
    }
}

/// **A node deleted while it is worked out goes, and undo brings it back**
/// to the document as it was, with nothing held or marked at the end.
#[test]
fn a_node_deleted_while_it_is_worked_out_goes_and_comes_back() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.paced.finishes();
    bench.heights(15.0);
    bench.until_held();
    let ends = |bench: &mut Bench, nodes: BTreeSet<RecipeNodeId>| {
        bench.driver.settle().expect("settles");
        assert_eq!(bench.drawn(), [nodes, BTreeSet::new()]);
        assert!(bench.driver.app.drawn.marked().is_empty());
    };
    let node = bench.cut;
    (bench.driver.app).perform_batch(vec![SessionOp::DeleteNode { node }]);
    let left = &BTreeSet::from(bench.inputs) | &[bench.block].into();
    ends(&mut bench, left);
    bench.paced.hold(None);
    bench.driver.app.perform_batch(vec![SessionOp::Undo]);
    let all = [bench.cut, bench.block].into();
    ends(&mut bench, all);
}
