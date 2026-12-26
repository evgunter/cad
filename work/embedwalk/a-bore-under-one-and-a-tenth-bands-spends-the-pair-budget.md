---
id: a-bore-under-one-and-a-tenth-bands-spends-the-pair-budget
kind: issue
title: A bore between one band and about 1.08 bands wide still spends the pair budget: the halves' part off a seam, cut 3π/8 from it, stands r·sin(3π/8) off the seams' plane, inside the band
status: closed
closed: 2026-12-24
pr: 10687
opened: 2026-12-12
priority: P2
cost: M
refs: [a-torus-whose-minor-radius-is-a-band-or-two-spends-the-pair-budget-along-its-major-circle, 9027]
---

A bore is the torus cavity of a hollow tube whose wall leaves a minor
radius `r` (`verbs_tubewall_r2_probes`' ladder; the pin's `bore`, in
`crates/sweep/tests/the_walk_cuts_where_its_cells_read.rs`). For `r`
between one band and about `1.08` bands, the verdict door refuses
`Budget(Pairs)` between the bore's two halves, `1v5` and `2v3`, after
65,526 splits. Measured at `1.01` to `1.07` bands on PR 9027's head
(review run 48949978562). From `1.09` bands up the bore embeds.

**Why.** PR 9027's `clearance::shared_cut` cuts a half's quarter cell
`3π/8` of turn from the seam it holds. The departure reads the pair under
the plane through both seams. The part off the seam stands `r·sin(3π/8)`,
about `0.924 r`, off that plane, which is inside the band for
`r < band / sin(3π/8) ≈ 1.082` bands. No cut along the tube changes that
distance. A wider seam part leaves the part off the seam farther out, but
it reads its pair with the partner's seam part too weakly. The PR's angle
scan found `79°` refusing the `1.38`-band rung, and the floor (`81°`)
caps any seam part that is not cut across again. So no single angle
covers the window.

**Pinned.** `a_bore_just_over_a_band_wide_refuses_on_pairs` (the same
file) asserts the refusal at `1.04` bands, so a move either way is seen.

**Priority P2, not P1.** The verdict is a refusal, not a wrong reading.
The window is the band's last `8%`, down from `1` to `√2` bands before
PR 9027. A bore that thin is already within a tenth of a band of
reading as touching.

**Candidates.**
- Cut the part off the seam again, across, so its middle stands at
  `r·sin(π/2) = r` off the plane. This holds for every `r` over one
  band, and costs one more cut per quarter cell.
- Read the separator off-plane: the plane through the seams tilted per
  cell.

## 2026-12-24: read apart round the tube (PR 10687)

**Traced.** Every stuck pair at `1.04` bands is a part holding a seam against
a part of the other half off it. The kept run is not what refuses: with the
length out of the first-order arms the bore refuses alike. Sampled on the
bore's circle, the two parts stand at least `1.11 r` apart where they are
nearest one seam, and `1.41 r` where not.

**Neither candidate above.** The first would not free it: the piece that
begins at `3π/8` still stands `0.92 r` off the seams' plane, however it is
cut again. The second, a plane leaned between the two parts, is lost to the
tube's own bend, about `9e-6` m over one cell's length.

**What landed.** Both halves wear one stored torus, and two points of a ring
torus stand at least `2r·|sin(Δv/2)|` apart, wherever they are along the
tube. `clearance::one_torus` certifies a pair the departure splits where that
is past the band. Bores at `1.01`, `1.04` and `1.07` bands are `Embedded`, and
none of one band or less can be built (`WallBore`).
