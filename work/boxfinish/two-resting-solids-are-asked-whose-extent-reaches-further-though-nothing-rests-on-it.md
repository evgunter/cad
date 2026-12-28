---
id: two-resting-solids-are-asked-whose-extent-reaches-further-though-nothing-rests-on-it
kind: issue
title: Two solids that touch on record are asked whose extent reaches further, though nothing rests on it, so a box over the level is refused
status: closed
opened: 2026-12-28
closed: 2026-12-28
priority: P1
cost: E
pr: 12002
---

Found by the one-variable sweep of the corpus over the deletion of the sweep-leaf switch: `kitchen_sink`'s variables 42 and 44, an x
of the second block's corners. Over ± 1e-4 every member has the nominal's whole record and the same checks, and the assembly's own
finish leaves four readings of `CensusRead::BackstopContainment` open, each exactly ± the width. Main certifies the box only because
nothing in that document takes the assembly.

The four are one margin, read by an instrumented build: the extents of solids 2 and 3 are level in `x`, and one of them slides. The
same gate answers that the one solid is not inside the other on a later axis.

**Cause.** `backstop_instance_containment` (`crates/topo/src/census.rs`) asks its gate of every pair, and then the probe of every
corner of a pair that touches on record, whatever the gate said. Such a pair is also named for its touch, whatever either says. So
nothing rests on the gate there, and what it left open stayed on the record.

**Closed**: the gate is not asked of a pair on record that the probe is asked of anyway. Held by
`census::solids_apart_rows::two_solids_that_touch_leave_nothing_of_the_gate` (`topo`) and
`a_block_clear_of_a_cube_certifies_whole::a_block_that_rests_certifies_as_its_end_slides_past_the_others` (`editor-core`).
