---
id: main-red-three-tilted-cut-rows-and-two-revalue-rows-moved-on-12-24
kind: issue
title: Main red (slow set): three rows of the tilted cut's door and two revalue rows moved off their pins on 2026-12-24
status: open
opened: 2026-12-24
---


Five slow rows of `editor-core` fail at the default ε on main at `0f6203ce1e`,
run alone from a clean checkout. All five say the same, to the digit, on
PR 10675's branch, where they were met.

| row | pinned | read |
|---|---|---|
| `a_tilted_cut_is_read_through_the_door_interval::where_the_door_carries_the_cut_to_the_subtract_each_leaf_certifies_or_parts_there` | the ± 0.05 leaf parts, `(0, 1)` | it certifies, `(1, 0)` |
| `…::the_tilted_cuts_certified_set_ends_short_of_its_real_change` | four leaves of ± 0.4 part at the subtract | none does |
| `…::review_the_cuts_root_leaf_parts_at_the_subtract_its_volume_check_decided` | the leaf's subtract stops short of the witness's 32 `topo::VertexFaceRead::Plane` | it decides all 32 |
| `revalue_corpus::revalue_boss_union_apart_to_its_parting` | `(3020, 2607)` | `(3014, 2205)` |
| `revalue_corpus::revalue_plate_param_apart_to_its_parting` | `(4471, 5433)` | `(4471, 5425)` |

The first three are better answers, and the pins are to be read again.

**When.** The three passed at PR 10675's commit `24c96acb585`, on an older main.
On main's `772898a893` merged into it the three failed, and `boss_union` read
`(3014, 2211)` there, while `plate_param` passed. Not bisected. PR 10267 (a pair
that validation reads clear leaves no record) merged after that commit, so it
is not the cause of the three; it may be what moved the last two again.

**The two moved again, and a third with them.** On main at `15dcfae8ff8` (the
lane of PR 10875, from that commit's own tree) `boss_union` reads
`(3032, 2205)`, `plate_param` `(4493, 5425)`, and `revalue_cut_cylinder`
compares 3118 where 3114 are pinned. The last passed on main at `f5fdd8adbf5`
(21:30Z), so what moved it is one of the seven merges with kernel code after
that: PRs 10779, 10861, 10830, 10862, 10738, 10791, 10458. Not bisected.

**The `revalue` rows are green again (2026-12-25).** `boss_union` and
`plate_param` apart, and `cut_cylinder`, pass at the default ε on main at
`b3aac4e1447` (PR 10920's run): PRs 10841 and 10900 read their pins again. The
three rows of the tilted cut still read as in the table. They are what is left.

Done when they are green on main, or pinned to a row that says why they are
right.

**The three were red earlier.** They already fail on main at `5240462bdac`, the
commit before PR 10459's merge, so what moved them merged before it.
(REACHHOLD, 2026-12-25; run locally at the default ε, `opt-level` 1.)

**A fourth row** (PERF, 2026-12-29).
`a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_at_narrow_widths_certifies_whole`
is red on main at `1e0d0553fc` and in the nightly of 2026-12-29 (run
52457101177), default ε: with the door shut, at ± 0.025, 1 of the 8 side reads is
on a later aim, where none is pinned. PR 11250's branch reads the same.
