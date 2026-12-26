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

/// Who takes the indexes on the way to one, and whether that one is wanted.
struct Taker {
    unwanted: bool,
    taken: std::sync::Mutex<Vec<crate::pickindex::PickIndex>>,
}

impl crate::evalseam::IndexSteps for Taker {
    fn hand_out(&self, index: crate::pickindex::PickIndex) {
        self.taken.lock().expect("unpoisoned").push(index);
    }

    fn given_up(&self) -> bool {
        self.unwanted
    }
}

impl Bench {
    /// The index of the landed run, built for a taker, and those on the way.
    fn index(
        &self,
        unwanted: bool,
    ) -> (
        Result<crate::pickindex::PickIndex, crate::pickindex::PickIndexError>,
        Vec<crate::pickindex::PickIndex>,
    ) {
        let run = self.driver.session().landed_run().expect("a run");
        let taker = Taker {
            unwanted,
            taken: Default::default(),
        };
        let shown = crate::world::Shown::none();
        let index = crate::pickindex::PickIndex::build_in_steps(
            run.pair(),
            crate::pickindex::PictureKey::of(run.generation(), self.driver.app.delta, shown),
            Tol::witness(),
            &mut Default::default(),
            run.last_drawn(),
            Some(&taker),
        );
        (index, taker.taken.into_inner().expect("unpoisoned"))
    }
}

/// **An index that is wanted no more tessellates no older run's body**: the
/// newest run has got further, and its own bodies wait for the worker. *Red
/// if* the worker finishes the older body, which nobody will see.
#[test]
fn an_index_nobody_wants_tessellates_no_older_body() {
    let mut bench = Bench::at_rest();
    let doc = bench.driver.session().doc().clone();
    let _open = bench.reopened(doc);
    bench.driver.settle().expect("settles");
    bench.begins();
    bench.paced.hold(Some(bench.cut));
    let first = bench.moves(11.0);
    let _second = bench.moves(12.0);
    assert_eq!(first.ends(&mut bench), Landing::Overtaken);
    let whole = bench.index(false).0.expect("an index");
    let of = crate::pickindex::LastDrawn::by(&whole).run_of(bench.cut);
    assert_eq!(of, Some(first.generation), "the premise");
    let unwanted = bench.index(true).0;
    assert!(matches!(
        unwanted,
        Err(crate::pickindex::PickIndexError::GivenUp)
    ));
}

/// **An older run's body that takes long to tessellate is priced with the
/// others, and the picture without it comes first.** *Red if* the budget does
/// not know of it, or if what the newest run has waits for it.
#[test]
fn a_long_older_body_is_priced_and_the_others_do_not_wait_for_it() {
    use pncad::document::LoopProgram;
    let tol = Tol::witness();
    let mut bench = Bench::at_rest();
    let corner = |i| {
        let (y, x) = (core::f64::consts::TAU * f64::from(i) / 300.0).sin_cos();
        (0.03 * x, 0.03 * y)
    };
    let profile = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon((0..300).map(corner))
                .expect("finite")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let (doc, profile) = inserted(&Doc::empty_derived("a-long-body", tol), profile, tol);
    let extrude = Node::Extrude {
        profile: profile.into(),
        distance: len(0.01),
        slide: pncad::document::straight(),
    };
    let (doc, plate) = inserted(&doc, extrude, tol);
    let (doc, there) = crate::test_support::placed_read(&doc, plate.into(), tol);
    let _open = bench.reopened(doc);
    bench.driver.settle().expect("settles");
    bench.plate = plate;
    bench.begins();
    bench.paced.hold(Some(plate));
    let first = bench.moves(11.0);
    let _second = bench.moves(12.0);
    assert_eq!(first.ends(&mut bench), Landing::Overtaken);
    let of = |index: &_| crate::pickindex::LastDrawn::by(index).run_of(there);
    let (index, on_the_way) = bench.index(false);
    let index = index.expect("an index");
    assert_eq!(of(&index), Some(first.generation));
    let [before] = &on_the_way[..] else {
        panic!("{} on the way", on_the_way.len());
    };
    assert!(of(before).is_some_and(|of| of < first.generation));
    let run = bench.driver.session().landed_run().expect("a run");
    let (doc, eval) = run.pair();
    let shown = crate::world::Shown::none();
    let priced = crate::pickindex::bodies_to_draw(doc, eval, &shown, run.last_drawn());
    assert_eq!(priced.len(), 1);
}

/// **What a drag that was given up had finished is not drawn after it**, where
/// it had landed and nothing had drawn it yet. *Red if* the run of the document
/// that the person went back to takes it over.
#[test]
fn what_a_drag_given_up_had_finished_is_not_taken_over() {
    let mut bench = Bench::at_rest();
    bench.paced.hold(Some(bench.cut));
    bench.heights(15.0);
    bench.until_held();
    let drawn = bench.body_of(bench.cut);
    bench.begins();
    let first = bench.moves(11.0);
    let _second = bench.moves(12.0);
    assert_eq!(first.ends(&mut bench), Landing::Overtaken);
    bench.ops(vec![SessionOp::CancelGesture]);
    bench.until_held();
    bench.frames(3);
    assert_eq!(bench.body_of(bench.cut), drawn);
}

/// **A typed edit is shown what the drag before it still finishes**, held,
/// while its own body is owed: that is newer than the one drawn. Once its own
/// is in, nothing of the drag comes.
#[test]
fn a_typed_edit_is_shown_what_the_drag_before_it_finishes() {
    let mut bench = Bench::at_rest();
    bench.begins();
    bench.paced.hold(Some(bench.cut));
    let first = bench.moves(30.0);
    bench.ops(vec![SessionOp::CommitGesture {
        node: bench.plate,
        slot: SlotId::Distance,
    }]);
    bench.frames(2);
    let drawn = bench.body_of(bench.cut);
    bench.ops(vec![SessionOp::SetSlot {
        node: bench.plate,
        slot: SlotId::Distance,
        value: crate::props::SlotValue::Continuous(0.012),
    }]);
    bench.until_held();
    assert_eq!(first.ends(&mut bench), Landing::Overtaken);
    bench.frames(3);
    assert_ne!(bench.body_of(bench.cut), drawn);
    assert_eq!(bench.body_of(bench.cut), Some(first.generation));
    assert!(bench.drawn()[1].contains(&bench.cut), "held");
    bench.paced.hold(None);
    bench.driver.settle().expect("settles");
    let newest = Some(bench.driver.session().generation());
    assert_eq!(first.ends(&mut bench), Landing::Stale);
    bench.frames(3);
    assert_eq!(bench.body_of(bench.cut), newest);
}
