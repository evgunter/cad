//! **A piece cut out of the middle of a curved face goes back without a
//! trace.** The face round the piece and the piece meet round one whole ring
//! of edges, which the coplanar merge kills one by one, the last with its ring.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled, brick, finished, revolved_about_y};
use topo::{AtRestBody, Body};

use crate::common::differential::outcome;

fn put_back(what: &str, whole: &AtRestBody<f64>, tool: &AtRestBody<f64>) {
    let tol = Tol::witness();
    let taken = |r: Result<topo::BooleanResult<f64>, topo::BooleanError>| {
        finished(
            "a piece",
            Body::clone(&r.unwrap().body().unwrap().body),
            tol,
        )
    };
    let volume = |b: &AtRestBody<f64>| {
        topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
            .unwrap()
            .enclosure
            .volume
    };
    let cut = topo::subtract(whole, tool, tol);
    if let Err(e) = &cut {
        println!("{what}: cut {e:?}");
        return;
    }
    let piece = topo::intersect(whole, tool, tol);
    if let Err(e) = &piece {
        println!("{what}: piece {e:?}");
        return;
    }
    let (cut, piece) = (taken(cut), taken(piece));
    println!(
        "{what}: whole {:?} cut {:?} piece {:?}",
        n(whole),
        n(&cut),
        n(&piece)
    );
    for r in [
        topo::union(&cut, &piece, tol),
        topo::union(&piece, &cut, tol),
    ] {
        if let Ok(b) = &r {
            let b = b.body().unwrap();
            println!("  {:?} skipped {:?}", n(&b.body), b.naming.merge_skipped);
        }
        println!("  {}", outcome(r, volume(whole), tol));
    }
}
fn n(b: &Body<f64>) -> [usize; 3] {
    [b.faces().count(), b.edges().count(), b.vertices().count()]
}

#[test]
fn probe_put_back() {
    let tol = Tol::witness();
    let tool = |xs, ys, zs| finished("the tool", brick::<f64>(xs, ys, zs, tol), tol);
    let rev = |pts: Vec<(f64, f64, f64)>, r| {
        finished(
            "whole",
            revolved_about_y(
                pts.into_iter()
                    .map(|(x, y, b)| (Point2::new(x, y), b))
                    .collect(),
                r,
                tol,
            ),
            tol,
        )
    };
    let ball = finished(
        "ball",
        ball_poled(1.0, Vec3::zero(), Vec3::new(0.0, 1.0, 0.0), tol),
        tol,
    );
    let side = tool((-2.0, -0.1), (-0.3, 0.25), (-0.2, 0.35));
    put_back("ball", &ball, &side);
    put_back(
        "lemon",
        &rev(vec![(0.0, -1.0, 0.4), (0.0, 1.0, 0.0)], Revolution::Full),
        &side,
    );
    put_back(
        "rod",
        &rev(
            vec![
                (0.0, -1.0, 0.0),
                (1.0, -1.0, 0.0),
                (1.0, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ],
            Revolution::Full,
        ),
        &side,
    );
    put_back(
        "cone",
        &rev(
            vec![
                (0.0, -1.0, 0.0),
                (1.0, -1.0, 0.0),
                (0.7, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ],
            Revolution::Full,
        ),
        &side,
    );
    put_back(
        "dome-ended",
        &rev(
            vec![
                (0.0, -1.0, 0.0),
                (1.0, -1.0, 0.2),
                (1.0, 1.0, 0.0),
                (0.0, 1.0, 0.0),
            ],
            Revolution::Full,
        ),
        &side,
    );
    let half = rev(
        vec![
            (0.0, -1.0, 0.0),
            (1.0, -1.0, 0.0),
            (1.0, 1.0, 0.0),
            (0.0, 1.0, 0.0),
        ],
        Revolution::Partial(core::f64::consts::PI),
    );
    let up = tool((-0.3, 0.25), (-0.3, 0.25), (-2.0, -0.1));
    let dn = tool((-0.3, 0.25), (-0.3, 0.25), (0.1, 2.0));
    put_back("half rod up", &half, &up);
    put_back("half rod dn", &half, &dn);
}
