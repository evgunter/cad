//! **A turned body whose outline is of lines and arcs shells when it is read
//! back from STEP** as it is drawn: where its pieces run smoothly into each
//! other, and where two arcs meet at an angle.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_export::{StepOptions, step_string};
use step_import::{StepImport, import_step};
use sweep::test_support::turned_outline::{
    Outline, against_a_side, arc_into_arc, lens, shells_as_drawn,
};

use crate::common;

/// Each outline, turned, written, read back and shelled.
fn shell_read_back(outlines: impl IntoIterator<Item = Outline>) {
    let tol = Tol::witness();
    for outline in outlines {
        let body = outline.turned(None, tol);
        let text = step_string(&body, &StepOptions::default(), tol)
            .unwrap_or_else(|e| panic!("{outline:?}: export: {e:?}"));
        let back = match import_step(&text, &common::own_import_options(), tol) {
            Ok(StepImport::Solid { body, .. }) => body,
            Ok(other) => panic!("{outline:?}: imported as no solid: {other:?}"),
            Err(e) => panic!("{outline:?}: import: {}", e.render()),
        };
        // The import may move a corner by as much as `ε`.
        let eps = tol.eps();
        let within = (1e-10 + 30.0 * eps, 1e-10 + 3.0 * eps);
        shells_as_drawn(&back, &outline, None, within, tol);
    }
}

#[test]
fn a_smooth_joint_read_back_shells() {
    shell_read_back(against_a_side(0.0, 90.0).into_iter().step_by(4));
    shell_read_back(arc_into_arc(0.0).into_iter().step_by(4));
}

#[test]
fn two_arcs_that_meet_at_an_angle_shell_when_read_back() {
    shell_read_back([lens([1.0, 0.0], 0.9, 0.5), lens([1.0, 0.0], 1.3, -0.4)]);
    shell_read_back(arc_into_arc(0.2).into_iter().step_by(5));
    shell_read_back(arc_into_arc(-0.2).into_iter().step_by(5));
}
