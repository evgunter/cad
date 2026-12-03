---
id: the-clearance-split-is-not-told-which-certificate-arm-failed
kind: issue
title: The clearance sweep picks the cell and the axis to halve without the certificate arm that failed
status: dispatched
opened: 2026-11-22
priority: P0
cost: M
branch: embedsmooth/split-arm
---


Found by BOXFINISH's sweep for the shape its split unit fixed in `editor_core::drive` (`work/boxfinish/a-drive-splits-a-box-along-a-variable-its-undecided-node-does-not-read.md`): a refinement step chosen without asking what the undecided thing depends on. **Read, not measured**: the choice rule below is quoted from the code; that splits are wasted is an argument from what the test reads, and no cell count was taken. (BOXFINISH split-reads lane)

- **`topo::clearance`'s `split_by` / `split_axis(cell, root, axes)` / `split_self`**: the cell of the
  pair with the larger 3-D enclosure (tie to a), then `Axes::Relative` (width against the root window,
  tie to u) or `Axes::Metric` (metres at the centre, relative where the chart's speed collapses 8×).
  On the touching lane `Outcome::Split { arm, shared }` names the certificate arm that failed, and
  `split_by` is not given it; on the distance lane neither choice asks which direction moves the
  separation's lower bound.

## 2026-12-02: a measured instance (EMBEDSMOOTH lane quarter-turn)

`band_mixed_rim_shared_supports::holes_beside_a_corner_build_in_one_call_as_in_sequence`,
the hole of radius 0.05 at `(0.849, 0.25)`, filleted all round: the
verdict door refuses `Uncertified { Departure }` top plane `1v1`
against fillet cylinder `33v1` across their line `69v1` at the depth
floor, at `f64` (8,344 / 8,289) and `Interval` (9,646 / 9,679), in
every pose. The hole's trim circle stands 1e-3 off that line, so the
plane is `Err(Local)` in 631 of the 788 visits that reach the presentations. The cylinder is
presented in every visit, and every visit with both presented is
parted. `split_by` still halves the cylinder whenever its box is the
larger: at depth 40 the plane cell is 9.3e-4 wide, about one more
halving short of losing the arc, and the cylinder cell has been halved
to `1.2e-2` rad by `1.2e-3`. The trace is on
`work/embedsmooth/three-fillet-bodies-embedded-at-f64-refuse-at-interval-on-pairs-untraced.md`
(its quarter-turn section).

## 2026-12-02: claimed by EMBEDSMOOTH, banded P0 (EMBEDSMOOTH orchestrator)

Moved from CLEAR (no orchestrator) by the claiming rule (`work/README.md`, Filing and ownership). The section above measured the first body this row refuses: `holes_beside_a_corner_build_in_one_call_as_in_sequence`'s hole at `(0.849, 0.25)` is a valid fillet body that refuses the embedding check at `f64` in all five poses, in both call orders, because `split_by` halves the cylinder as often as the plane whose cell still holds the trim arc it failed to present. A valid body refused at the everyday scalar is P0, and this row is what stands in its way (`work/README.md`, Priority: a blocker inherits the band of what waits on it). The fix is taken as the lane's option (a): the split halves the face whose presentation failed, which the outcome must then carry. It changes which cell is refined, never what certifies.

## Built

Branch `embedsmooth/split-arm` (EMBEDSMOOTH lane split-arm).

- `injective::Outcome::Split` carries `unread: Option<Which>`, the side
  whose cell answered `Unpresented::Local` while the other side was
  presented (`departure`'s let-else). Every other split carries `None`:
  both failed, a `Structural` failure (its doc: no smaller cell of that
  side changes it), the separators failing on two presented faces, the
  monotone arm, a cusp, a self pair with several edges near.
- `clearance::split_by` halves the `unread` side while its cell's box is
  at least half the other's across (`LEAN = 2`), and while that cell
  bisects; otherwise the larger cell as before. `split_self` and the
  distance lane are unchanged.
- **The bound, measured** (default ε, `self_intersection_proves_injectivity`,
  total splits against main's rule 614,082; one binary, the rule chosen
  by a temporary switch): `LEAN` 1.25 → 614,426, 1.5 → 611,206,
  2 → 613,917, 3 → 623,335, 4 → 632,413, 8 → 647,810, unbounded →
  748,174 with two rows red (the cut cone's line corner and the notched
  rod run out of budget: the starvation the bound is there for).
  Following `Structural` failures as well cost +1.3% at 2. At 1.5 the
  holes body's `f64` legs at `1e-6` still reach the floor; at 2 they
  hold. So 2.
- **A face presented with no zero while its cell holds a shared edge**
  is the `unread` side too (`departure`'s last split), where the other
  side is not. EMBEDCORNER's converging walls (PR 8029, merged into this
  branch at `2f470b346d`) read a plane cell holding a shared line with
  an unshared arc beside it by the arc, the line admitted beside; that
  presentation names no zero, so no separator parts it, and only a
  smaller cell of that face, one past the arc, changes it. Without this
  the merged head refused the holes body as built (below).
- **The holes body** (`a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose`),
  default ε, `discharged / splits`: `Embedded` at `f64` as built and
  non-dyadic (6,549 / 6,406), turned and turned 100 out (9,931 /
  9,746), at every ε; at `Interval` as built and non-dyadic (8,641 /
  8,498). `Interval` turned refuses `Budget(Depth)` on the plane against
  the strip's cylinder (11,755 / 11,854), and so does `Interval` as built
  at `1e-6`; the `f64` holds are decided at depth 39 and 40 of 40:
  `the-holed-plates-plane-against-its-strip-is-decided-at-the-depth-floor`
  (P0). The mirror image is refused by tier 3's battery and pinned there
  (`work/pcert/tier-3-refuses-a-filleted-plates-mirror-image-with-its-rows-completed.md`).
- **The hosted red at `2f470b346d` was the merge, not the machine.**
  Hosted CI read the as-built `f64` leg `Uncertified { Departure }`
  `1v1 × 33v1`, 6,735 / 6,676. The same head built locally reads the
  same verdict and the same receipt to the count; the 7,976 / 7,833 the
  lane recorded was taken before main was merged. On the merged head
  the plane is presented in 737 of 790 visits (by the arc, naming no
  zero) and `Local` in 53, so the split carried `unread: None`. The
  row's verdicts and receipts do not move with any system-libm `hypot`
  or `sincos` result nudged one ulp.
- **The distance lane's choice is left as it is.** Its reading is the
  separation of two boxes, a function of both cells with no side that
  failed; halving the larger box is what shrinks that enclosure most,
  which is already the split following what the reading needs.
