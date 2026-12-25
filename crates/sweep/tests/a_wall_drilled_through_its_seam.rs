//! **A wall of a full turn is drilled alike wherever its seam stands.** A
//! pipe, a cup, a cone's pipe and a rod, each one full revolve, less a tool
//! that goes through both sides. Where the seam runs through an opening the
//! cut walls off the whole rest of the wall as the new piece, and the piece
//! left is half the opening, whose whole boundary lies on the new one's: so
//! the wall's other opening has to be placed by the new piece's own boundary.
//!
//! `y` is the axis, and the seam stands at azimuth 0. The tool is turned
//! about the axis instead, so an azimuth is the angle from the opening's
//! middle to the seam.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{at_rest, extruded, revolved_about_y, sketch_from_axes};
use topo::{AtRestBody, BooleanOp, BooleanResult};

type Solid = AtRestBody<f64>;

fn tol() -> Tol {
    Tol::witness()
}

/// The full revolve of the polygon `at` of `(radius, height)`.
fn turned(at: &[(f64, f64)]) -> Solid {
    let outline = at.iter().map(|&(r, y)| (Point2::new(r, y), 0.0)).collect();
    at_rest(&revolved_about_y(outline, Revolution::Full, tol()), tol())
}

fn pipe(bore: f64) -> Solid {
    turned(&[(bore, 0.0), (1.0, 0.0), (1.0, 2.0), (bore, 2.0)])
}

fn cup() -> Solid {
    turned(&[
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 2.0),
        (0.55, 2.0),
        (0.55, 0.3),
        (0.0, 0.3),
    ])
}

fn cone_pipe() -> Solid {
    turned(&[(0.75, 0.0), (1.2, 0.0), (0.9, 2.0), (0.45, 2.0)])
}

fn rod() -> Solid {
    turned(&[(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)])
}

/// The prism of `outline` (across, up; with its bulges) through the axis at
/// azimuth `degrees`, from 2 before it to 2 past it.
fn through(degrees: f64, outline: &[([f64; 2], f64)]) -> Solid {
    let (s, c) = degrees.to_radians().sin_cos();
    let along = Vec3::new(c, 0.0, -s);
    let up = Vec3::new(0.0, 1.0, 0.0);
    let across = up.cross(along);
    let sketch = sketch_from_axes(Point3::origin() - along * 2.0, across, up, tol());
    let outline = outline
        .iter()
        .map(|&([x, y], bulge)| (Point2::new(x, y), bulge))
        .collect();
    at_rest(
        &extruded(sketch, vec![bulge_loop(outline)], 4.0, tol()),
        tol(),
    )
}

/// A slot across `x` and up `y`.
fn slot(degrees: f64, x: [f64; 2], y: [f64; 2]) -> Solid {
    let corners = [[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]];
    through(degrees, &corners.map(|p| (p, 0.0)))
}

/// A round pin at mid height. Its two arcs meet level with its middle, so
/// a wall's seam through the middle runs between them.
fn pin(degrees: f64, radius: f64) -> Solid {
    through(degrees, &[([-radius, 1.0], 1.0), ([radius, 1.0], 1.0)])
}

/// The volume of `a op b`, a sound body.
fn volume(what: &str, op: BooleanOp, a: &Solid, b: &Solid) -> f64 {
    let made = topo::boolean_op_with(op, a, b, topo::SweepStrategy::Realized, tol());
    let body = match made {
        Ok(BooleanResult::Body(out)) => out.body,
        Ok(BooleanResult::Empty) => panic!("{what}: empty"),
        Err(refused) => panic!("{what}: {refused}"),
    };
    let found = topo::validate_geometric(&body, tol());
    assert!(found.is_ok(), "{what}: {found:?}");
    topo::test_support::pinned_volume(what, &body, tol()).volume
}

/// `wall` less `tool` has one volume with the seam in either opening and
/// clear of both.
fn alike(what: &str, wall: &Solid, tool: impl Fn(f64) -> Solid, seams: &[f64]) {
    let clear = volume(what, BooleanOp::Subtract, wall, &tool(90.0));
    for &seam in seams {
        let what = format!("{what}, the seam {seam} degrees off");
        let got = volume(&what, BooleanOp::Subtract, wall, &tool(seam));
        assert!((got - clear).abs() < 1e-6, "{what}: {got} against {clear}");
    }
}

/// The slot of the tracker's row, off the middle and off mid height.
fn row_slot(degrees: f64) -> Solid {
    slot(degrees, [-0.2, 0.15], [0.7, 1.3])
}

const IN_AN_OPENING: [f64; 5] = [0.0, 1.0, 4.0, -3.0, 180.0];

/// *Breaks if* a wall's other opening is placed by a point outside the new
/// piece: none is.
#[test]
fn a_pipe_is_slotted_alike_wherever_its_seam_stands() {
    alike("a pipe", &pipe(0.55), row_slot, &IN_AN_OPENING);
}

#[test]
fn a_thick_and_a_thin_pipe_are_slotted_alike() {
    for bore in [0.05, 0.3, 0.95] {
        alike(&format!("bore {bore}"), &pipe(bore), row_slot, &[0.0, 4.0]);
    }
}

#[test]
fn a_cup_is_slotted_alike_wherever_its_seam_stands() {
    alike("a cup", &cup(), row_slot, &[0.0, 4.0, 180.0]);
}

#[test]
fn a_rod_is_slotted_alike_wherever_its_seam_stands() {
    alike("a rod", &rod(), row_slot, &IN_AN_OPENING);
}

/// Round pins, whose arcs on the wall are splines.
#[test]
fn a_pipe_is_cross_drilled_alike_wherever_its_seam_stands() {
    for radius in [0.05, 0.2, 0.3] {
        let what = format!("a pin of {radius}");
        alike(&what, &pipe(0.55), |at| pin(at, radius), &[0.0, 180.0]);
    }
}

#[test]
fn a_cup_a_cone_and_a_rod_are_cross_drilled_alike() {
    for (what, wall) in [("a cup", cup()), ("a cone", cone_pipe()), ("a rod", rod())] {
        alike(what, &wall, |at| pin(at, 0.2), &[0.0, 4.0, 180.0]);
    }
}

/// The union, in both orders, and the intersection add up with the cut.
#[test]
fn a_beam_through_a_pipe_unites_and_meets_it_wherever_its_seam_stands() {
    let wall = pipe(0.55);
    for seam in [0.0, 4.0, 180.0] {
        let beam = row_slot(seam);
        let ask = |op, a, b| volume(&format!("{op:?} at {seam}"), op, a, b);
        let own = |b| topo::test_support::pinned_volume("an operand", b, tol()).volume;
        let shared = ask(BooleanOp::Intersect, &wall, &beam);
        let united = ask(BooleanOp::Union, &wall, &beam);
        let turned = ask(BooleanOp::Union, &beam, &wall);
        assert!((united - turned).abs() < 1e-6, "{united} against {turned}");
        let sum = own(&wall) + own(&beam) - shared;
        assert!((united - sum).abs() < 1e-6, "{united} against {sum}");
    }
}
