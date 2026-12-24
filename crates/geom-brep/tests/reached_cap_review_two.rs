//! **A refusal that claims no reached cap can still be answered by more
//! work.** The offset fit of a gently twisted patch a megametre from the
//! origin, where one round's rounding lifts the bound: its last admitted
//! round at a factor of 1 is idle, so it refuses as the kernel's limit, and
//! the round that a factor of 2 admits goes below every earlier one.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::NurbsSurface;
use geom_brep::offset_fit::{OffsetFitError, fit_offset_at};
use geom_core::Point3;
use geom_core::test_support::work_factor as times;

use crate::shared::fixture::kv1;
use crate::shared::tol::band;

/// A ruled patch that twists by 0.2 over its unit height, at `x` near 1e6.
fn far_saddle() -> NurbsSurface<f64> {
    let control = [
        (1.0, -1.0, 0.0),
        (1.2, -1.0, 1.0),
        (1.0, 1.0, 0.0),
        (0.8, 1.0, 1.0),
    ]
    .map(|(x, y, z)| Point3::new(1e6 + x, y, z));
    NurbsSurface::new(kv1(), kv1(), control.to_vec(), vec![1.0; 4]).unwrap()
}

/// The refusal at 1 is one a script's retry does not read, though 2 answers.
#[test]
fn a_fit_idle_at_its_cap_can_answer_at_a_larger_factor() {
    let ask = |factor| fit_offset_at(&far_saddle(), -0.05, 1.07e-9, band(), times(factor));
    match ask(1) {
        Err(ref e @ OffsetFitError::IdleAtWall { rounds: 8, .. }) => assert_eq!(e.capped(), None),
        other => panic!("an idle round at the cap: {:?}", other.map(|_| ())),
    }
    ask(2).unwrap();
}
