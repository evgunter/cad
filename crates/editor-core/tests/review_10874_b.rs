//! **Runs that share a union through one prior, at once in one pool** (the
//! second review of PR 10874).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr
)]

use std::sync::{Arc, mpsc};
use std::time::Duration;

use editor_core::eval::evaluate_reads;
use editor_core::{
    Bodies, CancelToken, EvalOptions, Evaluation, Node, PriorRun, ProfileDoc, RecipeNodeId,
};
use geom_core::{Interval, Tol};

use crate::fixture::{self, insert};
use crate::the_gather_reads_the_records_of_what_it_gathers as unit;

/// Two cylinders through one another as one union, and a reader of it.
fn scene() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("review-10874-b", Tol::witness());
    let (doc, a) = unit::cylinder(doc, [0.0, 0.0]);
    let (doc, b) = unit::cylinder(doc, [0.0, 0.0]);
    let (doc, b) = fixture::slid(doc, a, b, [3.0, 0.0, 0.0]);
    let (doc, door) = insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let (doc, reader) = insert(
        doc,
        Node::Union {
            members: Bodies::spelled(vec![door.into()]),
        },
    );
    (doc, door, reader)
}

fn run(
    doc: &ProfileDoc,
    read: RecipeNodeId,
    prior: Option<&Evaluation<Interval>>,
    parallel: bool,
) -> Evaluation<Interval> {
    evaluate_reads::<Interval>(
        doc,
        &[read],
        prior.map(|ev| ev as &dyn PriorRun<Interval>),
        &CancelToken::new(),
        &EvalOptions {
            parallel,
            ..EvalOptions::default()
        },
        Tol::witness(),
    )
    .unwrap_or_else(|_| panic!("nothing stops the run"))
    .into_evaluation()
}

/// **Runs over one prior that built the union and read it nowhere**, each
/// a job of one map in one pool, with jobs between them that free a worker
/// at some point of the gate's run. The first run runs the gate, whose own
/// maps are in the same pool: a freed worker takes a piece of one, and the
/// gate's thread, which waits for that piece, takes another run meanwhile,
/// which asks for the gate below it on its own stack. In which round the
/// runs did not end, if any.
fn ends(threads: usize, rounds: u64) -> Result<(), u64> {
    let (doc, door, reader) = scene();
    let (tell, told) = mpsc::channel();
    // A run that never ends is left behind: the test's process ends it.
    std::thread::spawn(move || {
        let base = run(&doc, door, None, false);
        let at = std::time::Instant::now();
        let _ = run(&doc, reader, Some(&base), false);
        let gate = u64::try_from(at.elapsed().as_micros()).expect("a short run");
        for round in 0..rounds {
            let base = run(&doc, door, None, false);
            let _ = tell.send(round);
            let jobs = 2 * u32::try_from(threads).expect("a few threads");
            let _ = fixture::on_pool(threads, || {
                geom_core::k_stats::par_map(0..jobs, |k| {
                    let drawn = (round * 64 + u64::from(k) + 1)
                        .wrapping_mul(0x9e37_79b9_7f4a_7c15)
                        .rotate_left(23)
                        .wrapping_mul(0xbf58_476d_1ce4_e5b9)
                        >> 32;
                    if drawn % 2 == 0 {
                        let wait = gate / 5 + (drawn >> 1) % gate;
                        std::thread::sleep(Duration::from_micros(wait));
                        return 0;
                    }
                    let ev = run(&doc, reader, Some(&base), false);
                    format!("{:?}", ev.stand(reader).expect("it stands").verdicts()).len()
                })
            });
        }
        let _ = tell.send(rounds);
    });
    let mut at = 0;
    while at < rounds {
        match told.recv_timeout(Duration::from_secs(20)) {
            Ok(round) => at = round,
            Err(_) => return Err(at),
        }
    }
    Ok(())
}

#[test]
fn runs_over_one_prior_at_once_in_one_pool_end() {
    let stuck: Vec<String> = [4, 8]
        .into_iter()
        .filter_map(|threads| {
            ends(threads, 150)
                .err()
                .map(|round| format!("{threads} threads, round {round}"))
        })
        .collect();
    assert!(stuck.is_empty(), "never ended: {stuck:#?}");
}
