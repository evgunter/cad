---
id: a-part-past-the-band-beside-a-plane-faces-trim-by-less-than-eps-refuses-when-turned
kind: issue
title: A part past the band from a plane face, its foot less than ε outside the face's trim, refuses in a generic orientation: its projection is not placed, and the cells do not part it
status: open
opened: 2026-12-22
priority: P2
cost: M
---

## Finding

Found by the review of PR 9814 and traced by its fix pass
(`embed/thin-slab-trace`, 2026-12-22, read on main `396052fc6c`, PR 9718
in it). A valid part that stands 0.4% past
the band refuses on an ordinary extrusion in a turned frame. As built,
square to the axes, the same part clears. Nothing is unsound: every
refusal is typed.

**The shape.** A straight edge beside a plane face, with its foot on the
face's plane `δ < ε` outside the trim and its height over that plane
`K·ε`. The edge stands `√(K²·ε² + δ²)` from the face, past the band; its
height alone is at the band to rounding.

**Two bodies** (`f64`, K 10, turned 0.7 about `(1, 2, 3)`, `δ = 0.9ε`, so
`1.00404·K·ε`):
- **An ordinary prism, refused whole.** The polygon `(0, 0)`, `(2, 0)`,
  `(2 + 0.9ε, K·ε)`, `(2 + 0.9ε, 1)`, `(0, 1)`, extruded one unit along
  its normal. As built it is `Embedded`. Extruded in the turned frame it
  is `Budget { RunCuts }` on `3v1`/`4v1`, at ε 1e-9, 1e-6 and 1e-12. At
  `δ = 0.5ε` (0.12% past) it refuses the same pair at the three ε, on
  `RunCuts` at 1e-9 and `BandGap` at the others. The profile door refuses this
  step in its own band for each `δ` tried from `1.5ε` to `9ε`; at `11ε`
  the turned prism is `Embedded`.
- **The thin slab** of
  `crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs` at `h = 1`:
  each cap against the end wall whose far edge overhangs it (`1v1`/`6v1`,
  `2v1`/`4v1`). Extruded in the turned frame, never moved:
  `BandGap (9.999999999999994e-9, 1.0040418317978592e-8)`. The finished
  slab turned reads the same bracket on `1v1`/`6v1`. The test pins both.

## Traced: which reading declines

In `read_to_face` (`crates/topo/src/clearance/part_distance.rs`), on the
slab `1.002·K·ε` wide:
1. **The carrier** reads the height, `K·ε` to rounding, which is all the
   low end above holds.
2. **The feet** (`by_feet`, whose straight part over a plane is read by its
   projection as when this was traced) have the trim's distance past the
   band (`1.00404e-8`) and then declines, in every pose where it is asked,
   moved or not. `cell_region::near_is_free` needs the foot clear of
   each stop past the stop's error, and the foot is `0.9ε` off:
   - on the extruded bodies the stops met carry `StopError::Certified(ε)`;
     on the turned and mirrored ones, `Band`;
   - with every stop's error set to 1e-12 in a local build it still
     declines: step 2's point door (`witness`) does not place a station
     `0.9ε` from the trim.
3. **The cells** then decide. An undecided cell is read as the face's part
   of it against the piece's axis-aligned box (`part_gap` in
   `crates/topo/src/clearance.rs`: `Hull::Box(enc)`).
   - **Why orientation matters.** Square to the axes the box of the edge
     is the edge, and the pair clears with no cut (a hundred units out: 0
     cuts; as built the carrier alone clears it). Turned, the box is about
     as thick as the piece is long, so the slant gap of 0.4% shows only on
     pieces shorter than a few hundredths of the band. The reading stalls first
     (`STALL_CUTS`), its low end still the height, or spends `RUN_CUTS`.
   - **Shown by changing it.** With the piece read as its segment's two
     ends in place of the box, both slab pairs clear in 39 cuts, extruded
     turned, turned after and mirrored.
   - **Not enough for the prism.** The same change leaves it at
     `RunCuts`: the edge is a unit long, and the cells are still halved
     along it, to tied pieces 7e-9 long. Why is not traced.

So this is not
`placement-reads-no-trim-error-on-a-moved-body-or-at-sym-or-probe`
(closed; its moved body is built): an
unmoved body refuses, and a trim error carried through the move (ε) would
still be past the foot's `0.9ε`.

## The slab is mended, the prism is not (2026-12-23, `embed/thin-slab-spends`)

`part_gap` reads a straight piece as the hull of its two ends' enclosures.
The slab's pairs are `Embedded` in every pose, at both scalars and the three
ε, and its test pins them so. The prism, extruded turned at `f64`, still
refuses `3v1`/`4v1`: `RunCuts` at `δ = 0.9ε` at the three ε, and at
`δ = 0.5ε` `RunCuts` at 1e-9 and 1e-6 and `BandGap` at 1e-12.
(A part's spent cuts are an `EngineRefusal::BracketBudget` since PR 9959.) What is left of
this row is the prism.

## What a mend needs

A reading of a straight part against a plane face that does not first
place the foot. The part's distance to the face is at least the least of
its distance to the trim and, over the feet on the face, its height: where
the feet are not decided outside, both ends could be bounded beside the
trim without cutting the edge down to the gap. Reading the piece as its
segment in `part_gap` is a smaller step that answers the slab alone (built, above).

**Done when** the prism above reads `Embedded` on its pair turned as it does
as built.
