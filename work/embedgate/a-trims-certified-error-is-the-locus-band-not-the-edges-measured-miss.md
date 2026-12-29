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

## EMBEDGATE's since 2026-12-28, and what it would add to PR 10438

A cone wedge and a slit cone, split through their apexes, wait on this in main's
merge into the gate
(`the-seam-of-a-wide-cone-leaving-a-narrow-one-at-their-shared-apex-has-its-rest-refused-in-the-band`,
"The merge into the gate"). A rest starts 0.94 ε past the band. No cell within a
trim's error, here ε, is placed off the face, so that strip reaches back inside
the band.

**By reading `crates/geom-brep/src/off_by.rs` and `within_band.rs` at PR 10438's
`9dd9ff839e`.** Nothing has been built.

- **The way for the number is there.** `BandReading::Within` gains `off: OffBy`, a
  certified bound over the whole span or a `Pass` with no number. Placement asks
  that same reading again at `Interval` for each trim edge
  (`cell_region::lies_within`), and today keeps only that it was `Within`. It would
  take a `Bound`'s metres, and `distance_within` for a `Pass`. No field is added
  and none is read off the certificate.
- **The trims that matter are rulings, and their number is too wide.** A line on a
  cone has no closed form there. It is read by limb 2's enclosure, which stops at
  the first round that clears the band: 0.53 to 0.998 ε, on a ruling that two cones
  share (`an-edge-read-by-a-closed-form-hands-on-no-distance-so-its-shared-row-keeps-no-fact`,
  on that PR's branch).
- **So the work is a bound for a line against a cone.** Its signed distance to one
  nappe's cone, `ρ cos α − h sin α`, is convex along a line. The greater of its two
  ends bounds it above and its tangent at the middle below, each read at `Interval`.
  On an exact ruling both should come out at rounding, which is to be measured. A
  cylinder's ruling is the same with `ρ − r`.
- **Not needed for these bodies:** the conics' constants, which are a `Pass` there. The
  wedge's rim arcs are far from the apex.

**No certificate promises more by it.** `OffBy::Bound` already says "at most this,
everywhere on the span", and a `Pass` that becomes a `Bound` says the same of the
same edge. But it has a second reader: tier 3 keeps an edge's image on its other face's
surface where two bounds sum to within ε, so more edges may keep that fact.

**Two things beside the number**, both from above: a line's two end residuals are
still added (`EdgeErrors::at`), and the placement band needs a floor, since a cone's
nappe is read by a sign at half of it and an exact ruling's miss is rounding. The band's
top is read again as how far an edge may lie from the carrier
(`region::past_twice_the_band`), so the floor has to be no less than the worst stop's
error as well.

Built once PR 10438 is on main.
