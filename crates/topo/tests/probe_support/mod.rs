//! **Shared vocabulary for the MATE-5 cylinder suites.**
//!
//! What lives here is the one spelling those suites build a sheet
//! with — a frame and two chart windows, in a body of its
//! own — and the stand-down: the one judgement the adversarial suites
//! make in common about a fixture the current ε cannot build. The
//! builder itself is `topo::test_support`'s; this module adds nothing
//! to it but that spelling and a way to decline.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::test_support::{CylFrame, cyl_wall_sheet, set_sheet_sense};
use topo::{Body, FaceKey};

/// These suites' spelling of the shared door: the frame and the two
/// chart windows, flat, so a row that turns on how A's
/// window and B's differ can be read as two adjacent lines. The sheet
/// is grown into a body of its own, which is returned with it: every
/// pair these suites declare is two independently authored bodies.
///
/// One spelling, not one per suite: [`try_wall_sheet`] wraps THIS, so
/// a change to the tolerance reaches the
/// fallible spelling too.
pub(crate) fn wall_sheet(
    frame: CylFrame,
    u0: f64,
    u1: f64,
    v0: f64,
    v1: f64,
) -> (Body<f64>, FaceKey) {
    let mut body = Body::<f64>::new();
    let face = cyl_wall_sheet(&mut body, frame, (u0, u1), (v0, v1), Tol::witness());
    // The sense its loop is wound to: the wall is read in its chart.
    let sense = geom_brep::FaceSense::AGAINST;
    set_sheet_sense(&mut body, face, sense, Tol::witness());
    (body, face)
}

/// The cylinder-wall sheet builder, fallible at the MINT: a tilted
/// frame's chart images mint as exact structure only by bit-lottery
/// above ~10·ε of tilt (`r2_probes`' `r2_diag_mintable_tilts` maps it;
/// the constants of the rows using this door won the lottery at the
/// default ε row, where their demonstrations were measured).
///
/// A row whose fixture cannot be MINTED at this ε says so and stands
/// down (the `m5_pr7_split_meter` typed-fixture-refusal precedent) —
/// the arm never saw the pair, so neither outcome would be evidence
/// about it. `None` is that stand-down and nothing else: a probe
/// reading it as a verdict is reading a fixture that was never built.
///
/// This is the only `catch_unwind` on the cylinder-sheet family, and
/// it is on the `tests/` side deliberately. `topo::test_support`'s
/// doors panic; a fixture door that returns `None` where its siblings
/// panic would be a posture for the whole module, and the judgement
/// being made here — *this suite's row is not evidence at this ε* — is
/// a suite's to make, not a builder's.
pub(crate) fn try_wall_sheet(
    frame: CylFrame,
    u0: f64,
    u1: f64,
    v0: f64,
    v1: f64,
) -> Option<(Body<f64>, FaceKey)> {
    std::panic::catch_unwind(|| wall_sheet(frame, u0, u1, v0, v1)).ok()
}
