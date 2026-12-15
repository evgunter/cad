---
id: the-nested-kiss-pair-spends-the-pair-budget-where-it-refused-second-order-at-once
kind: issue
title: Since the cusp reads only an edge both faces own (PR 9341), a pair of curved faces across an edge-edge tie with opposed normals splits to the pair budget, about 256 s, where it refused SecondOrder at once
status: open
opened: 2026-12-15
priority: P2
cost: M
---


## Finding

Found by the EMBEDGATE landing census (2026-12-15) while re-pinning
`sweep::all` `wedge_end_doors::a_nested_aligned_touch_answers_every_op`'s
`fat ∖ thin` (`crates/sweep/tests/wedge_end_doors.rs`). Main's build of
that difference is wrong: TANG's
`work/tang/a-nested-internal-kiss-subtracts-as-two-pi-seams-and-a-record-where-its-crescents-are-material`.
So the gate's refusal is right. Its price regressed:

- **`embedgate/gate` `9c2e89f274`:** refused at once,
  `Uncertified { 3v1, 8v3, Edge(3v1), SecondOrder }`, under a second
  at opt-level 1.
- **`embedgate/gate` `cc4e2bca86`, after PR 9341:** refused
  `Budget { Pairs { 65,536 } }` on the same pair `3v1`/`8v3`, after
  about 256 s in CI's closure config.

**The cusp sits across a tie.** `8v3` does not own `3v1`. That is the
evidence, from a measurement-only probe at the gate's refusal on
`cc4e2bca86`. The probe prints each edge of the refused body with its
two faces:
- `EdgeKey(3v1)=Line[4v1, 3v1]`, the fat wall's own π seam;
- `EdgeKey(7v7)=Line[8v3, 7v5]`, the thin wall's, on the same line.

The two are tied by the op's edge–edge record, which is TANG's row's
shape. All four faces are cylinders.

**Why it changed.** PR 9341 reads `cusp` (`crates/topo/src/injective.rs:20148`)
only on an edge both faces own (`common_edge`, `:18333`). Its doc says:
"Across a tie whose faces own different edges, or a slit, they may
leave the shared line on opposite sides … Not reading a cusp there
certifies nothing: the pair goes on to the separators". Here the two
curved faces leave the tied line with opposed normals. No separator
signs them apart, so the pair splits until the pair budget runs out,
where it was refused at once before.

## What is needed

Across a tie whose faces own different edges, read whether the two
faces leave the line on one side. There opposed normals are a wedge 0
or 2π, as at a common edge. If they do, refuse `SecondOrder` at once,
as before 9341. If they leave on opposite sides (the coplanar
corner-to-corner case 9341 guards), keep going to the separators.
Until then, `wedge_end_doors::a_nested_aligned_touch_answers_every_op`
is pinned to any one embedding refusal on `3v1`/`8v3`, and sits in the
slow set at 256 s.
