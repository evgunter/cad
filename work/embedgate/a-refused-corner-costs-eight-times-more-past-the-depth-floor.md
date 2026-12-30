---
id: a-refused-corner-costs-eight-times-more-past-the-depth-floor
kind: issue
title: A corner refused within the band costs eight times more since the injectivity question splits past the depth floor
status: closed
opened: 2026-12-24
closed: 2026-12-28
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

## What the walk does now (2026-12-28)

**The further splits were of pairs that could not help.** One pair of cells left open at 16 ε refuses the whole question, and nothing answers for it afterwards. The walk cut every pair a level at a time, so all the others were cut as fine before the first of them was refused. The 2,048 are one count for the question.

**One pair of cells is now taken down first, after each two faces have taken 256 splits past the floor level by level** (`FINE_BY_LEVEL` in `crates/topo/src/clearance.rs`). Taken from the first split, the order loses crossings: the walk comes to a pair it cannot settle before it comes to the crossing, and refuses.

**The count is each two faces' own.** A corner's short edge of 60 ε, crossed 6 edges along, takes 130 splits past the floor in its one pair of faces. With two such corners on one face the question takes up to 173. A count of 128 for the whole question loses those crossings, and in some of them which answer is told turned on the order of the faces. The bodies are `near_run_bodies`' `a_crossing_deep_past_the_depth_budget_is_told_in_either_order_of_the_faces`.

**256 loses some crossings, and that is known.** A crossing that takes more in its pair may be told as a refusal, and so may two places verified to coincide. One corner of about 580 drawn at random does: a short edge of 74.087 ε on a triangle takes 294, and is refused. 512 would tell it, and was measured to cost 17% more splits over the refusals that the order is for, with none of them dearer than before. `a_crossing_past_the_splits_by_level_is_told_as_a_refusal` holds the corner.

**It gains nothing where no pair of faces comes to its count.** Questions of 8, 16 and 26 clean corners take the splits that they did.

The questions of topo's and sweep's tests were asked in both orders, and no answer differs. The numbers are in the PR.

The two bodies of this row, `f64`, on main:

| ε | corner | splits before | splits now | past the floor |
| --- | --- | --- | --- | --- |
| 1e-9 | 9 ε over | 1,171 | 365 | 1,069 → 263 |
| 1.37e-12 | 9 ε over | 975 | 363 | 873 → 261 |
| 1e-6 | 9 ε over | 6,431 | 6,431 | 0 |
| all three | 11 ε over | 17 | 17 | 0 |

The 17 are 0 since PR 10464, which asks two flat faces as wholes first; the refused body's counts stand with it.

So the refused body costs 3.6 times its 101 splits at 0, not eleven, and the rest is the 256 on purpose. Both tests stay on the slow list.

**Where the floor is not reached the order changes nothing.** At 1e-6 the time is all above the floor: `a-corner-refused-in-the-band-at-1e-6-is-searched-above-the-depth-floor-for-seconds`.
