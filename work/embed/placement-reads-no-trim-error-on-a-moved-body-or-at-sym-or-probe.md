---
id: placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe
kind: issue
title: "Placement reads no trim error on a moved body, or at Sym or Probe: the locus is matched to the face's carrier by value, which those never are, so placement falls back to the band"
status: open
opened: 2026-12-20
priority: P1
cost: M
---

Found by the review of PR 9642 (`placement-decides-at-the-trims-certified-error-in-both-steps`). Not fixed there: the PR's scope is the bodies where the edge's locus and the face's carrier match by value.

**What happens.** `crates/topo/src/cell_region.rs` `StopError::of` reads an edge's locus bound only where the face's carrier is one of the locus's pair by content (`shares_content_by(surface, T::same_value)`). Two cases fail that gate on a valid edge:
- **A moved body.** `crates/geom-brep/src/certify.rs` `EdgeCurve::carried` (`:4243`) keeps the certificate's locus on its own support, the carrier and surfaces before the move ("check 6 reads it only where that support is the image's by value"). After an isometry, the face's carrier is the image's, so the gate compares the moved plane against the unmoved one bit for bit and fails.
- **Sym and Probe.** `Real::same_value` answers `false` by default (`crates/geom-core/src/real.rs:416`), and `Sym` (`crates/geom-core/src/sym.rs:5509`) and `Probe` (`crates/geom-core/src/k_stats.rs:2904`) keep that answer on purpose, since a read would drop their decision record. So no locus is ever read there.

**The direction is safe.** Every such stop reads `StopError::Band`, and the face's centre is placed at the band: today's margin, as before the mend. The gate is stricter than the fact. An isometry keeps every distance, so the moved edge's miss bound holds for the moved face's carrier.

**What would mend it.**
- For the moved body: carry the decided bound through the move as a number, not as a support to match. The certificate's locus band zero is a distance, which an isometry keeps. One way: `EdgeCurve::carried` marks the locus as moved by a known isometry, and placement reads its bound against the face that moved with it.
- For Sym and Probe: a reading of the bound that records nothing to drop, since the bound is the band's zero, a constant.

Either must keep the bound a fact about this edge and this face, not a value assumed.

## It refuses a valid moved body once the rest ask is wired (2026-12-23)

Raised to P1. On the coaxial seam's `A ∪ B`, turned or mirrored, every stop of the torus face reads the bare band. A piece of an edge leaving that face at a sine near a half stands `c` from the vertex and about `c/2` off the face, so it clears the vertex by `K·ε` only past `c = 2e-8`, while the vertex's own stratum ends at 1.1e-8. The head stops between, and the valid body is refused. The trace, and the second gap that holds the same two poses, are in `a-head-stops-at-its-vertex-on-a-carrier-whose-chart-has-a-singular-point`.

## A third case: spindle sheets and collapsed splines

A face on a spindle sheet, or on a spline with a collapsed side, is placed at the verdict band whatever its trims carry (`placed_at_the_band`, `crates/topo/src/cell_region.rs`). A sphere, a ring torus and a cone are placed at their trim's error, pinned by `a_face_is_placed_at_its_trims_error_whatever_its_charts_singular_points`.
