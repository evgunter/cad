---
id: a-cut-by-three-parts-at-rest-is-refused-where-its-uppers-overlap
kind: issue
title: A cut by three parts at rest is refused where two of them overlap over the third, and main builds it in one pose
status: open
opened: 2026-12-29
priority: P2
cost: M
---


Found by the re-read of `atrest/seats-that-share-a-rim`, and run.

**The scene.** A plate `4 × 3 × 1` with square corners. On it two plates 0.5
high with corners rounded by 0.25, over x from 0 to 2.5 and from 2 to 4, so that
the two overlap by 0.5. All three are one `Assemble`, which is the tool of a cut.
The target holds only a slab of the two uppers, 0.2 above the seat and up.

| the cut | main | with the seats on record |
|---|---|---|
| the tool as one `Assemble` | builds, 24.513413 | **refused**: `ToolFuseRefused` |
| by the three in turn | builds, 24.513413 | builds, the same |
| by the `Union` of the three | the union refuses | the union refuses |

The refusal is the union's own: "whether a corner is straight or folds back on
itself is undecided: margin 3.5355e-1 lies past the ambiguity band". It is the
same with the second upper from 1.8, so it is not the two rounds leaving one
point. Without the square plate all of it builds. Where the target holds a seat, main
refuses the cut as well, in turn too.

The order of the parts matters where the uppers only touch, side to side at
x = 2: with the plate first or between them the three build, as one tool, in
turn, and as a union (120.053650 from a block that holds the seat). With the
plate last the union refuses by this sentence, in turn too where the target
holds a seat, and so does the cut by the tool. Main refuses that cut by the
tool in every order, and the union with the plate last as well.

**Why.** Each upper has a seat with the plate on record now, so the cut unites
its tool's parts first (`[topo.cut-material]`,
`crates/topo/src/boolean/nary.rs`), and that union is one the kernel refuses. On
main the seats were undecided, so the tool was taken as it stood. The corner that
it refuses was not traced. `work/cleavetail/uniting-the-two-halves-of-a-split-that-touches-a-bores-rim-refuses-a-corner.md`
has the same sentence of another scene.

**The recourse**: cut by the three parts in turn, which builds in this pose.
The refusal does not say so. It says to reshape a corner.

## Done

When the union of the three builds, and the cut with it.
