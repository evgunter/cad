//! **A wall that turns back beside itself is glued however it stands.** The
//! glue asks whether the wall's surface crosses itself (`topo`'s `one_sheet`),
//! and the answer is the surface's own: a leg cut off goes back on in every
//! pose.
//!
//! `fork.step` is a block 2 by 1 by 3 with a slot up its middle. The slot's wall
//! is one spline: up one side, over, and down the other, 0.5 apart. The rest of
//! its faces are flat. A script printed it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{RigidMotion, Tol, UnitVec3, Vec3};
use step_import::{StepImport, import_step};
use sweep::test_support::{brick, finished};
use topo::{AtRestBody, BooleanError, BooleanResult};

use crate::common;

type Solid = AtRestBody<f64>;

/// The block less the slot, by exact arithmetic on the printed control points:
/// 23/24 of slot.
const WHOLE: f64 = 6.0 - 23.0 / 24.0;
/// The foot cut off: 0.75 by 1 by 0.7, for the wall is straight there.
const FOOT: f64 = 0.525;

fn tol() -> Tol {
    Tol::witness()
}

fn turned(body: &Solid, (x, y, z): (f64, f64, f64), angle: f64) -> Solid {
    let axis = UnitVec3::along(Vec3::new(x, y, z));
    let by = RigidMotion::rotation(axis, angle).unwrap();
    (body.clone())
        .moved_by(&topo::Isometry::Proper(by), tol())
        .unwrap()
}

/// The body built, of volume `want`.
fn holds(what: &str, got: Result<BooleanResult<f64>, BooleanError>, want: f64) -> Solid {
    let body = match got {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("{what}: {other:?}"),
    };
    let v = topo::test_support::pinned_volume(what, &body, tol());
    assert!(v.volume_pad < 1e-4, "{what}: read to {:e}", v.volume_pad);
    assert!(
        (v.volume - want).abs() <= v.volume_pad + 1e-9,
        "{what}: volume {} against {want}",
        v.volume
    );
    body
}

/// A foot is cut off and put back, in both orders. The two have nothing in
/// common, and one less the other is itself.
fn goes_back(what: &str, fork: &Solid, tool: &Solid) {
    let rest = holds(what, topo::subtract(fork, tool, tol()), WHOLE - FOOT);
    let foot = holds(what, topo::intersect(fork, tool, tol()), FOOT);
    for (order, a, b, less) in [
        ("rest first", &rest, &foot, WHOLE - FOOT),
        ("foot first", &foot, &rest, FOOT),
    ] {
        let what = format!("{what}, {order}");
        holds(&what, topo::union(a, b, tol()), WHOLE);
        holds(&what, topo::subtract(a, b, tol()), less);
        let common = topo::intersect(a, b, tol());
        assert!(
            matches!(common, Ok(BooleanResult::Empty)),
            "{what}: {common:?}"
        );
    }
}

fn parts() -> [Solid; 2] {
    let text = include_str!("fixtures/turned-back/fork.step");
    let fork = match import_step(text, &common::own_import_options(), tol()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("one solid"),
        Err(e) => panic!("{}", e.render()),
    };
    let tool = brick::<f64>((0.0, 9.0), (-9.0, 9.0), (-1.0, 0.7), tol());
    [fork, finished("the tool", tool, tol())]
}

#[test]
fn a_foot_cut_off_goes_back_as_drawn() {
    let [fork, tool] = parts();
    goes_back("as drawn", &fork, &tool);
}

#[test]
fn a_foot_cut_off_goes_back_turned() {
    let [fork, tool] = parts().map(|body| turned(&body, (2.0, 3.0, 6.0), 0.7));
    goes_back("turned", &fork, &tool);
}
