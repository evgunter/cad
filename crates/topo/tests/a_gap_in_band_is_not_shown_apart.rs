//! **What `census::one_carrier` answers where a gap stands in the band or a
//! face stands inside another's hole**, read off the record of a union: rows
//! written for the review of the glue door's question whether two faces on
//! one carrier meet. The unions themselves may refuse; the question's record
//! is what each row reads.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Bracket;
use geom_core::{Point3, Sign, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
use topo::{AtRestBody, Body, BooleanResult};

fn prism(sides: &[(f64, f64)], heights: (f64, f64)) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        sides,
        heights,
        Point3::new,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    finished("a prism", body, tol)
}

fn rect(x: (f64, f64), y: (f64, f64)) -> [(f64, f64); 4] {
    [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
}

/// The question's answers over `union(a, b)`, and how often it was left
/// undecided.
fn asked(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> (Vec<Sign>, usize) {
    let question = topo::OneCarrierRead::Apart.erased();
    let bracket = Bracket::open();
    let _ = topo::union(a, b, Tol::witness());
    let record = bracket.finish();
    let answers = record.verdicts.iter().filter(|v| v.predicate == question);
    let open = (record.escalations.iter()).filter(|e| e.source.predicate == Some(question));
    (answers.map(|v| v.sign).collect(), open.count())
}

/// **A post beside the wall of a hole is parted from the frame only where no
/// edge of it may meet the wall.** The post stands off one side of the hole
/// by a gap, and far from the other three, so every loop has corners decided
/// outside the other cap whatever the gap: at a gap in the band only the
/// edges say that the two may meet. A reading that forgets them parts the
/// caps, and a leaf would certify on it.
#[test]
fn a_post_in_band_of_its_holes_wall_is_not_shown_apart() {
    let tol = Tol::witness();
    let hole = prism(&rect((1.0, 2.0), (1.0, 2.0)), (-1.0, 2.0));
    let block = prism(&rect((0.0, 3.0), (0.0, 3.0)), (0.0, 1.0));
    let Ok(BooleanResult::Body(frame)) = topo::subtract(&block, &hole, tol) else {
        panic!("the hole cuts the block");
    };
    for gap in [1.5, 5.0, 9.0] {
        let near = 1.0 + gap * tol.eps();
        let post = prism(&rect((near, 1.5), (1.25, 1.75)), (0.0, 1.0));
        for (a, b) in [(&frame.body, &post), (&post, &frame.body)] {
            assert_eq!(asked(a, b), (vec![], 2), "{gap} epsilons off");
        }
    }
    let post = prism(
        &rect((1.0 + 20.0 * tol.eps(), 1.5), (1.25, 1.75)),
        (0.0, 1.0),
    );
    // Shown apart, the pair is clear, and since PR 10503 the glue search's
    // clear pair leaves no verdict on the record (it keeps the parted fact
    // beside it, F71). So `([], 0)` is the gap shown apart, beside the band's
    // `([], 2)`.
    assert_eq!(asked(&frame.body, &post), (vec![], 0));
}
