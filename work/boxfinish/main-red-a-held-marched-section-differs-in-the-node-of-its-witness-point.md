---
id: main-red-a-held-marched-section-differs-in-the-node-of-its-witness-point
kind: issue
title: Main red: a test-build Boolean over a box panics 'a held value differs from the one derived again' on a marched section, whose witness point is a new node at each derivation
status: closed
opened: 2026-12-25
closed: 2026-12-26
priority: P1
cost: E
pr: 11700
---


`topo::kept_reading::Kept` compares a held section with the one derived again by their `Debug` text.
On a section that is marched, the texts part first at the symbolic node id (`geom_core::sym`'s `SymId`)
of the section's witness point. The enclosures printed beside the ids are the same. The point's
coordinates are no expression in the parameters, so each derivation gives them a new node (inferred from
the ids, not read in the code that makes them).

**Pose**, the shortest of nine that panicked, 24 to 35 s unoptimised: two rods of length 3 crossing at
right angles at their middles, radius 0.5 and p = 0.3 ± 1e-3, subtract, unite or intersect, through
`editor_core::drive::drive` at `Sym<Interval>`, ε 1e-9. There are twelve such differences in it.

**Measured** 2026-12-25 on main `dd5bc9d18e`, which holds PR 11105. With the check switched off the same
drives run to their end. PR 11182, which came after, checks a held reading once and not at each ask, and
its comparison is still the text. The pose was not run on a main that holds it.

It is a third cause of the panic that two closed rows had:
`work/green/main-red-a-held-section-is-compared-with-its-proved-again-mark.md` (a test's own mark) and
`work/green/main-red-a-held-value-differs-from-the-one-derived-again-in-three-slow-rows.md` (the number of
a deferred zero). A release build has no comparison, so for this cause no reader gets another answer.

**Owed**: nodes that a derivation makes afresh are left out of what the two are compared by, or are the
same at each derivation, and a row runs this pose.

## The cause, and the cure (2026-12-25)

**Cause.** The inference above holds. A value with no expression is named by
the mint scope it is made in and its ordinal there (`geom_core::sym::mint`).
The check derived again in a scope of its own, so every such value got
another name, and so did every expression over one. It is not marched points
alone: every value that `Sym` mints without an expression is named so. The pose panics on
main `694a6dc3d38`, which holds PR 11182, in 47 s.

**Cure.** `geom_core::k_stats::replay_or_derive` owns the whole check. In a
symbolic session a test build derives a second value beside the held one, in
a scope that gives its names back, and a later ask derives a third in the same
scope. The two are then compared name for name, so no name is left out of the
comparison and none is matched to another. The decisions are still held to the
held value's own. Outside a session nothing is named by a scope, and the held
value is compared itself, as before.

**What it does not see**: a held value that already differed from the one
derived beside it.

**Rows.** `two_crossing_rods_are_cut_over_a_box_with_the_check_on`
(`editor-core`, slow set, 33 s) runs the pose. In `topo::kept_reading`,
`a_held_reading_with_a_minted_unknown_is_the_one_derived_again` and
`a_held_reading_whose_unknowns_stand_otherwise_is_refused`.
`two_crossing_rods_subtract_and_intersect_at_sym` (`sweep`) runs two rods with
no box.

**Cost**, in test builds alone: the second derivation took 0.6 % of the time of
`topo`'s fast set and 0.8 % of `sweep`'s, measured while it was made outside a
session too.
