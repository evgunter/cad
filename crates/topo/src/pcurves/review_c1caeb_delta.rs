//! Review probes (PR 8362 delta, `embed/joint-lift-review-c1caeb-delta`).
#![allow(clippy::unwrap_used, clippy::panic)]

use super::{JointKind, Lift};
use geom_core::{Band, Tol};

fn kinds<T: geom_core::Decide>(j: &super::LiftJoints<T>) -> Vec<JointKind> {
    j.as_slice().iter().map(|j| j.kind).collect()
}

/// Two lifts of equal length on different loops: one's joints handed to
/// the other pass the length check, and `runs` reads the other's kinds.
#[test]
fn q1_another_loops_joints_of_equal_length() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (body, cap, _) = super::pole_slit_tests::slit_cap_below(0.0).unwrap();
    let patch = super::pole_slit_tests::cylinder_patch_below(0.0).unwrap();
    let mut lifts = Vec::new();
    for (b, name) in [(&body, "cap body"), (&patch, "patch")] {
        for (f, _) in b.faces() {
            for (lk, _, _) in b.face(f).unwrap().loops() {
                if let Ok(l) = Lift::read(b, lk) {
                    let j = l.joints(b, band).unwrap();
                    println!("q1: {name} {f:?} n={} kinds {:?} runs {:?}", l.rows().len(), kinds(&j),
                        l.runs(&j).map(|r| r.iter().map(|r| r.members.len()).collect::<Vec<_>>()));
                    lifts.push((name, l, j));
                }
            }
        }
    }
    let _ = cap;
    for (an, a, aj) in &lifts {
        for (bn, b, bj) in &lifts {
            if a.rows().len() == b.rows().len() && kinds(aj) != kinds(bj) {
                let theirs = a.runs(bj).map(|r| r.iter().map(|r| r.members.len()).collect::<Vec<_>>());
                let own = a.runs(aj).map(|r| r.iter().map(|r| r.members.len()).collect::<Vec<_>>());
                println!("q1: {an} lift with {bn}'s joints: runs {theirs:?} (own {own:?})");
            }
        }
    }
}

/// One lift read at two bands: its joints at a coarse band handed back.
#[test]
fn q2_one_lift_at_two_bands() {
    let (body, cap, _) = super::pole_slit_tests::slit_cap_below(0.0).unwrap();
    let outer = body.proven_face(cap).outer().0;
    let lift = Lift::read(&body, outer).unwrap();
    for eps in [1e-9, 1e-6, 1e-3, 1e-2, 1e-1] {
        let band = Band::linear_at(Tol::witness(), eps).unwrap();
        println!("q2: eps {eps:e}: {:?}", lift.joints(&body, band).map(|j| kinds(&j)));
    }
}
