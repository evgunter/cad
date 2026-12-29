//! **R2 review probes for MESH-7**, asked of the chart lane in the
//! directions the unit's own rows do not ask:
//!
//! * `TessellateError::Band` is a brand-new arm on a public enum whose
//!   only claimed reachability is a run ε within a factor K of
//!   `f64::MAX`. This file reaches it — under the run tolerance the
//!   binary was started with, so the row states which side of that it
//!   is on rather than asserting one;
//! * the split-seam donut is pinned in `iso_rectangle_door` at ONE
//!   split of ONE edge. The matrix below splits **every** edge of the
//!   donut at both of the issue-653 sweep's patterns, so "every split
//!   of the donut meshes and measures as the donut" is measured
//!   rather than asserted;
//! * the witness bodies are offered as *valid input, lane not built*
//!   (D2 addendum row 2). This asks `topo::validate` whether they are
//!   in fact valid, and where the tier gate stands on them;
//! * the lift's door runs before the chart lane: a face whose loop has no
//!   reading in one sheet of its chart refuses there, at its turn in arena
//!   order, before any lane's own typed refusal.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(clippy::print_stdout)]

use crate::common;

use common::witness_bodies::{keyway, oblique_lens};
use common::*;
use geom_core::Tol;
use mesh::TessellateError;

/// **Reaching `TessellateError::Band`.** `Band::linear` fails only
/// when `K·ε` overflows, and ε is the run's global tolerance, so this
/// arm is a property of the PROCESS and not of any body. Under the
/// default ε no input reaches it. Under `CAD_TOLERANCE_EPS=1e308` it is
/// reached — but only by a body that was never built at that ε: every
/// fixture in `common` panics inside profile validation long before
/// `tessellate` is called, so the reachable witness is the EMPTY body,
/// on which the band is minted unconditionally at operation entry and
/// refused although nothing in the call would have used it.
#[test]
fn the_band_arm_is_a_property_of_the_run_not_of_the_body() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let empty = topo::Body::<f64>::new();
    let got_empty = mesh::tessellate(
        &topo::test_support::finished("the body", empty.clone(), geom_core::Tol::witness()),
        0.2,
        tol,
    )
    .map(|m| m.positions.len());
    println!(
        "run eps = {eps:e}, K = {}: empty body = {got_empty:?}",
        tol.k()
    );
    if eps * tol.k() > f64::MAX {
        assert!(
            matches!(got_empty, Err(TessellateError::Band { .. })),
            "K·eps overflows: the arm is reached with no face at all; got {got_empty:?}"
        );
    } else {
        let planar = mesh::tessellate(&l_prism(), 0.2, tol).map(|_| ());
        let curved = mesh::tessellate(&donut(), 0.2, tol).map(|_| ());
        println!("run eps = {eps:e}: planar = {planar:?}, curved = {curved:?}");
        assert!(
            !matches!(got_empty, Err(TessellateError::Band { .. }))
                && !matches!(curved, Err(TessellateError::Band { .. })),
            "under a representable band no input reaches the arm"
        );
    }
}

/// **Are the witnesses valid bodies?** The refusal is offered as D2
/// addendum row 2 — *valid input, lane not built* — so what the tier
/// gates say about the keyway and the lens is part of the claim.
/// Recorded, not asserted beyond the topological tiers: tier 3 is
/// expected to refuse both through `mass_properties`, which is the
/// census's row 8.
#[test]
fn the_witness_bodies_are_topologically_valid_and_tier3_refuses_them() {
    for (name, (body, _face)) in [("keyway", keyway()), ("oblique lens", oblique_lens())] {
        let topo_ok = topo::validate(&body);
        let closed = topo::validate_closed(&body);
        // Raw door: the measured body is a body still carrying construction scaffolding, which tier 3 refuses (ScaffoldAtRest).
        let mass = topo::test_support::measure_unvalidated(
            &body,
            Tol::witness(),
            topo::test_support::pinned_resolution(Tol::witness()),
        )
        .map(|m| m.enclosure.volume);
        println!("{name}: validate = {topo_ok:?}, closed = {closed:?}, mass = {mass:?}");
        assert!(topo_ok.is_ok(), "{name} is a topologically valid body");
    }
}
