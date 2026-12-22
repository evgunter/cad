---
id: an-opposed-pair-with-a-curved-edge-reads-thin-off-door-ones-offset-to-the-band-plus-zero
kind: issue
title: An opposed planar pair with a curved edge reads ThinInBand off Door 1's coincidence reading, which bounds the depth to the band plus the zero edge, not the band
status: open
opened: 2026-12-21
priority: P2
cost: M
refs: [an-opposed-pair-door-one-reads-undecided-over-a-box-is-called-thin-in-band, 9731]
---


Found by PR 9731's FULL review (BOXFINISH, item 7), on PR 9731's head
`df0e078efd`.

**What is there.** `Undecidable::ThinInBand` on an opposed planar pair
says the pair "hides no overlap thicker than the band"
(`crates/topo/src/validate.rs`, `Undecidable`; `crates/topo/README.md`,
the census's unread pairs). Before PR 9731 the census gave every opposed
pair Door 1 left undecided that reason off Door 1's coincidence reading
alone. As the review read it, that reading bounds the planes' offset at
the extent's centre, beside a tilt decided zero at its lever, so the
deepest point of the faces sinks one into the other by up to the
escalation edge plus the zero edge, not the escalation edge.

The review's demonstration: the brick of
`census::opposed_box_review_rows` against the unit cube, sheared
`x ↦ x - d - t (z - ½)` with `d ∈ ±0.99 e` and `t ∈ [-c·z, c·z]`
(`e`, `z` the witness band's escalation and zero edges), `c = 0.5` or
`1`. It read `ThinInBand` while the deepest member sinks `1.0025 e` or
`1.015 e`; that member's `f64` reading also read `ThinInBand`.

**What PR 9731 changed, and what is left.** PR 9731 reads the depth at
the corners of a polygon face (`opposed_sink` in
`crates/topo/src/census.rs`): the depth is linear along the face, so the
corners bound it over the shared area, and the demonstration now reads
`MayOverlap` at the box and at the `f64` member
(`census::opposed_box_review_rows::a_corner_sinking_past_the_band_under_walls_in_band_may_overlap`).
Where neither face is a polygon (a face with a curved edge, whose
corners do not bound it: a plate's face with a round hole), `opposed_sink`
falls back to Door 1's own coincidence reading, so the overstatement by
the zero edge stands there.

**What closes it.** A depth bound over a face with curved edges: its
cover read along the other face's outward normal, or the extreme of the
depth along each arc, decided on the same edge. Pin with the review's
shear on a brick whose wall carries a round hole.
