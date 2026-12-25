---
id: main-red-the-vessels-lane-parity-does-not-end-since-a-path-reads-each-edge-clear
kind: issue
title: Main red: the vessel's lane parity, 99 s before PR 10902, does not end in over an hour
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
---

`the_lanes_record_alike_at_the_nominal_interval::vessel` (`editor-core`, slow set),
run alone or beside one other job, `ci` profile, default ε:

| Tree | Time |
|---|---|
| main `bdf3800aa9`, the first parent of PR 10902's merge | passes in 99 s |
| main `4ab56f77a9`, that merge and a rendered board | stopped at 425 s, not ended |
| PR 10503 at `a4fc405a80`, which has the same main in | stopped at 1,049 s, and at 4,561 s in a longer run, not ended |

`a_zero_width_replay_records_alike_with_the_read_door_open_or_shut_interval::vessel`
was stopped on that main past 8 minutes as well. It was not timed on the parent.

Three stack samples of each process, all alike: `topo::region`'s `Leg` asks
whether an edge's cover stands clear of it (`past_twice_the_band`, over a
`SphereRegionRead`), and the time goes to the symbolic tier's `powi_form`, in
polynomial gcds and exact divisions, under `decide_sign`. PR 10902 added that
clearance. How many such questions are asked, or how long one takes, was not
measured.

**Done** when both rows end in the time they took before.

**Taken by SECT** (2026-12-25), whose PR 10902 it is: `sect/clearance-ends`.
The nightly of 2026-12-25 stops both rows at 1,800 s as well, and
`a_zero_width_replay_of_the_slowest_witnesses_records_alike_interval::die_composed_tour`
beside them, which the nightly before it did not.
