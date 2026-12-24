//! **Finishing a body an operation returned finished changes nothing.**
//! The measuring helpers of these tests take the finished body as it came
//! (`topo::test_support::Finishing`) and do not finish it again, so what a
//! second finish answers is held here: a union with a section between two
//! curved faces, a shell with a void, and a fillet.
#![allow(clippy::expect_used)]

use geom_core::{Tol, Vec3};
use sweep::test_support::{at_rest, brick, finished};
use topo::{AtRestBody, Body};

fn tol() -> Tol {
    Tol::witness()
}

/// `body` as construction state again, finished: no part of the finished
/// body and none of the finish's own products differs.
fn again(what: &str, body: &AtRestBody<f64>) {
    let second = finished(what, Body::clone(body), tol());
    let differ = body.finished_differences(&second);
    assert!(differ.is_empty(), "{what}: {differ:?}");
}

#[test]
fn finishing_a_finished_body_again_changes_nothing() {
    let cube = at_rest(
        &brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol()),
        tol(),
    );
    let ball = |at: Vec3<f64>| {
        let ball = sweep::test_support::revolved_about_y(
            vec![
                (geom_core::Point2::new(0.0, -1.0), 1.0),
                (geom_core::Point2::new(0.0, 1.0), 0.0),
            ],
            sweep::Revolution::Full,
            tol(),
        );
        let to = geom_core::RigidMotion::translation(at).expect("a finite motion");
        let moved = topo::transform_rigid(&ball, &to).expect("the ball moves");
        finished("the ball", moved, tol())
    };
    let union = topo::union(
        &ball(Vec3::new(0.0, 0.0, 0.0)),
        &ball(Vec3::new(1.4, 0.0, 0.0)),
        tol(),
    )
    .expect("the balls unite");
    again("two balls united", &union.body().expect("a body").body);
    let shelled =
        topo::shell(&cube, 0.1, tol(), geom_core::WorkAllowance::ONE).expect("the cube hollows");
    again("a hollow cube", &shelled.body);
    let edges: Vec<_> = cube.edges().map(|(e, _)| e).take(1).collect();
    let rounded = sweep::blend::fillet_edges(&cube, &edges, 0.1, tol()).expect("an edge fillets");
    again("a cube with a rounded edge", &rounded.body);
}
