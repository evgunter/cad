//! Reviewer probes, delta read (PR 7723 at `9a9b8bf20f`): the handedness
//! guard `finish::reads_proper` and what passes it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use geom_core::{Interval, Real, RigidMotion, Tol, UnitVec3, Vec3};
use topo::{AtRestPolicy, Body, Built};

fn fin<T: AtRestPolicy + geom_core::Decide>(x0: f64) -> T::Finished {
    let body: Body<T> =
        common::brick::<T>((x0, x0 + 0.01), (-0.005, 0.005), (0.0, 0.01), Tol::witness());
    topo::finish(Built::of(body), Tol::witness()).expect("the brick finishes")
}

/// The guard's own reading, restated: `(u × v) · w`'s bracket.
fn triple<T: geom_core::Decide>(m: &RigidMotion<T>) -> Option<(f64, f64)> {
    m.u().get().cross(m.v().get()).dot(m.w().get()).structure_bracket()
}

/// Whether a `⊔` of two bricks, the second at `motion`, carries.
fn carries<T: AtRestPolicy + geom_core::Decide>(motion: RigidMotion<T>) -> Result<bool, String> {
    let tol = Tol::witness();
    let (a, b) = (fin::<T>(-0.02), fin::<T>(0.03));
    let mut assembled = topo::Assembled::<T>::new();
    assembled.graft_finished(&a, None, tol).map_err(|e| format!("{e:?}"))?;
    assembled
        .graft_finished(&b, Some(motion), tol)
        .map_err(|e| format!("{:.200}", format!("{e:?}")))?;
    Ok(assembled.carries_its_arrivals())
}

/// **Boxes of rotations at plain `Interval`**: the bracket the guard
/// reads and whether the `⊔` carries, as the box widens. The body's claim
/// is "+1 for every minted frame, including a box of rotations within its
/// rounding".
#[test]
fn r3_the_guard_over_boxes_of_rotations() {
    for (lo, hi) in [
        (-0.03, 0.03),
        (-0.3, 0.3),
        (-0.6, 0.6),
        (-0.8, 0.8),
        (-1.0, 1.0),
        (0.2, 1.4),
        (1.0, 1.1),
        (3.0, 3.3),
    ] {
        let turn = RigidMotion::<Interval>::rotation(UnitVec3::exact_z(), Interval::from_bounds(lo, hi)).unwrap();
        eprintln!("R3 z-turn [{lo}, {hi}] rad: bracket {:?}, carries {:?}", triple(&turn), carries::<Interval>(turn));
    }
    // A chain of joints: four boxed turns composed, about two axes.
    let joint = |axis: UnitVec3<Interval>, h: f64| RigidMotion::<Interval>::rotation(axis, Interval::from_bounds(-h, h)).unwrap();
    for h in [0.03, 0.1, 0.2, 0.3] {
        let chain = joint(UnitVec3::exact_z(), h)
            .compose(joint(UnitVec3::exact_x(), h)).unwrap()
            .compose(joint(UnitVec3::exact_z(), h)).unwrap()
            .compose(joint(UnitVec3::exact_x(), h)).unwrap();
        eprintln!("R3 four joints of ±{h} rad: bracket {:?}, carries {:?}", triple(&chain), carries::<Interval>(chain));
    }
}

/// **Maps that are no rigid motion and pass the guard**: `map_scalar`
/// scales every entry alike, so a scaled frame has `(u × v) · w = s³`.
#[test]
fn r3_non_rigid_maps_the_guard_reads_as_proper() {
    let tol = Tol::witness();
    for s in [1.0 + 1.0e-6, 1.0 + 1.0e-3, 2.0, 0.9] {
        let lift = RigidMotion::<f64>::translation(Vec3::new(0.0, 0.0, 0.5)).unwrap();
        let scaled = lift.map_scalar(|x| x * s);
        let (a, b) = (fin::<f64>(-0.02), fin::<f64>(0.03));
        let mut assembled = topo::Assembled::<f64>::new();
        assembled.graft_finished(&a, None, tol).unwrap();
        let grafted = assembled.graft_finished(&b, Some(scaled), tol).map(|_| ());
        let carries = assembled.carries_its_arrivals();
        let gate = topo::finish_assembled(assembled, tol);
        let outcome = match gate {
            Err(e) => format!("the gate refuses: {:.160}", format!("{e:?}")),
            Ok(c) => {
                let derived = topo::finish(Built::of(c.body.into_body()), tol).map(|_| ());
                format!("the gate FINISHES; the same graft finished from values: {:.200}", format!("{derived:?}"))
            }
        };
        eprintln!("R3 scale {s}: bracket {:?}, graft {:.80}, carries {carries}; {outcome}", triple(&scaled), format!("{grafted:?}"));
    }
    let _ = f64::from_f64(0.0);
}
