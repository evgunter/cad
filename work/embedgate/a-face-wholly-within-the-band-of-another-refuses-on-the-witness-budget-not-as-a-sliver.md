---
id: a-face-wholly-within-the-band-of-another-refuses-on-the-witness-budget-not-as-a-sliver
kind: issue
title: A face wholly within the band of another it shares both long edges with is refused on the witness search's cell budget, not as within the band
status: open
opened: 2026-12-23
priority: P2
---

## Finding

Where every part of a face reaches what it shares with another,
`part_distance::ask` looks for one point of it clear of the other
(`a_point_clear_of`), and refuses where there is none. A slice of a drum
1e-5 deep, asked at a stated band of 2e-5 to 2e-4, has none. The search runs
out of cells before it can say so: the pair refuses
`Budget { WitnessCells { 4096 } }` where `Sliver`, "wholly within the band",
is the answer.

The refusal is right and its reason is not: a caller is told that a budget
ran out, where the face is too thin to be told from the other.

`crates/sweep/tests/a_sliver_between_shared_edges_is_embedded.rs`
`a_slice_wholly_within_the_band_is_refused` pins it.

## What would settle it

`Whole::WithinBand` wants every cell of the face shown within the band. Both
faces of a slice bow by the second order of their width, so a bound from
above on a cell's distance to the other face, read off the pair's bend,
would answer at the root. Not traced: which bound the search uses today, and
how fast it narrows.
