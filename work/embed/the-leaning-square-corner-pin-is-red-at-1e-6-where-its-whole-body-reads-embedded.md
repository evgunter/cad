---
id: the-leaning-square-corner-pin-is-red-at-1e-6-where-its-whole-body-reads-embedded
kind: issue
title: The box corner leaning square's pin is red at eps 1e-6: the whole body reads Embedded where it pins Budget on 6v1/9v1
status: closed
opened: 2026-12-20
closed: 2026-12-24
priority: P3
cost: E
refs: [two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk, a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided]
---


## Finding (2026-12-20, EMBED measurement lane)

`sweep::all band_turn_overrun_fillet_model::the_box_corner_leaning_square_reads_its_straight_angle_corner_at_order_two`
(`crates/sweep/tests/band_turn_overrun_fillet_model.rs`) fails on
`origin/main` `faae27bf1b` at `CAD_TOLERANCE_EPS=1e-6` (gate profile,
dev opt-level 1):

```
[0, 1]: the body refuses at 6v1 against 9v1: Embedded
```

It panics at the row's second assertion (≈ line 584). The first, plane
`2v1` against cylinder `12v1` alone `Embedded`, passes. The row passes
at 1e-9 and 1e-12. At 1e-6 the whole body, which the row pins refused on
the depth budget between `6v1` and `9v1`
(`two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk`),
reads `Embedded`. The row builds its lean from the band (`3e-5·z`
degrees), so whether the 52-band gap scales with ε, or the body is
truly parted at 1e-6, is not determined. No GREEN row names this test.
Not bisected.

## Measured (2026-12-20): `Embedded` at 1e-6 is right

Measured on `origin/main` `faae27bf1b` with a scratch probe beside the
row. It builds the same body at the run's ε, both fillet orders, and
reads `topo::query::edges_between`, `clearance::min_separation` (depth 40,
65,536 pairs) and `clearance::embedded` of `6v1`, `9v1` alone. A scratch
log names the reading that clears each pair on the distance path. None
of it is committed.

| ε | band (escalate) | lean | 6v1, 9v1 share | certified least distance | `6v1`,`9v1` alone | whole body |
|---|---|---|---|---|---|---|
| 1e-6 | 1e-5 | 0.03° | nothing | [4.157e-5, 5.250e-5] | `Embedded`, 104 splits | `Embedded`, 236 splits |
| 1e-9 | 1e-8 | 3e-5° | nothing | [0, 1.43e-6] (not bracketed) | `Budget{Depth 40}`, 138 splits | the same, 270 splits |

Both fillet orders read the same.

1. **Topology.** At 1e-6 `6v1` (plane) and `9v1` (cylinder) still share
   no edge and no vertex. The 5.2e-8 arc does not collapse.
2. **Distance.** The row builds its lean from the band, so the gap
   scales with ε: about 52ε, five bands, at both. At 1e-6 the certified
   bracket's low end is 4.2 bands, so the faces are parted past the band
   and `Embedded` is the verdict `[topology.tiers]` asks for ("pieces
   that do not meet … are more than K·ε apart").
3. **The reading.** Every cleared `6v1`,`9v1` pair at 1e-6 (312 of them)
   is cleared by the two cells' box separation
   (`clearance.rs`, `self.read(pending, separation(&pair.a.enc, &pair.b.enc))`,
   ≈3556 on main), the deepest at pair depth 58 with cells about 5e-5 m.
   There is no certificate, part ask or support. At 1e-9 the same reading
   needs cells about 1e-8 m, which depth 40 does not reach, and that is
   the parked row's refusal.
4. **Commit.** Not bisected (the checkout is shallow). Nothing has to have
   moved: the row's whole-body assertion holds only where the depth
   floor cannot reach cells as small as the gap, which is ε-dependent by
   construction.

**What a fix needs.** The row pins the 1e-9 and 1e-12 refusal and `Embedded`
at 1e-6, or asks the whole body only where it refuses. The kernel reads
1e-6 correctly.

## Closed (2026-12-24, tracker clean-up): fixed

`band_turn_overrun_fillet_model::the_box_corner_leaning_square_reads_its_straight_angle_corner_at_order_two` no longer pins `Budget`. It asserts `Embedded` for the pair and for the whole body, in both fillet orders, which is the verdict that this row reported at 1e-6.
