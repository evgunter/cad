//! **What a question's work comes to turns on the question alone**
//! (DESIGN `[failure]`, "Work is counted where it is done, in one unit"):
//! one operation asked over and over, with what the kernel keeps empty and
//! full, asks the same questions, and each costs the same.
//!
//! Four ways of asking, for each operation:
//!
//! - **first**, on bodies just built. Under `cargo nextest` each row is a
//!   process of its own, so the tables that the process keeps are empty too
//!   where nothing that built the bodies filled them;
//! - **again**, on the same bodies, whose curves and surfaces hold what they
//!   read;
//! - **apart**, on equal bodies built anew, whose curves and surfaces hold
//!   nothing, with this thread's memos full;
//! - **elsewhere**, on a thread that kept nothing.
//!
//! A store that hands out what it holds uncharged costs **again** or
//! **apart** less than **first**. One that knows a result by the object
//! that holds it, and not by its content, is not told by these rows: that is
//! `geom_core::work`'s own.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::work::{Asked, questions_in};
use geom_core::{Point2, Point3, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support as ts;
use topo::Body;

type Finished = <f64 as topo::AtRestPolicy>::Finished;

/// A question by where it was opened, and its work.
fn told(asked: &[Asked]) -> Vec<(String, u64)> {
    asked
        .iter()
        .map(|q| (format!("{}:{}", q.at.file(), q.at.line()), q.work))
        .collect()
}

/// Each question of `ask`, over bodies that `build` makes, is the same in
/// all four ways (module docs), and there is one that costs `least`.
fn asks_alike<B: Send>(least: u64, build: impl Fn() -> B + Sync, ask: impl Fn(&B) + Sync) {
    let count = |bodies: &B| told(&questions_in(|| ask(bodies)).1);
    let bodies = build();
    let first = count(&bodies);
    let again = count(&bodies);
    let apart = count(&build());
    let elsewhere = std::thread::scope(|s| {
        s.spawn(|| count(&build()))
            .join()
            .expect("the same operation")
    });
    let dearest = first.iter().map(|(_, work)| *work).max().unwrap_or(0);
    assert!(dearest >= least, "the dearest question costs {dearest}");
    for (how, now) in [("again", again), ("apart", apart), ("elsewhere", elsewhere)] {
        let differ = first.iter().zip(&now).find(|(a, b)| a != b);
        assert_eq!(differ, None, "{how}");
        assert_eq!(first.len(), now.len(), "{how}");
    }
}

fn finished(name: &str, body: Body<f64>) -> Finished {
    ts::finished(name, body, Tol::witness())
}

/// A drum of four spline walls that bulge.
fn drum() -> Body<f64> {
    let ring = |r: f64| vec![bulge_loop(ts::arc_polygon(4, r, Point2::new(0.0, 0.0)))];
    let at = |z: f64| profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, z));
    sweep::loft_body::<f64>(
        &[ring(1.0), ring(1.3), ring(1.0)],
        &[at(0.0), at(0.5), at(1.0)],
        &sweep::LoftMatch::InOrder,
        2,
        Tol::witness(),
    )
    .expect("the drum lofts")
    .body
    .into_body()
}

/// A Boolean that marches a plane across spline walls, and finishes what it
/// makes.
#[test]
fn a_drum_cut_by_a_brick() {
    let tol = Tol::witness();
    asks_alike(
        10_000,
        || {
            let brick = ts::brick::<f64>((0.3, 2.0), (-2.0, 2.0), (-1.0, 2.0), tol);
            (finished("the drum", drum()), finished("the brick", brick))
        },
        |(drum, brick)| {
            topo::subtract(drum, brick, tol).expect("the drum is cut");
        },
    );
}

/// A shell, whose walls' offset fits are the dear part.
#[test]
fn a_drum_shelled() {
    let tol = Tol::witness();
    asks_alike(
        100_000,
        || finished("the drum", drum()),
        |drum| {
            let _ = topo::shell(drum, 0.05, tol, geom_core::WorkAllowance::ONE);
        },
    );
}

/// A loft whose walls twist, cut by a plane across all of them.
#[test]
fn a_twisted_loft_cut_by_a_brick() {
    let tol = Tol::witness();
    asks_alike(
        10_000,
        || {
            let brick = ts::brick::<f64>((-1.0, 3.0), (-1.0, 3.0), (0.4, 2.0), tol);
            let twisted = crate::common::approx::twisted_lofted(0.6);
            (
                finished("the loft", twisted.body.into_body()),
                finished("the brick", brick),
            )
        },
        |(twisted, brick)| {
            topo::subtract(twisted, brick, tol).expect("the loft is cut");
        },
    );
}
