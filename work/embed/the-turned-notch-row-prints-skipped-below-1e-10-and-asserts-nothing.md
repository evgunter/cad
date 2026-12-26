---
id: the-turned-notch-row-prints-skipped-below-1e-10-and-asserts-nothing
kind: issue
title: the turned notch's thirtieth-of-a-band row prints SKIPPED and returns below ε 1e-10, asserting nothing there
status: open
opened: 2026-12-17
priority: P3
cost: E
---

Found by R1's delta-3 review of `embed/near-run` (PR 8408), in a note.

`crates/topo/src/revolved_notch_bodies/rows.rs:572`, `the_turned_notch_whose_rim_is_a_thirtieth_of_a_band_over_its_plate_crosses`. Below ε `1e-10` the row prints `SKIPPED …` and returns, asserting nothing there.

This is the class fix pass 3's item 2 removed from its sibling, `a_proved_crossing_outranks_a_refusal_the_asks_hold`. That row now asserts, under 1e-10, the crossing the walk meets first, `P` against `T`.

The row is EMBED's: it came in with `03f5c5884e` ("embed: the notch whose rim stands inside the band is pinned in every pose …"). Its turned notch crosses at `P` against `stepR` from 1e-10 up, and below that the walk meets `P` against `T` first. `a_notch_whose_rim_stands_inside_the_band_over_its_plate_is_refused_in_every_pose` pins that reading, but in the slow set.

**Owed.** Assert what the row reads below 1e-10 (`Crosses` at `P` against `T`, as the hold row does), or move that ε out of the row with the reason, and drop the print.
