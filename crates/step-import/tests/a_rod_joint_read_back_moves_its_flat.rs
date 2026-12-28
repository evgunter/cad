//! **A joint of two rods whose flat has moved reads back from STEP**, and its
//! flat moves again. A moved arc is stored on its whole loop, which the writer
//! states over the arc alone, and the reader makes its own records of it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::test_support::rod_joint::{RodJoint, cut_flat, push_flat};
use topo::AtRestBody;

use crate::common;

fn read_back(body: &AtRestBody<f64>, what: &str, tol: Tol) -> AtRestBody<f64> {
    let text = step_string(body, &StepOptions::default(), tol)
        .unwrap_or_else(|e| panic!("{what}: export: {e:?}"));
    match import_step(&text, &common::own_import_options(), tol) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(other) => panic!("{what}: imported as no solid: {other:?}"),
        Err(e) => panic!("{what}: import: {}", e.render()),
    }
}

fn holds(body: &AtRestBody<f64>, want: f64, what: &str, tol: Tol) {
    let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body measures")
        .enclosure;
    assert!(
        (got.volume - want).abs() <= got.volume_pad + 1e-7 * want,
        "{what}: {} ± {} against {want}",
        got.volume,
        got.volume_pad
    );
}

#[test]
fn a_moved_flat_reads_back_and_moves_again() {
    let tol = Tol::witness();
    let joint = RodJoint {
        radius: 0.5,
        tilt: 0.0,
        lift: 0.0,
    };
    let whole = joint.whole(tol).expect("the rods join");
    let body = cut_flat(&whole, 0.1, tol).expect("the joint is cut");
    for d in [0.2, -0.2] {
        let moved = push_flat(&body, 0.1, d, tol).unwrap_or_else(|e| panic!("by {d}: {e:?}"));
        let back = read_back(&moved, &format!("by {d}"), tol);
        holds(&back, joint.volume_under(0.1 + d), "read back", tol);
        for again in [0.05, -0.05] {
            let what = format!("by {d}, read back, by {again}");
            let got =
                push_flat(&back, 0.1 + d, again, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            holds(&got, joint.volume_under(0.1 + d + again), &what, tol);
        }
    }
}
