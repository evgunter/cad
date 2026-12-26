---
id: a-refused-corner-costs-eight-times-more-past-the-depth-floor
kind: issue
title: A corner refused within the band costs eight times more since the injectivity question splits past the depth floor
status: open
opened: 2026-12-24
priority: P1
cost: M
refs: [10274]
---

Found by SECTARMS on PR 10186, whose hosted run had topo's
`tongue_rows::{at_f64,at_interval}::rows::the_far_corner_a_band_short_is_refused_and_a_band_past_is_embedded`
past the 1.0 s bar.

## Which merge

Halving main's first-parent merges between `b1b9779bc` and `0b001529b`,
the f64 row alone, the fastest of five, CI's profile, ε 1e-9:

| main at | seconds |
| --- | --- |
| `b1b9779bc` | 0.23 |
| `21523eaf2` | 0.18 |
| `99f141d99` | 0.18 |
| `cc6f6e928` (PR 10274) | 1.47 |
| `0d9424f77` | 1.52 |

## Cause

`FINE_SPLITS` in `crates/topo/src/clearance.rs`: the injectivity question
may take 2,048 splits past the depth floor, of cells still wider than
16 ε (`Walk::split`, `Fine::of`). The row asks two bodies. Measured at
`a8726a0f7`, the count set to 0 against as shipped:

| body | splits at 0 | splits as shipped | verdict |
| --- | --- | --- | --- |
| far corner 9 ε over its neighbour | 101 | 1,171 | refused, both |
| far corner 11 ε over | 17 | 17 | embedded, both |
| the row, one run | 0.17 s | 2.20 s | |

So all of the cost is on the body that refuses. Its corner stands within
the band, `Kε` with `K` = 10, so it has to be refused, and the splits past
the floor buy it nothing. PR 10274 states the trade ("A body that no finer
cell can prove costs more before it refuses") and has a table of such
bodies, up to four times slower. This row is not in the table, and its
factor is eight.

Not traced: which pairs the 1,070 further splits are of, and whether one of
them reads the 9 ε gap as within the band before the splits run out.

## Not this

editor-core's
`a_rerun_asks_again_only_what_changed::two_halves_of_one_split_land_again_deciding_nothing`
was suspected of the same cause. It costs the same with the count at 0:
2.04 s against 2.02 s at `a8726a0f7`, the fastest of five each. The row is
new with PR 10305 (`f4cfdbb86`), after PR 10274, so it was not slowed by it.

## Done when

A body refused for a gap within the band costs about what it did at
`99f141d99`, with no certificate of PR 10274's lost, or the trade is kept
for this case on purpose and this row says so. Either way the two tongue
rows are timed again, and come off the slow list if they are under its bar.

## Read 2026-12-26 (nothing run)

Does the walk stop early for a gap that the band already decides? Not in the rule for splits past the floor. `Walk::split` and `DepthLimit::of` (`crates/topo/src/clearance.rs`) go on by two things alone: `fine.left > 0`, and the cell's enclosure being wider than `Fine::wider_than` (16 ε). Neither reads a distance.
The first split past the floor already records the refusal it would give (`depth_refusal.get_or_insert_with`, on `Taken::Past`). `FINE_SPLITS` is one count for the whole question and not per pair.
Next step: find which pairs take the 1,070 splits, at `Taken::Past`, and whether a distance read there is within the band. Still not traced here.
