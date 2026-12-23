---
id: a-moving-two-line-corners-cone-frame-reads-its-coordinates-as-separate-enclosures
kind: issue
title: A two-line corner that moves across a family reads its cone frame's coordinates as separate enclosures, so its face is not presented in cells at the motion's scale
status: open
opened: 2026-12-20
priority: P2
cost: H
design: true
---


## Finding (2026-12-20)

From the moving-corner scope measure: branch
`embed/moving-corner-scope-measure` @ `436c2b93c9`,
`moving-corner-measure/README.md` (tables), `results.tsv`, `table.md`,
`instrument5.patch`. Gate `test` env, ε 1e-9, budgets 40 / 65,536,
`Sym<Interval>`, with the test-only order-zero switch on (`CAD_ORDER_ZERO`,
`embed/round-hole-notch-measure`'s instrument4), on a head before the moving
corner's part 2 (PR 9706). **Read "Re-measured on main" (2026-12-22) below first**:
it has the numbers with no switch, and corrects what this section says is the cause.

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

**Cells against the motion** (as measured then; there is no such floor, below). The refusing cap cells end at about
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

**Not the order-zero read** (before part 2, which now reads the corner off its
separator's anchor with no switch). These leaves are past it. Zeroing the corner's order-zero value is not what refuses them:
- on the line plane at S2's reach (whichever edge presented the corner), it clears round-hole asks 11 and 17;
- the V notch and the slot floor at `± 0.0005` / `± 0.001` need it on the vertex-alone plane too (S2 ∪ S3; S2 alone leaves them refused);
- none of those switches clears the `± 0.05` / `± 0.1` leaves here, measured with the full switch.

Measure branch @ `c0ecaaeb46`, `moving-corner-measure/README.md`.

## Re-measured on main, no switch (2026-12-22)

`origin/main` @ `633d28b700`, with part 2 in it. Branch
`embed/moving-corner-remeasure`, `moving-corner-remeasure/README.md` (every table,
the harness, `results.tsv`). Gate `test` env, ε 1e-9, 40 / 65,536,
`Sym<Interval>`. The verdicts are of a tree with nothing in the certificate touched.

**The 18 asks: 17 still do not embed.** 12 refuse: 9 at the pair budget, and the
three `[0.4, 0.6]` as `BandGap`. 5 are killed for memory (over 8 GB:
`Down [0.4, 0.5]`, and `Right` `[0.45, 0.55]`, `[0.45, 0.5]`, `[0.4, 0.5]`,
`[0.5, 0.6]`), in the crossing search
(`the-crossing-proofs-search-runs-away-in-memory-over-a-family`).
`Down [0.5, 0.55]` is Embedded, 198 splits. All 36 point members asked (every
leaf's ends and middle among them) are Embedded.

**No one width turns them.**
- About the refusing leaves' middles the widest that embeds is `± 0.0021` to `± 0.0297`:
  a motion of 0.4% to 3.8% of the shorter notch edge.
- The verdict is not monotone: `Down [0.4688, 0.53]` embeds and
  `[0.4688, 0.4999]` inside it refuses.
- It depends on where the tip stands. Beside `t = 0.5` (`Down`), a family as wide
  as its gap to that position refuses, and one a quarter as wide embeds, at a gap
  of 1e-3 and of 1e-6 alike. A family 1e-6 wide refuses there. Tiled at 0.0025
  over `[0.4, 0.6]`, 4 of 80 do not embed for `Down`, 4 for `Right`, 0 for `Corner`.

**What stops a refusal is two failures together, and the cone frame is one of them.**
Of the refused cells replayed at members, every one certified there is certified
with one face's own plane as the separator (2,080), or holds none of a face (158);
none by a plane through the shared cell. That arm needs one face presented.
1. *That arm, over the family*: the other face's side is not read as lying on the
   plane. It lies on it at every member (`4e-15` to `1e-12` wide); the family reads
   0.08 to 0.38 (medians). The width is all lost correlation.
2. *The corner's face is not presented*, so no plane through the shared cell is
   asked: the cone frame, its ray, or an edge's span. In `Down [0.45, 0.5]` both
   faces are presented and the planes do not part them (65,325 splits).

In the cells traced the cone frame's width is mostly lost correlation too. Its
determinant, `Down [0.45, 0.55]`: `[-1.50, -0.077]` in the kernel,
`[-0.814, -0.767]` over the members, `[-1.36, -0.216]` by the same formula on the
tightest separate enclosures. The edge's span is about half member spread.

**Most refused pairs are near the shared cell at no member**: 262 to 395 of the
354 to 402 sampled in each of six families. The edge or vertex meets both cells
through its enclosure over the family alone.

**Who asks it.** Outside tests, a shell's cavity gate and
`editor_core::clearance::self_intersection`, whose callers are all tests. Neither
posed a moving two-line corner in an instrumented run of `editor-core`'s 486 tests
that drive a box. The at-rest gate does not ask it on main yet
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`); had it, 339 of its 606
`Sym<Interval>` asks there would hold one, its spread over its shorter edge 4.8% at
the median and 21% at the 90th percentile.

**Do the documents we have need it? Almost never** (2026-12-23, section 6 there). The
at-rest gate's asks over a moving two-line corner, run at full budget on the 14
`editor-core` tests that pose any: 551 of 564 embed with the read door as shipped, at
spreads up to 22% of the shorter edge. 13 refuse: 4 by this cause, one by another
departure reading, 8 by the part ask
(`the-part-ask-over-a-family-refuses-a-leaf-whose-halves-embed`). All embed within
three halvings of the leaf, and none is a leaf the drive certifies.

**P2, and no design yet** (2026-12-23). The documents' own leaves embed, or their pieces
do, so what is left is made-up families. By its code the drive answers a gate refusal by
halving the leaf; that was read, not run, so
`work/embedgate/the-at-rest-gate-certifies-embedding.md` checks it when it asks the
question of these leaves. If a document's leaf then refuses at the drive's depth limit,
this is a P1 again.
