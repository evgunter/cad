//! **A run that ends behind a newer one of its drag**: the newer has landed
//! as far as it got, and the older one's body is the newest there is of a
//! node that the newer still owes. Through the whole app, with no clock.
//!
//! Module kind: **driver** — tests of the app driver.

use std::sync::Arc;

use super::*;
use crate::evalseam::{EvalRequest, EvalSeen, run_once};
use crate::generation::Generation;
use crate::session::Landing;

/// A run of a document that was shown, to end when the test says so.
struct Older {
    generation: Generation,
    doc: Arc<Doc<ProfileProgram>>,
}

impl Older {
    /// Of what `bench` shows now.
    fn of(bench: &Bench) -> Self {
        let session = bench.driver.session();
        Self {
            generation: session.generation(),
            doc: Arc::new(session.doc().clone()),
        }
    }

    /// It ends, with every node worked out.
    fn ends(&self, bench: &mut Bench) -> Landing {
        let request = EvalRequest {
            generation: self.generation,
            doc: Arc::clone(&self.doc),
            tol: Tol::witness(),
            resolver: None,
            kept: (Default::default(), pncad::document::RunOf::Preview),
        };
        let (cancel, watch) = Default::default();
        let ran = run_once(&request, &cancel, &watch);
        assert!(ran.is_ok(), "the premise: it is whole");
        let seen = EvalSeen::last(self.generation, Arc::clone(&self.doc), ran);
        bench.driver.app.session.land(seen)
    }
}

impl Bench {
    /// The next move of a drag of the plate, whose run gets as far as the
    /// held node.
    fn moves(&mut self, mm: f64) -> Older {
        self.ops(vec![SessionOp::PreviewGesture {
            node: self.plate,
            slot: SlotId::Distance,
            value: mm * 1e-3,
        }]);
        self.until_held();
        Older::of(self)
    }

    fn begins(&mut self) {
        self.ops(vec![SessionOp::BeginGesture {
            node: self.plate,
            slot: SlotId::Distance,
        }]);
    }

    /// The run that the body drawn of `node` is of.
    fn body_of(&self, node: RecipeNodeId) -> Option<Generation> {
        let index = self.driver.app.drawn.index().expect("a picture");
        crate::pickindex::LastDrawn::by(index).run_of(node)
    }
}

/// **The copies of a body that a run finished behind the landed one are drawn,
/// held**, and the landed run stays the newer one, which is
/// what acts and picks read. *Red if* a run older than the landed one gives
/// the picture nothing, or lands.
#[test]
fn an_older_runs_bodies_stand_in_for_what_the_newer_one_owes() {
    let mut bench = Bench::at_rest();
    let tol = Tol::witness();
    let doc = bench.driver.session().doc().clone();
    let copied = |doc: &Doc<ProfileProgram>| {
        let (doc, room) = inserted(doc, Node::Space, tol);
        let room = pncad::document::Operand::Var(doc.output(room, 0).expect("its space"));
        let cut = pncad::document::BodyRead::plain(pncad::document::Operand::from(bench.cut));
        let stand = pncad::document::stand().bundle();
        inserted(&doc, Node::place(cut, room, stand), tol)
    };
    let (doc, one) = copied(&doc);
    let (doc, other) = copied(&doc);
    let _open = bench.reopened(doc);
    bench.driver.settle().expect("settles");
    let slow = BTreeSet::from([one, other]);
    let own = bench.drawn()[0].clone();
    assert!(slow.is_subset(&own), "the premise");

    bench.begins();
    bench.paced.hold(Some(bench.cut));
    let first = bench.moves(11.0);
    let second = bench.moves(12.0);
    let third = bench.moves(13.0);
    let landed = bench.driver.session().landed_generation();
    assert_eq!(landed, Some(third.generation), "the premise");

    assert_eq!(second.ends(&mut bench), Landing::Overtaken);
    bench.frames(2);
    assert_eq!(bench.drawn()[1], slow, "in their places");
    for node in &slow {
        assert_eq!(bench.body_of(*node), Some(second.generation));
    }
    let session = bench.driver.session();
    assert_eq!(session.landed_generation(), landed, "nothing goes back");
    assert!(session.landed_run().is_some_and(|run| run.goes_on()));

    // One older than what is drawn now changes nothing.
    assert_eq!(first.ends(&mut bench), Landing::Stale);
    bench.frames(2);
    assert_eq!(bench.body_of(one), Some(second.generation));

    // Nor does it once the newest run has its own.
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert_eq!(bench.drawn(), [own, BTreeSet::new()]);
    assert_eq!(second.ends(&mut bench), Landing::Stale);
}

/// **A drag slower than a glance shades its body once**: each picture of it
/// is of an older value than the pointer's, so the shade stays from the first
/// glance to the last move's own body. *Red if* a new body drops the shade.
#[test]
fn a_slow_drag_does_not_blink_at_each_new_body() {
    let mut bench = Bench::at_rest();
    bench.begins();
    bench.paced.hold(Some(bench.cut));
    let mut before = bench.moves(11.0);
    bench.frames(PAST_A_GLANCE);
    let faded = |bench: &Bench| bench.shades().iter().any(|f| f & FADED != 0);
    assert!(faded(&bench), "the premise");
    for step in 0..4 {
        let next = bench.moves(12.0 + f64::from(step));
        assert_eq!(before.ends(&mut bench), Landing::Overtaken);
        for frame in 0..PAST_A_GLANCE {
            bench.frames(1);
            assert!(faded(&bench), "step {step}, frame {frame}");
        }
        assert_eq!(bench.body_of(bench.cut), Some(before.generation));
        before = next;
    }
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    assert!(!faded(&bench));
}

/// **What the person went back from is not drawn**, though the document that
/// they went back to still owes the body. *Red if* a run of a drag given up
/// fills that one in.
#[test]
fn a_run_of_a_drag_given_up_fills_nothing_in() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    bench.begins();
    let first = bench.moves(11.0);
    let second = bench.moves(12.0);
    assert_eq!(first.ends(&mut bench), Landing::Overtaken);
    bench.ops(vec![SessionOp::CancelGesture]);
    bench.until_held();
    let landed = bench.driver.session().landed_run().expect("a run");
    assert!(landed.goes_on(), "the premise: the cut is owed");
    assert_eq!(second.ends(&mut bench), Landing::Stale);
}

/// **A body that is right is plain while another is dragged**, though it was
/// shaded when that drag began, and its new body came with a run that a move
/// replaced. *Red if* the landed run is the replaced one, which does not say
/// whether the document's own has the body.
#[test]
fn a_right_body_loses_its_shade_in_a_drag_of_another() {
    let mut bench = Bench::at_rest();
    bench.paced.finishes();
    bench.paced.hold(Some(bench.height));
    bench.ops(vec![SessionOp::SetSlot {
        node: bench.height,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(0.015),
    }]);
    bench.until_held();
    bench.frames(PAST_A_GLANCE);
    let marked = |bench: &Bench, node| bench.driver.app.drawn.marked().contains(&node);
    assert!(marked(&bench, bench.block), "the premise");
    bench.begins();
    for step in 0..PAST_A_GLANCE {
        bench.ops(vec![SessionOp::PreviewGesture {
            node: bench.plate,
            slot: SlotId::Distance,
            value: 0.011 + 1e-4 * step as f64,
        }]);
        bench.paced.hold(Some(bench.cut));
        bench.frames(1);
        assert!(step < 2 || !marked(&bench, bench.block), "step {step}");
    }
    assert!(
        bench.driver.session().busy(),
        "the premise: it never paused"
    );
}
