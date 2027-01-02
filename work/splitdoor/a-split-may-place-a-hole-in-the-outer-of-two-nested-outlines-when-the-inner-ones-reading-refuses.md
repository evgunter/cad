---
id: a-split-may-place-a-hole-in-the-outer-of-two-nested-outlines-when-the-inner-ones-reading-refuses
kind: issue
title: A split places a hole in the outer of two nested outlines, without a word, where the reading against the inner one is refused
status: closed
opened: 2027-01-02
closed: 2027-01-02
priority: P2
cost: E
---

`nest` (`crates/topo/src/splitting/section_loops.rs`) gives each hole of a
section to the innermost outline that encloses it. Its `encloses` answers `true`
where `point_in_loop` reads `In`, and `false` for everything else, a refusal
included.

Alone, a refused reading leaves the hole unplaced, which the caller is told. Where
outlines are nested, it may not. Take an outline `A` with a hole, an island `B` in
that hole, and a hole `h` in `B`. If the reading of `h` in `B` is refused and the
one in `A` is `In`, `A` is the only encloser that `nest` knows of, and `h` becomes
a hole of `A`. The split then answers a body with its faces' rings wrong, and says
nothing.

Found by reading, in the review of PR 12444 (its NOTE 6). It is older than that PR,
which makes such a refusal rarer: a corner up to ε off the split's plane no longer
refuses the loop. No body is known to reach it. A refusal needs a point of `h` in
the band of `B`'s boundary, a loop off the plane, or a carrier that the walk
cannot read.

**What would show it:** a row that hands `nest` the three loops with the reading of
`h` in `B` refused, for example with `h`'s anchor in the band of an edge of `B`. It
must come back in `unplaced`, and today it comes back in `A`'s region.

Done when a hole with any refused reading against an outline that may hold it is
left unplaced, or its caller refuses by that reading, and the row above holds it.

## Closed (2027-01-02)

Reproduced as the row describes, by a side of `h` in the band of a side of `B`: `h` came back in `A`'s region.
Now `section_loops::holds` answers that an outline holds the hole, that it does not, or that it is not decided,
and one outline that is not decided leaves the hole unplaced. A point of the hole decided outside an outline
still says that it is not held, whatever the rest of the reading left open. Held by
`a_hole_not_read_against_the_inner_outline_is_not_placed_in_the_outer`.
