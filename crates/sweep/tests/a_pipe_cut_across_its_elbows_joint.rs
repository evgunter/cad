//! **A pipe cut across its elbow's joint is embedded whole.** An elbow of a ring
//! torus runs on into a straight leg of the same radius, and a plane along the
//! torus's axis cuts both, across the circle where they join. The circle is a
//! meridian of the torus and borders no plane, so the torus's face has a corner of
//! that meridian and the plane's spiric, shared with the cylinder by the one and
//! with the cut's own plane by the other.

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

/// The elbow, `1.5` rad of the donut from the plane `z = 0`, and a leg a metre
/// long up `z` from its end there, joined.
fn pipe(tol: Tol) -> AtRestBody<f64> {
    let elbow = revolve(
        &validated(vec![donut_profile()]),
        axis_y(),
        Revolution::Partial(1.5),
        tol,
    )
    .expect("the elbow revolves")
    .body
    .into_body();
    let outline = [(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (0.0, 1.0)];
    let outline = outline.map(|(r, y)| (Point2::new(r, y), 0.0)).to_vec();
    let leg = revolved_about_y(outline, Revolution::Full, tol);
    let quarter = core::f64::consts::FRAC_PI_2;
    let up = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), quarter);
    let up = Affine3::from_parts(up.linear, Vec3::new(2.0, 0.0, 0.0));
    let leg = placed(leg, &up, tol);
    let elbow = finished("the elbow", elbow, tol);
    let joined = topo::union(&elbow, &leg, tol).expect("the pipe joins");
    let joined = joined.body().expect("a body").body.clone();
    finished("the pipe", joined, tol)
}

fn placed(b: Body<f64>, by: &Affine3<f64>, tol: Tol) -> AtRestBody<f64> {
    let by = geom_core::test_support::rigid(by, tol);
    let b = finished("before the move", b, tol);
    finished("moved", topo::transform_rigid(&b, &by).expect("moves"), tol)
}

/// The pipe less a block, and what of it the block holds, every part of each
/// embedded, asked as the at-rest gate asks a solid (depth 40, 65,536 pairs). The
/// block's near side is the plane `off` from the donut's axis that crosses the
/// joint's circle at `x = 2.1`, leaning either way; the pipe and the block are
/// both moved by `by`.
fn cut_across_the_joint(off: f64, by: Option<Affine3<f64>>) {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("the run's band");
    let by = by.unwrap_or_else(Affine3::identity);
    let pipe = placed(pipe(tol).into_body(), &by, tol);
    for lean in [1.0, -1.0] {
        let lean = lean * (off / 2.1).acos();
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), lean);
        let block = brick::<f64>((off, 4.0), (-2.0, 2.0), (-5.0, 5.0), tol);
        let block = placed(placed(block, &turn, tol).into_body(), &by, tol);
        let built = [
            ("less", topo::subtract(&pipe, &block, tol)),
            ("within", topo::intersect(&pipe, &block, tol)),
        ];
        for (op, built) in built {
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
                "the pipe {op} a block {off} off the axis, leaning {lean}: {verdict:?}"
            );
        }
    }
}

/// Red, `Uncertified` on the departure arm, where a torus's meridian beside a
/// spiric is read from neither edge.
#[test]
fn a_pipe_cut_across_its_elbows_joint_is_embedded() {
    cut_across_the_joint(1.2, None);
}

/// [`a_pipe_cut_across_its_elbows_joint_is_embedded`], the cut nearer the axis
/// and the pipe along none of the world's axes.
#[test]
fn a_turned_pipe_cut_across_its_elbows_joint_is_embedded() {
    let axis = Vec3::new(0.4, -0.7, 0.6).normalize();
    let turn = Affine3::rotation_about_axis(Point3::origin(), axis, 1.1);
    let by = Vec3::new(0.3, -1.2, 0.7);
    cut_across_the_joint(0.7, Some(Affine3::from_parts(turn.linear, by)));
}
