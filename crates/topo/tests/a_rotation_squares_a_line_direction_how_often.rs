//! **How often an ordinary rotation squares a line's unit direction** at
//! `f64` ([`geom_core::UnitVec3::through_isometry`]): the measurement
//! behind `topo::transform`'s stretched-line lane. An enumeration of
//! rotations (axes on a sphere grid, angles in whole degrees) applied to
//! unit directions on a sphere grid; it prints the share whose stretch
//! is not exactly one; then chains of the same rotation applied again
//! and again (a body moved step by step), and the step at which each
//! chain first squares. Evidence, not a gate:
//! `cargo nextest run -p topo --test all --run-ignored only -E 'test(a_rotation_squares)' --no-capture`

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, RigidMotion, Tol, UnitVec3, Vec3};

fn sphere(n: u32) -> Vec<UnitVec3<f64>> {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut out = Vec::new();
    for i in 0..n {
        let theta = std::f64::consts::PI * (f64::from(i) + 0.5) / f64::from(n);
        for j in 0..2 * n {
            let phi = std::f64::consts::PI * f64::from(j) / f64::from(n);
            let v = Vec3::new(
                theta.sin() * phi.cos(),
                theta.sin() * phi.sin(),
                theta.cos(),
            );
            out.push(UnitVec3::new(v, geom_core::test_support::StandIn::Reading, band).unwrap());
        }
    }
    out
}

#[test]
#[ignore = "a measurement; see the module docs for its run command"]
fn a_rotation_squares_a_line_direction_how_often() {
    let axes = sphere(6);
    let dirs = sphere(12);
    let band = Band::linear(Tol::witness()).unwrap();
    let canon = [
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    ]
    .map(|v| UnitVec3::new(v, geom_core::test_support::StandIn::Reading, band).unwrap());
    let (mut total, mut squared) = (0u64, 0u64);
    let (mut canon_total, mut canon_squared) = (0u64, 0u64);
    let mut motions_squaring_some = 0u64;
    let mut motions = 0u64;
    for axis in axes.iter().chain(canon.iter()) {
        for deg in 1..360 {
            let angle = f64::from(deg).to_radians();
            let linear = RigidMotion::rotation(*axis, angle)
                .unwrap()
                .to_affine()
                .linear;
            motions += 1;
            let mut any = false;
            for d in &dirs {
                let (_, k) = d.through_isometry(linear);
                total += 1;
                if k != 1.0 {
                    squared += 1;
                    any = true;
                }
            }
            // The coordinate axes as line directions: a user's axis-aligned edge.
            for d in &canon {
                let (_, k) = d.through_isometry(linear);
                canon_total += 1;
                if k != 1.0 {
                    canon_squared += 1;
                    any = true;
                }
            }
            motions_squaring_some += u64::from(any);
        }
    }
    let share = |a: u64, b: u64| 100.0 * a as f64 / b as f64;
    println!(
        "grid directions: {squared}/{total} squared ({:.3}%); axis directions: \
         {canon_squared}/{canon_total} ({:.3}%); motions squaring at least one: \
         {motions_squaring_some}/{motions} ({:.2}%)",
        share(squared, total),
        share(canon_squared, canon_total),
        share(motions_squaring_some, motions),
    );
}

#[test]
#[ignore = "a measurement; see the module docs for its run command"]
fn a_chain_of_rotations_squares_a_line_direction_after_how_many_steps() {
    let axes = sphere(3);
    let dirs = sphere(4);
    const STEPS: usize = 2000;
    let mut firsts: Vec<usize> = Vec::new();
    let mut never = 0u64;
    for axis in &axes {
        for deg in [1, 7, 30, 45, 90, 113] {
            let linear = RigidMotion::rotation(*axis, f64::from(deg).to_radians())
                .unwrap()
                .to_affine()
                .linear;
            for d0 in &dirs {
                let mut d = *d0;
                let mut first = None;
                for step in 1..=STEPS {
                    let (next, k) = d.through_isometry(linear);
                    d = next;
                    if k != 1.0 {
                        first = Some(step);
                        break;
                    }
                }
                match first {
                    Some(s) => firsts.push(s),
                    None => never += 1,
                }
            }
        }
    }
    firsts.sort_unstable();
    let q = |f: f64| {
        firsts
            .get(((firsts.len() as f64 - 1.0) * f) as usize)
            .copied()
    };
    println!(
        "chains squared within {STEPS} steps: {}/{}; first squaring step min {:?}, \
         median {:?}, p90 {:?}",
        firsts.len(),
        firsts.len() as u64 + never,
        q(0.0),
        q(0.5),
        q(0.9),
    );
}
