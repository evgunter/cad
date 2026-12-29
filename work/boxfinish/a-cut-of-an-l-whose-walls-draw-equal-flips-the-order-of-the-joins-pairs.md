---
id: a-cut-of-an-l-whose-walls-draw-equal-flips-the-order-of-the-joins-pairs
kind: issue
title: A cut of an L whose walls draw equal certifies on no leaf. The join orders two germ pairs by the difference of their chords, and the order turns though the body does not
status: closed
closed: 2026-12-25
opened: 2026-12-25
priority: P1
cost: M
---

Found driving PR 11024's sketches past the extrusion, read on its branch at
`1dd80bc37b`.

**The document.** The L `(0,0) (2,0) (2,1) (x,1) (x,2) (0,2)`, `x = 1 + s`,
extruded 1 m, its lower half cut off by a slab, `s = 0 ± 1e-3`. It builds at
`f64` at both ends, the quarters and the middle. Over the box no leaf of 12
certifies: 10 are refused as a flip of `topo::GermJoinRead::Nearest` and 2 on
budget. With the wall at `x = 1.2` it certifies in one leaf.

**The reading.** `boolean::join::first_pair` commits one of a round's germ
pairs, the nearest by its chord (`nearest_sign`), through `argmin_decided`. At
`x = 1` the shelf and the wall are the same length, so which of their two pairs
is the nearer turns inside the box, and the cut body does not change.

Where the round is all mutual, `first_pair`'s doc proves that the matching is
the same whichever pair goes first, and passes `FreeOf::Band`. The order is
still decided, and its verdict stands on the node. **Not checked**: that these
rounds are all mutual.

**Also stopped by it**, at the same box: the L by its shelf, by both, and
turned by the 3-4-5 angle; the T by its stem's width and by its place; the U by
its slot's width and depth; a two-tread step; a cross by its arm's width; and
a plate with a square hole, by one side of the hole.

**Done** when the L certifies after the cut wherever nothing else stops it,
with a row that is red without the cure; when each round that is not all mutual
still refuses what it refuses now; and when the two other callers that tell
`argmin_decided` their order is free (`link.rs`, `FreeOf::Ties`; `shell.rs`,
`FreeOf::Band`) have each a verdict on whether they record an order that their
own argument calls free.

## Read 2026-12-26 (nothing run)

**Why the order stays on the record though it is free.** `argmin_decided` (`crates/geom-core/src/ladder.rs`)
splices every *decided* comparison live, whatever `free_of` says. `FreeOf::Band` reaches the record only through
the undecided pairs, which it supersedes. So in an all-mutual round of `first_pair` a turned `Negative` /
`Positive` is live, though that function's doc argues that the matching does not rest on it.

**The two other callers:**

- `link.rs` (`FreeOf::Ties`, the nearest incoming ray by turn): the argument frees a tie alone. Which ray is the
  nearest does decide the sector's end, so the order as a whole is not free. But every pair is compared, so with
  three or more passes the order of two that are both farther than the least is live too, and the pick does not
  rest on it.
- `shell.rs` (`FreeOf::Band`, `ShellRead::MovedWallOrder`): the argument frees the pairs in band alone. The sorted
  heights are then paired by `chunks_exact(2)`, so a decided order does decide the intervals. It is not free.

**Next step:** a cure in `argmin_decided` for every `FreeOf::Band` caller would take a needed order off the
shell's record. The join's case (free of the whole order) is a different claim from the shell's (free in band),
and no `FreeOf` variant says it today. Whether the L's rounds are all mutual is still not checked.

## Closed (2026-12-25)

**A round that is all mutual compares no two pairs**: the pair met first goes (`join::first_pair`), as the theorem allows. A round that is
not still orders its pairs by the chord, and refuses a tie.

**Checked**: over topo's fast set at `f64`, 686 joins were matched both ways. Every matching is equal, none refuses under one order only,
and 329 commit in another order. All of their 4,479 rounds are mutual. `mutual` turns only on the record: it is read off each germ's
nearest partner, whose comparisons are recorded.

**The surgery had to be freed of the order first**, or three bodies that built would have refused: `a-ring-that-any-but-its-longest-segment-closes-is-refused-by-readings-of-the-closing-chord`.

**The two other callers that say their order is free** each record more than their answer: `the-nearest-incoming-ray-records-the-order-of-the-turns-that-lose`.

**One more document**: this L with its inner corner filleted at 0.2 certifies at ±1e-5. At ±1e-3 its drive runs out of memory first:
`a-loops-edges-left-unread-over-a-box-start-a-search-that-takes-gigabytes`.

**Of the documents above, eleven certify in one leaf at ±1e-3**: the L by its wall, its shelf, by both, turned, and with its wall at 1.2; the
T by its stem's width and place; the U by its slot's width and depth; the step; and the cross. Two stop at something else:
- the C with level lips: 10 of 12 leaves, `a-corner-crossing-a-side-faces-plane-away-from-the-face-refuses-the-leaf-that-holds-the-crossing` (ATTEMPTS);
- the square hole by one side: none, a flip of `topo::LoopRead::OnPolygon` in the search for a point inside a face, the third rung of
  `stands::ladder`.
