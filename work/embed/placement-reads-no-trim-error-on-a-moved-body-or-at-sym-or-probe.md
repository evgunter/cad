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

## A third case: faces with a chart singularity (2026-12-20)

The fix pass also places every face whose carrier has a chart singularity at the verdict band, whatever its trims carry. This covers spheres, tori and spindles, and any carrier `chart_singularity::singular_points` names: a cone's apex, a spline's collapsed side. The site is `placement_band` in `crates/topo/src/cell_region.rs`, pinned by `a_face_with_a_chart_singularity_is_placed_at_the_band`.

This is conservative and safe, but it narrows the mend's reach again. R2's delta check of the fix noted it, and it is in the same family as the two cases above. A mend would read the trim's error away from the singular set and keep the band only in cells that hold a singular point.

## It blocks the rest ask's wiring (2026-12-23)

Raised to P1 (EMBED orchestrator). With the rest ask wired
(`embed/rest-ask-wired`), a valid body moved by a rigid motion refuses
where a rest starts beside a plane face's trim.
- `sweep::all`'s
  `a_reflex_corner_on_a_cells_side::the_vertex_on_the_box_face_is_embedded_at_f64`,
  turned: a circle edge of radius 0.5 against a plane face trimmed by a
  circle of radius 2.4, `RunCuts`. At the rest's start (closed form) the
  face is 1.09999992e-8 off, its plane 8.7999995e-9, and the foot 6.6e-9
  outside the trim. Its stops read the band, so no reading places the foot,
  and the cells up to a band outside the trim stay undecided at every size:
  3839 pairs about 1e-10 across at 4096 cuts, beside the vertex.
- A straight edge against a turned cut cone's cap: `AtBand`, 8.4 s. As
  built the same body is `Embedded` in 0.5 s.

## Built (2026-12-23, `embed/moved-trim-bound`): the first two cases

`StopError::of` (`crates/topo/src/cell_region.rs`) reads a locus's bound
where the face's carrier is one of its pair, as before. Where it is not, it
derives the bound for this edge and this face: the edge certificate's own
reading of one operand (`geom_brep::edge_operand`), at `Interval`, over the
brackets of the two as they are stored (`[topology.tiers]`: a certificate is
read where its support is bit-identical and derived where it is not).

- **Nothing is carried through the move**, so nothing rests on the map. An
  isometry does not keep distances exactly at `f64`: the carrier and the
  surface are rounded apart, by more the farther out they go. That rounding
  is in the reading. A hundred million out it is wider than ε, and the
  stops read the band.
- **A map that parted the edge from the face** leaves nothing to read. A
  face re-charted `1.5ε` off its edges' plane reads the band; one `0.3ε`
  off reads ε, which its edges are within.
- **The vertices' distances from the edge's ends** are measured the same
  way, in place of `max_residual`.
- **Cost.** A face's trims are lifted once per window and held for every
  ask of it. A line's or a circle's bound takes 10 to 110 µs, an ellipse's
  up to 1.4 ms (opt level 1). In all: 1.5 ms of a 1.0 s body, 5.2 ms of a
  5.6 s one (38 edges), 14 ms of a 35 s row (356 edges).
- `Sym` and the probe answer that no two values are the same, so they
  derive too, from their brackets.

The third case (a chart with a singular point is placed at the band) is
`embed/near-region-singular-charts`'s, and this row stays open for it.

**Review tier: dual, letter M** (EMBED orchestrator, 2026-12-23, before any draw): a mistake is a silent wrong verdict on a short argument.
