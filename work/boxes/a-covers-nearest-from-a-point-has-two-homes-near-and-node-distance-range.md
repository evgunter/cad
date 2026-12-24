---
id: a-covers-nearest-from-a-point-has-two-homes-near-and-node-distance-range
kind: issue
title: A cover's nearest from a point is read in two homes, geom cover's Near::from and Node::distance_range, kept in step only by test rows
status: open
opened: 2026-12-05
priority: P3
cost: E
refs: [the-embedding-question-reads-tier-3s-class-and-the-pairs-extent-from-the-verdict, ring-paths-conic-arc-floor-is-a-second-spelling-of-the-covers-near]
---

## What is there

`geom`'s `cover.rs` reads a cover's nearest distance from a point in
two places. `Node::distance_range` (through `Piece::distance_range`) is
the cover's own reading. `Near` (`Near::of`, `Near::from`), which
`Pieced` holds beside each cover (`held`, `held_near`), takes what no
point moves once and reads the near end again:

- a net (`Piece::Net`) at its world box, `box_range(..).0`, beside
  `Piece::distance_range`'s `Net` arm;
- an arc held through its points (`Piece::HeldArc`) at its four chords
  and their bulges' lengths (`chord_near`), beside `HeldArc::range`;
- a meet and a hull by folding their operands' nearest with `max` and
  `min`, beside `Node::distance_range`'s `Meet` and `Hull` folds.

Any other node falls to `Near::Node` and reads `Node::distance_range`
itself, so a new `Piece` or `Node` variant compiles and reads through
the one home. What compiles without the other is a change to one of
the four arms above: the `Net` or `HeldArc` near end, or the meet's or
hull's fold, edited in `Node::distance_range`/`Piece::distance_range`
and not in `Near` (or the reverse). Nothing in the types ties them.

## What keeps them in step

Test rows only, each comparing the pieced reading with the
cover-by-cover one bit for bit:

- `geom` `cover::tests::a_curves_pieces_read_as_each_pieces_cover_does`;
- `geom-brep` `extent::tests::a_pieced_locus_reads_each_stations_distance_as_its_covers_do`
  (fixed carriers) and `extent::locus_fuzz::a_pieced_locus_reads_random_stations_as_its_covers_do`
  (random carriers and spans);
- `sweep` `self_intersection_proves_injectivity::tier_3s_kept_runs_are_the_runs_read_cover_by_cover`.

No reader is known to disagree today: the random row compared about
100,000 `f64` and 22,000 `Interval` runs at `CAD_FUZZ_EFFORT=50` on two
seeds with none different (2026-12-05). Hence P3.

## The fix

One home per arm: the `Net` and `HeldArc` near ends and the two folds
written once, as functions over what `Near` prepares, and
`Piece::distance_range`/`Node::distance_range` reading their near end
through them (or `Near` built from the same functions), so the two
cannot be edited apart. Values unchanged; the rows above stay as the
pin.

## 2026-12-24 — one of the four arms has one home

`Node::distance_range` and `Piece::distance_range` are gone: a cover's
nearest is `nearest_from`, of its own walk (`Node`, `Piece`), and its
farthest is `farthest_from`. An arc held through its points is read from a
point by one function, `held_arc_nearest` (its chords, and its ellipse's
gauge joined to them), from `HeldArc::nearest_from` and from
`Near::Chords`. A net is still matched to its box in both homes, and the
meet's and the hull's folds are still written twice.
