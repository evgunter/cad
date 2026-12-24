---
id: a-trims-certified-error-is-the-locus-band-not-the-edges-measured-miss
kind: issue
title: A trim's certified error, as placement reads it, is the locus band's zero, not the edge's measured miss: limb 2 computes the miss's upper bound and drops it
status: open
opened: 2026-12-20
priority: P2
cost: E
---

Found by the placement unit (`placement-decides-at-the-trims-certified-error-in-both-steps`, PR 9642), from its loose-trim row.

**What placement reads today.** `crates/topo/src/cell_region.rs` `Trim::of` decides a trim stop at the edge's certified error. The only bound an edge carries is its locus certificate's band: limb 2 passes an analytic `Intersection` against each operand only where the carrier's sup-distance bound is decided `Sign::Zero`. So the error read is `locus.band().zero()`, which is ε.

The row `cell_region::margin_rows::a_trim_off_its_locus_by_less_than_its_error_is_decided_at_its_error` shows the gap. An edge restated 0.4ε off its locus certifies, and placement reads its error as ε, not 0.4ε. This is sound, since the miss is inside ε, but it is coarser than the edge.

**Where the measured bound is computed and dropped.**
- `crates/geom-brep/src/within_band.rs` `BandReading::Within { margin }` holds the decided margin of the carrier's distance from the operand: a closed form's Zeros, or the enclosure's bound.
- `within_band::as_limb` (`within_band.rs:187`) maps `Within { .. }` to `Ok(())`, and the margin goes.
- `crates/geom-brep/src/edge_nurbs.rs` `analytic_edge_limbs` (`:2312`) returns `Result<(), AnalyticRung3Refusal>`, so no bound reaches the certificate.
- `limb2_enclosure_as` (`:2492`), the spline lane's reader, builds the enclosure `[floor, upper]` and returns its margin, which `analytic_rung3` discards on the same path.

**What it would need.** A field on the locus part of the certificate: `crates/geom-brep/src/locus_certificate.rs` `Support<T>` (`:61`), or `crates/geom-brep/src/certify.rs` `Certificate<T>` (`:2331`) beside `max_residual`.
- It would hold, per operand of the pair, the upper end of the decided distance bound: `[f64; 2]`, read at the certified scalar's upper end.
- `analytic_edge_limbs` would hand the two `Within` margins on.
- `Trim::of` would read the face's operand's bound instead of `band().zero()`.
- `max_residual` is not that number: it folds sampled residuals, and the analytic limbs are deliberately not folded into it.

**A line edge needs its end residuals beside it.** The point door reads a line edge as the chord between its two vertices (`containment::LoopEdge::Straight`, `ray_walk::on_segment_margin`), not as its carrier. The chord lies within the greater of the edge's two end residuals of the carrier. So placement's error for a line is the carrier's miss plus those end residuals (`StopError::of`, which adds `max_residual` at its upper end).

Carrying limb 2's measured miss in place of the locus zero is sound for a line edge only if the arc stop still adds the end residuals. A line's miss can be far below ε while its vertices stand up to ε off its carrier. The measured miss alone would then undercount the chord's error.

**Why P3.** The present reading is sound. The finer bound would only narrow the fringe that placement keeps beside a trim, from ε to the edge's own miss, which on an exact edge is rounding. Nothing measured waits on it.

**Raised to P2 (2026-12-20)** by the rest-head design (`a-rests-head-stops-short-where-the-faces-feet-lie-in-a-sliver-beside-its-trim`): fillet junction edges are tangent intersections, whose stops cleared only at the band then. They read ε now, as every edge read within ε of its analytic face does (`a-trim-whose-edge-has-no-locus-certificate-is-read-at-the-whole-band`); a head's feet within ε of them stay undecided.

**What a finer bound would take from placement's band (2026-12-23).** `placement_band` hands the point door the trim's error as its band, and the door reads more than the trim at it. A cone's door reads which nappe a station is on by the sign of its height over the apex, which is true only past the reading's rounding. Today the band's bottom is half the locus band's zero, so the rounding is far under it. An exact edge's measured miss is itself rounding, so a band built from it would let that sign be decided inside its own error. The finer bound needs a floor there.
