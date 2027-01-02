//! **A question on a large body is refined as far as one on a small
//! body** (`docs/DESIGN.md` `[tolerance.measure]`): no budget refuses the
//! first reading of a surface, and the kernel's fixed work pays only for
//! refining past it. Two lofts of lens sections, one of 2 stations and
//! one of 120, are asked a resolution neither can meet within a fixed
//! work the large one's reading alone passes. Work is counted, not timed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol};
use profile::SketchPlane;
use profile::test_support::bulge_loop;
use topo::{Body, Budget, Question};

/// A column of lens sections at `stations` heights, no two spans alike,
/// so no two of its walls' cells tie for the walk's next batch. No two
/// stations' arcs bulge alike either, so that the walls' weights move along
/// `v` and the cells take rounds.
fn column(stations: u32, tol: Tol) -> Body<f64> {
    let (mut sections, mut places, mut z) = (Vec::new(), Vec::new(), 0.0);
    for k in 0..stations {
        let half = 0.5 + 0.05 * (1.7 * f64::from(k)).sin();
        let more = 0.005 * (2.9 * f64::from(k)).cos();
        sections.push(vec![bulge_loop(vec![
            (Point2::new(half, 0.0), -0.4 - more),
            (Point2::new(-half, 0.0), -0.3 + more),
        ])]);
        places.push(SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
        z += 0.3 + 0.1 * (2.3 * f64::from(k)).cos();
    }
    let degree = if stations > 3 { 3 } else { 1 };
    sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, degree, tol)
        .expect("the column lofts")
        .body
        .into_body()
}

/// Red against charging the reading to the fixed work, where the large
/// column's question refines nothing at all.
/// Pinned red at every ε since CANAL PR 10641 (a high-order rule), where the small column
/// meets its resolution on a twentieth of the fixed work or less:
/// `work/canal/a-questions-small-column-meets-its-resolution-on-a-fraction-of-the-fixed-work-since-pr-10641.md`.
#[test]
fn a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one",
        &["the small column is refined with the fixed work 120000"],
        a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one_row,
    );
}

fn a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one_row() {
    let tol = Tol::witness();
    let work = 120_000;
    // The finest resolution there is, ε, which this work reaches on
    // neither.
    let asked = Question {
        budget: Budget::work(work),
        ..topo::test_support::resolution(tol.eps())
    };
    let spent = |stations| {
        topo::test_support::question_work(&column(stations, tol), tol, asked)
            .expect("the column measures")
    };
    let ((small_read, small), (large_read, large)) = (spent(2), spent(120));
    println!(
        "small: {small_read} read, {small} refined; large: {large_read} read, {large} refined"
    );
    assert!(
        small_read < work && large_read > work,
        "the large column's reading passes the fixed work ({work}) and the small one's does not: \
         {large_read}, {small_read}"
    );
    for (what, refined) in [("small", small), ("large", large)] {
        assert!(
            4 * refined > 3 * work && refined <= work,
            "the {what} column is refined with the fixed work {work}: {refined}"
        );
    }
}
