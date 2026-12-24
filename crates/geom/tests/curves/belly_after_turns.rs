//! **A conic's belly across a plane, both turned several times**
//! ([`geom::Conic::belly_along`]).
//!
//! A quarter turn's matrix holds `cos(π/2)` as it rounds, 6e-17, so a
//! frame turned several times stores entries of its powers: 1e-49 after
//! four. The entry says nothing of the frame's direction, and the exact
//! products of three such columns run under the least `f64`.

#![allow(clippy::expect_used)]

use geom::{Conic, Frame};
use geom_core::test_support::stored_belly;
use geom_core::{Point3, RigidMotion, Size, StoredHarmonic, UnitVec3, Vec3};

const AXES: [[f64; 3]; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

fn vector([x, y, z]: [f64; 3]) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

/// The quarter turns about each axis, both ways.
fn quarter_turns() -> Vec<RigidMotion<f64>> {
    let quarter = core::f64::consts::FRAC_PI_2;
    AXES.iter()
        .flat_map(|&a| {
            [quarter, -quarter]
                .map(|t| RigidMotion::rotation(UnitVec3::squared(vector(a)), t).expect("a turn"))
        })
        .collect()
}

/// The bellies of a unit circle across three planes, all carried by
/// `turns` in order, each read against its exact value.
fn read_after(turns: &[&RigidMotion<f64>]) {
    let moved = |f: Frame<f64>| turns.iter().fold(f, |f, m| f.moved(m));
    let circle = geom::Circle::new(
        moved(Frame::new(
            Point3::new(0.1, 0.2, 0.3),
            vector(AXES[2]),
            vector(AXES[0]),
        )),
        Size::fixture(1.0),
    );
    let frame = circle.frame();
    let three = |x: f64, y: f64, z: f64| [x, y, z];
    let (c, w, u) = (frame.origin(), frame.axis(), frame.u_ref());
    let stored = StoredHarmonic {
        at: three(c.x, c.y, c.z),
        axis: three(w.x, w.y, w.z),
        u_ref: three(u.x, u.y, u.z),
        semi: (1.0, 1.0),
        phase: (0.0, 0.0),
    };
    for i in 0..3 {
        let plane = moved(Frame::new(
            Point3::new(0.4, -0.2, 0.7),
            vector(AXES[i]),
            vector(AXES[(i + 1) % 3]),
        ));
        let (o, n) = (plane.origin(), plane.axis());
        let got = circle.belly_along(o, n);
        let slack = 8.0 * (f64::EPSILON / 2.0) * got.abs();
        assert!(
            stored_belly::within(
                stored,
                three(o.x, o.y, o.z),
                three(n.x, n.y, n.z),
                (got - slack, got + slack)
            ),
            "{} turns, plane {i}: {got:e} for {stored:?}, normal {n:?}",
            turns.len()
        );
    }
}

/// **A belly is read to its digits after any four quarter turns**: every
/// sequence of up to four, about any axes. Red where a reading whose
/// exact products run under the least subnormal is poison, which three
/// such columns reach at four turns.
#[test]
fn a_belly_is_read_after_any_four_quarter_turns() {
    let turns = quarter_turns();
    for k in 0..=4u32 {
        for code in 0..turns.len().pow(k) {
            let picked: Vec<_> = (0..k)
                .map(|j| &turns[code / turns.len().pow(j) % turns.len()])
                .collect();
            read_after(&picked);
        }
    }
}

/// **And after many**: 200 drawn sequences of 5 to 40 quarter turns.
#[test]
fn a_belly_is_read_after_many_quarter_turns() {
    let turns = quarter_turns();
    let mut rng = test_utils::fuzz::pinned_sweep("quarter turns before a belly", 0x7475_726e);
    for _ in 0..test_utils::fuzz::scaled(200) {
        let picked: Vec<_> = (0..5 + rng.below(36))
            .map(|_| &turns[rng.below(turns.len())])
            .collect();
        read_after(&picked);
    }
}
