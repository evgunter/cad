//! Reviewer probe, round 2 (PR 7723 at `fd79522365`): whether the
//! verdict a box-scalar taker carries for a MOVED `⊔` leaf is the moved
//! one. A carried certificate's reference points move with its body
//! (`KeptSign::moved`); a replay's move clones what it holds of its
//! assembly as it is.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::{Bounds, Interval, RigidMotion, Tol, Vec3};

use crate::test_support_fixtures::brick;
use crate::{AtRestPolicy, Built, LeafBody};

#[test]
fn r2_a_moved_gather_leafs_carried_certificate_is_not_moved() {
    let tol = Tol::witness();
    let fin = |x0: f64| {
        crate::finish(
            Built::of(brick::<Interval>((x0, x0 + 0.01), (-0.005, 0.005), (0.0, 0.01), tol)),
            tol,
        )
        .expect("finishes")
    };
    let (a, b) = (fin(-0.02), fin(0.03));
    let mut assembled = crate::Assembled::<Interval>::new();
    assembled.graft_finished(&a, None, tol).unwrap();
    assembled.graft_finished(&b, None, tol).unwrap();
    assert!(assembled.carries_its_arrivals());
    let leaf = <Interval as AtRestPolicy>::leaf_assembled(assembled, tol).unwrap().leaf;
    let at = |x: f64| Interval::from_bounds(x, x);
    let lift = RigidMotion::<Interval>::translation(Vec3::new(at(0.0), at(0.0), at(0.5))).unwrap();
    let moved = LeafBody::moved_by(&leaf, &crate::Isometry::Proper(lift), tol).unwrap();
    let z_span = |body: &crate::Body<Interval>| {
        body.vertex_points()
            .map(|(_, p)| p.z.lo())
            .fold((f64::MAX, f64::MIN), |(lo, hi), z| (lo.min(z), hi.max(z)))
    };
    eprintln!("R2 the moved leaf's vertices span z {:?}", z_span(&moved));
    let taken = crate::take::<Interval>(&Arc::new(moved), tol).expect("taken");
    let (abouts, facts) = taken.probe_kept();
    let zs: Vec<f64> = abouts.iter().map(|p| p.z.lo()).collect();
    eprintln!("R2 the taken body's vertices span z {:?}", z_span(&taken));
    eprintln!("R2 its kept certificate's reference points have z {zs:?}");
    let derived = crate::finish(Built::of((*taken).clone().into_body()), tol).expect("derives");
    let (d_abouts, d_facts) = derived.probe_kept();
    let dz: Vec<f64> = d_abouts.iter().map(|p| p.z.lo()).collect();
    eprintln!("R2 the derived certificate's reference points have z {dz:?}");
    eprintln!("R2 facts rendered alike: {}", facts == d_facts);
    assert!(
        zs.iter().all(|z| *z >= 0.5),
        "the carried certificate's reference points did not move with the body: {zs:?}"
    );
}
