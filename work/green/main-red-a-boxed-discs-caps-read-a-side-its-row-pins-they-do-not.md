---
id: main-red-a-boxed-discs-caps-read-a-side-its-row-pins-they-do-not
kind: issue
title: main red: a boxed disc's caps read their side at 1e-2, and its row pins that they do not
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11361
---

`sweep`'s
`an_aimed_ray_over_boxed_door_bodies::the_circle_verbs_disc_of_boxed_radius_is_admitted_and_read`
is red on demand: on main at ε 1e-9, and at 1e-6 and 1.37e-12 where it was run on
PR 11018's branch over main. It pinned that over a radius of `0.7 ± 1e-2` and
wider no face's own aim reads a side. Its own doc said that this was no
requirement, and only what the aims did.

**What gave the reading.** PR 11138 (`03d01438f6a`), which asks first whether a
line stands clear of a cylinder wall. At its merge the two caps' aims read `Out`
at `1e-2` and `0.05`; at its first parent, and on both sides of PR 10525, all four
are set aside. Found by running the row at the merges between.

**The reading is right.** `Out` is the side that every disc of one radius in the
box reads at the same aims, five to a box.

**The cure.** The row pins what each aim reads at each width, caps and walls
apart, and holds the box's readings to its members'. A gain turns it red again,
to be pinned once it is shown to be every member's side.
