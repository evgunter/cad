---
id: two-boxes-certify-over-a-member-whose-enters-read-has-another-sign
kind: issue
title: Drawn boxes certify over a member at which EntersRead::Enters has another sign
status: parked
blocked_on: [a-corner-is-divided-by-a-direction-that-the-kernel-draws]
opened: 2026-12-27
priority: P1
cost: M
---

Found by the review of PR 11907, on main too, and run again with PR 11908 merged (which cures the third box that the
review named, seed 840). The box's record is the nominal's, with nothing open, so it certifies. A member inside it reads
`geom_brep::EntersRead::Enters` with another sign. The body is the same at each, with the same cells.

| seed | the operation | half-width | the box | members that differ |
|---|---|---|---|---|
| 617 | a wedge over (0, 0.5), (1, 0.5), (1, 1.75), slid along y by the box, less half a rod of radius 0.25 about (1.25, 1.75) from below, z 0.5 to 1.5 | 5e-11 | `Positive` | 2 of 5, `Negative` |
| 688 | half a disc of radius 0.5 about (1.5, 1.75), its height 1 boxed about 5e-9 more, met with half a rod of radius 0.25 about (1.25, 1.75), z 0.5 to 1.5 | 1e-8 | `Positive` | 3 of 5, `Zero` |

The review of PR 11958 found four more, by the same probe: `TIGHT=1 hunt box` seeds 400065 and 400123, and `hunt box`
seeds 500028 and 500134. In these the box reads `Enters` `Zero` and a member is decided.

The probe is `probe/review-11907/hunt.rs` on `review/a-tangent-glue-where-faces-meet`: `TIGHT=1 hunt box 617 618`, and
688.

## Why, and why none is a false certificate

A certificate promises that every member builds this body with every question on the record answered as the nominal
answered it. It does not promise that a member's own run asks the same questions. In all six the box and its members ask
`Enters` about another direction. Traced on main 143a3f8b82d, which certifies all six:

- It is the same question at the same place: one call of `bound_side::read` under `sectors::pair_codes`, on the same
  vertices, faces and pair of sectors. **The bound is a divider of a wide corner, and the box and its member cut the
  corner 45° apart** (90° for 617). The margins: 617 -0.354 against [0.354, 0.354]; 688 0 against [0.3536, 0.3536]; the
  four others ±0.354 at the member (500134 ±0.177) and 0 within 1e-9 at the box.
- **Two choices are made without a word on the record**, both on the middle of each value (`topo/src/star/place.rs`).
  For 688 and the four, `Around::doubts` compares an `f64` with the band. For 617, `widest` picks between two equal gaps.
- With `star::place` off, five of the six certify with every member alike. 617 still parts: `star/run.rs`, `face_run`,
  reads the run along the divider as 5e-11 at a member and as none at the nominal (`LinkRead::Plane` -0.5 against 0).
- The body has the same cells in all six.

**Closes when** none of the six asks `Enters` about a drawn direction, and each member's record equals the box's.
