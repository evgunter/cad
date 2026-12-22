---
id: a-moving-two-line-corners-cone-frame-reads-its-coordinates-as-separate-enclosures
kind: issue
title: A two-line corner that moves across a family reads its cone frame's coordinates as separate enclosures, so its face is not presented in cells at the motion's scale
status: open
opened: 2026-12-20
priority: P1
cost: H
design: true
---


## Finding (2026-12-20)

From the moving-corner scope measure: branch
`embed/moving-corner-scope-measure` @ `436c2b93c9`,
`moving-corner-measure/README.md` (tables), `results.tsv`, `table.md`,
`instrument5.patch`. Gate `test` env, ε 1e-9, budgets 40 / 65,536,
`Sym<Interval>`, with the test-only order-zero switch on (`CAD_ORDER_ZERO`,
`embed/round-hole-notch-measure`'s instrument4). The switch clears the corner's
order-zero read, which stops these asks first without it.

**The family.** The PR 9639 reviewer's V-notch plate: `[0, 3] × [0, 2]`, its
top edge notched to a tip moving with `t`. Tips:
- `Down` at `(1.5, t)`;
- `Corner` at `(3 − t, t)`;
- `Right` at `(3 − t, 1)`.
It is extruded and clear at every member. Leaves: `t ∈ [0.45, 0.55]`,
`[0.4, 0.6]` and their halves, three tips, 18 asks.

**What refuses.** 17 of 18 (only `Down [0.5, 0.55]` is Embedded). Sixteen of
the seventeen split at the departure as `depA`: a face not presented, 55k to
78k such splits per ask against 0 to 10k `depB`. The face is the cap (`1v1`,
`2v1`), and the reading that refuses it is the two-line corner's cone frame in
`present_plane` (`crates/topo/src/injective.rs`, the `cone` closure of its
`pieces`, at the notch's corner):
- tip `Down`: `positive((1 − x)·l)` ("short of the edge's far end") is not
  decided. Bucketed, `x` reads about one unit wide (`l ≈ 1.5`) in cap cells
  `1e-2` to `1e-1` across;
- tips `Corner`, `Right`: the frame's coordinates do not certify, 36k to 41k
  per ask on `1v1` and 23k on `2v1`.

`needs_smaller` returns `Local` 1.1M times over the 18 asks; its shared-edge
arm never fires. The seventeenth refusal (`Down [0.45, 0.5]`) is `depB`: the
corner's two axes depart to different sides.

**Cells against the motion.** The refusing cap cells end at about
`0.05–0.09 × 0.03–0.14` in the chart. The tip moves `Δt` (`Down` along `y`,
`Right` along `x`) or `√2·Δt` (`Corner`), 0.05 to 0.28 over these leaves. The
cells stop at or below the motion, where each holds the vertex at some members
only. Halving does not reach a cell that presents.

**Why.** The cone frame reads the cell against the corner's vertex `o`, its
edges and its ray, each lifted as a separate enclosure of the moving corner.
The cell's coordinates in that frame are then as wide as the corner's motion
over the frame's lengths, compounded.

**The design question** (`design: true`): two readings could present it.
- A presentation whose coordinates are read jointly through the family's
  expression, as the pair chart does.
- One that admits a cell holding the vertex at some members only.
They promise different things, and this row does not choose.

**Not the order-zero read.** These leaves are past it. Zeroing the corner's order-zero value is not what refuses them:
- on the line plane at S2's reach (whichever edge presented the corner), it clears round-hole asks 11 and 17;
- the V notch and the slot floor at `± 0.0005` / `± 0.001` need it on the vertex-alone plane too (S2 ∪ S3; S2 alone leaves them refused);
- none of those switches clears the `± 0.05` / `± 0.1` leaves here, measured with the full switch.

Measure branch @ `c0ecaaeb46`, `moving-corner-measure/README.md`.

## Re-measured on main (dispatched 2026-12-22)

`embed/moving-corner-remeasure` measures this again after PR 9706, with no test-only switch (brief `briefs/measure-moving-corner-after-part2.md` on `embed/w3-briefs`). The numbers above predate that PR. The design question goes to designers with the new ones (EMBED orchestrator)
