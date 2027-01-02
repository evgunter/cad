//! **A boolean's rows name the operands' own edges, whatever it cut for
//! itself.** Where a section runs inside a ball's face and crosses no edge, the
//! boolean cuts that face along a meridian and runs again on the cut operands
//! (`topo::boolean::ops`, `reenter_cut_in`). A cut that ends on the rim of a
//! hole splits the rim, and the second run finds the other operand crossing the
//! new half. The naming layer asks the operand's table for the edge of a row, so
//! the row has to say the rim.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::PI;

use geom_core::{Point2, Point3, RigidMotion, Tol};
use profile::SketchPlane;
use sweep::Revolution;
use sweep::test_support::{at_rest, finished, prism_on, revolved_about_y};
use topo::{AtRestBody, BooleanBody, BooleanOp, BooleanResult, Operand, OperandEdge};

type Solid = AtRestBody<f64>;

fn tol() -> Tol {
    Tol::witness()
}

/// `outline`, points with bulges, turned about y.
fn turned(outline: &[(f64, f64, f64)]) -> Solid {
    let outline = outline.iter().map(|&(r, y, b)| (Point2::new(r, y), b));
    let body = revolved_about_y(outline.collect(), Revolution::Full, tol());
    at_rest(&body, tol())
}

fn run(what: &str, op: BooleanOp, a: &Solid, b: &Solid) -> BooleanBody<f64> {
    match topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(made)) => made,
        other => panic!("{what}: {:?}, not a body", other.map(drop)),
    }
}

fn volume(what: &str, body: &Solid) -> f64 {
    topo::test_support::pinned_volume(what, body, tol()).volume
}

/// The 1 × 1 post along x from −0.6 to 0.6, turned about its own axis.
fn post(degrees: f64) -> Solid {
    let (s, c) = degrees.to_radians().sin_cos();
    let corner = |x: f64, y: f64| (Point2::new(x * c - y * s, x * s + y * c), 0.0);
    let outline = [(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)];
    let outline = outline.map(|(x, y)| corner(x, y)).to_vec();
    let plane = SketchPlane::from_frame(RigidMotion::axes_yz(Point3::new(-0.6, 0.0, 0.0)));
    finished("the post", prism_on(plane, outline, 1.2, tol()), tol())
}

/// How many rows of `made` name an edge, each an edge that its operand has.
fn rows_name_edges_of(what: &str, made: &BooleanBody<f64>, operands: [&Solid; 2]) -> usize {
    let naming = &made.naming;
    let has = |operand: Operand, edge| {
        let body = operands[usize::from(operand == Operand::B)];
        assert!(
            body.get_edge(edge).is_some(),
            "{what}: {edge:?} of {operand:?}"
        );
    };
    for row in &naming.edge_classes {
        let OperandEdge::Of(edge) = row.edge(naming) else {
            panic!("{what}: no operand here is a fused tool");
        };
        has(row.operand, edge);
    }
    for row in &naming.shared_rims {
        has(Operand::A, row.a);
        has(Operand::B, row.b);
    }
    for row in &naming.rim_chords {
        has(row.operand, row.edge);
    }
    assert!(
        naming.edge_classes.is_sorted(),
        "{what}: the rows are sorted"
    );
    naming.edge_classes.len()
}

/// A ball drilled along its poles, and a ball with a rod standing out at them,
/// against a post whose ends cut the face in circles that cross no edge. *Breaks
/// if* a row keeps the key of the half that a cut split off a rim.
#[test]
fn a_post_across_a_balls_rims_is_classed_on_the_rims() {
    let ball = turned(&[(0.0, -0.7, 1.0), (0.0, 0.7, 0.0)]);
    let rod = turned(&[
        (0.0, -1.5, 0.0),
        (0.5, -1.5, 0.0),
        (0.5, 1.5, 0.0),
        (0.0, 1.5, 0.0),
    ]);
    for (what, op) in [
        ("drilled", BooleanOp::Subtract),
        ("with a rod", BooleanOp::Union),
    ] {
        let ball = run(what, op, &ball, &rod).body;
        for degrees in [30.0, 45.0] {
            let post = post(degrees);
            let made = |op, a, b| {
                let what = format!("{what}, {degrees}, {op:?}");
                let made = run(&what, op, a, b);
                assert!(rows_name_edges_of(&what, &made, [a, b]) > 0, "{what}: rows");
                volume(&what, &made.body)
            };
            let [v, w] = [&ball, &post].map(|s| volume(what, s));
            let both = made(BooleanOp::Intersect, &ball, &post);
            let near = |got: f64, want: f64| assert!((got - want).abs() < 1e-6, "{got}, {want}");
            near(made(BooleanOp::Intersect, &post, &ball), both);
            near(made(BooleanOp::Union, &ball, &post), v + w - both);
            near(made(BooleanOp::Union, &post, &ball), v + w - both);
            near(made(BooleanOp::Subtract, &ball, &post), v - both);
            near(made(BooleanOp::Subtract, &post, &ball), w - both);
        }
    }
    // What a bore leaves of a ball is a ball of the rims' half distance.
    let drilled = run("drilled", BooleanOp::Subtract, &ball, &rod).body;
    let left = 4.0 / 3.0 * PI * (0.7f64.powi(2) - 0.25).powf(1.5);
    assert!((volume("drilled", &drilled) - left).abs() < 1e-6);
}

/// The drilled ball less one tool of two solids: a block whose side cuts the
/// ball's face in a circle that crosses no edge, and a plug as wide as the
/// hole that stands on its upper rim. The block is opposite the ball's seam, so
/// the cut ends inside the rim. *Breaks if* a shared rim keeps the key of
/// the half that the cut split off.
#[test]
fn a_plug_on_a_balls_rim_shares_the_rim() {
    let ball = turned(&[(0.0, -1.0, 1.0), (0.0, 1.0, 0.0)]);
    let straight = |from: f64, to: f64| {
        turned(&[
            (0.0, from, 0.0),
            (0.5, from, 0.0),
            (0.5, to, 0.0),
            (0.0, to, 0.0),
        ])
    };
    let drilled = run("drilled", BooleanOp::Subtract, &ball, &straight(-1.5, 1.5)).body;
    let square = [(-0.6, -0.6), (0.6, -0.6), (0.6, 0.6), (-0.6, 0.6)];
    let square = square.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let plane = SketchPlane::from_frame(RigidMotion::axes_yz(Point3::new(-1.6, 0.0, 0.0)));
    let block = finished("the block", prism_on(plane, square, 0.7, tol()), tol());
    let plug = straight(0.75f64.sqrt(), 1.5);
    let tool = run("the tool", BooleanOp::Union, &block, &plug).body;
    let made = run("less the tool", BooleanOp::Subtract, &drilled, &tool);
    assert!(!made.naming.shared_rims.is_empty());
    rows_name_edges_of("less the tool", &made, [&drilled, &tool]);
    let cap = PI * 0.01 * (3.0 - 0.1) / 3.0;
    let left = volume("less the tool", &made.body);
    assert!((left - (volume("drilled", &drilled) - cap)).abs() < 1e-6);
}
