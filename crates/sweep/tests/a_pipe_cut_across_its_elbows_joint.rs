//! **A pipe cut across its elbow's joint is embedded whole.** An elbow of a ring
//! torus runs on into a straight leg of the same radius, and a plane along the
//! torus's axis cuts both, across the circle where they join. The circle is a
//! meridian of the torus and borders no plane, so the torus's face has a corner of
//! that meridian and the plane's spiric, shared with the next length of pipe by the
//! one and with the cut's own plane by the other.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/topo/src/clearance.rs",
    "crates/topo/src/clearance/",
    "crates/topo/src/injective.rs",
    "crates/sweep/tests/revolve_common/",
];

use crate::revolve_common::{axis_y, donut_profile, validated};

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, revolved_about_y};
use sweep::{Revolution, revolve};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::test_support::finished;
use topo::{AtRestBody, Body};

/// `1.5` rad of the donut from the plane `z = 0`, below it.
fn elbow(tol: Tol) -> Body<f64> {
    revolve(
        &validated(vec![donut_profile()]),
        axis_y(),
        Revolution::Partial(1.5),
        tol,
    )
    .expect("the elbow revolves")
    .body
    .into_body()
}

/// The elbow and what runs on from its end at `z = 0`, joined.
fn run_on(next: &AtRestBody<f64>, tol: Tol) -> AtRestBody<f64> {
    let elbow = finished("the elbow", elbow(tol), tol);
    let joined = topo::union(&elbow, next, tol).expect("the pipe joins");
    let joined = joined.body().expect("a body").body.clone();
    finished("the pipe", joined, tol)
}

/// The elbow and a leg a metre long up `z`.
fn pipe(tol: Tol) -> AtRestBody<f64> {
    let outline = [(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (0.0, 1.0)];
    let outline = outline.map(|(r, y)| (Point2::new(r, y), 0.0)).to_vec();
    let leg = revolved_about_y(outline, Revolution::Full, tol);
    let quarter = core::f64::consts::FRAC_PI_2;
    let up = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), quarter);
    let up = Affine3::from_parts(up.linear, Vec3::new(2.0, 0.0, 0.0));
    run_on(&placed(leg, &up, tol), tol)
}

/// The elbow and another the other way: an S of two tori, about axes `4` apart,
/// whose one shared circle is a meridian of both.
fn s_bend(tol: Tol) -> AtRestBody<f64> {
    let half = core::f64::consts::PI;
    let over = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), half);
    let over = Affine3::from_parts(over.linear, Vec3::new(4.0, 0.0, 0.0));
    run_on(&placed(elbow(tol), &over, tol), tol)
}

fn placed(b: Body<f64>, by: &Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let by = geom_core::test_support::rigid(by, tol);
    let b = finished("before the move", b, tol);
    finished("moved", topo::transform_rigid(&b, &by).expect("moves"), tol)
}

/// `pipe` less a block (`less`), or what of it the block holds, every part of it
/// embedded, asked as the at-rest gate asks a solid (depth 40, 65,536 pairs). The
/// block's near side is the plane that crosses the joint's circle at `x = at`,
/// leaning `lean` rad off the torus's radius there; the pipe and the block are both
/// moved by `by`.
fn is_embedded_cut(
    pipe: AtRestBody<f64>,
    (at, lean, less): (f64, f64, bool),
    by: &Affine3<f64>,
    tol: Tol,
) {
    let band = Band::linear(tol).expect("the run's band");
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), lean);
    let turn = Affine3::from_parts(turn.linear, Vec3::new(at, 0.0, 0.0));
    let block = brick::<f64>((0.0, 4.0), (-2.0, 2.0), (-6.0, 6.0), tol);
    let block = placed(placed(block, &turn, tol).into_body(), by, tol);
    let pipe = placed(pipe.into_body(), by, tol);
    let built = if less {
        topo::subtract(&pipe, &block, tol)
    } else {
        topo::intersect(&pipe, &block, tol)
    };
    if test_utils::kernel_limit::at_row(tol.eps(), &[1e-6])
        && let Err(e) = &built
        && format!("{e:?}").contains("CurvedCarrier")
    {
        test_utils::vacuity::stood_down(
            "a cut the op refuses to place at ε 1e-6",
            "that the cut pipe is embedded: a point of it is in the band of the torus \
             there, and the row is read at ε 1e-9 and at the least",
        );
        return;
    }
    let built = built.expect("the op builds");
    let b = &built.body().expect("a body").body;
    let faces = b.faces().map(|(f, _)| f).collect();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let verdict = embedded(&b.geometric(), faces, band, budgets).verdict;
    assert!(
        matches!(verdict, Embedding::Embedded),
        "cut at {at}, leaning {lean}, less {less}: {verdict:?}"
    );
}

/// Turned off the world's axes and moved.
fn moved() -> Affine3<f64> {
    let axis = Vec3::new(0.4, -0.7, 0.6).normalize();
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, 1.1);
    Affine3::from_parts(turn.linear, Vec3::new(0.3, -1.2, 0.7))
}

/// How far a plane `off` from the donut's axis leans where it crosses the joint
/// at `x = 2.1`.
fn leans(off: f64) -> f64 {
    (off / 2.1).acos()
}

/// The torus's corner is shared with a cylinder by the meridian and with the cut
/// by the spiric. Red, `Uncertified` on the departure arm, where a spiric shared
/// beside a meridian is read by nothing.
#[test]
fn a_pipe_cut_across_its_elbows_joint_is_embedded() {
    let tol = Tol::witness();
    for lean in [leans(1.2), -leans(1.2)] {
        for less in [true, false] {
            is_embedded_cut(pipe(tol), (2.1, lean, less), &Affine3::identity(), tol);
        }
    }
}

/// [`a_pipe_cut_across_its_elbows_joint_is_embedded`], the cut nearer the axis
/// and the pipe along none of the world's axes.
#[test]
fn a_turned_pipe_cut_across_its_elbows_joint_is_embedded() {
    let tol = Tol::witness();
    for lean in [leans(0.7), -leans(0.7)] {
        for less in [true, false] {
            is_embedded_cut(pipe(tol), (2.1, lean, less), &moved(), tol);
        }
    }
}

/// **An S-bend cut across its joint, two torus faces that share the meridian**,
/// each with a spiric beside it. Red, `Uncertified` on the departure arm at once,
/// where a meridian shared beside a spiric is read by nothing: neither face of
/// that pair is a plane or a cylinder that another arm signs.
#[test]
fn an_s_bend_cut_across_its_joint_is_embedded() {
    let tol = Tol::witness();
    is_embedded_cut(s_bend(tol), (2.1, 1.0, true), &Affine3::identity(), tol);
    is_embedded_cut(s_bend(tol), (1.75, -1.3, false), &Affine3::identity(), tol);
    is_embedded_cut(s_bend(tol), (2.35, 1.3, true), &moved(), tol);
}
