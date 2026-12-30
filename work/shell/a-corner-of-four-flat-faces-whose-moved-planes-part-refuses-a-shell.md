---
id: a-corner-of-four-flat-faces-whose-moved-planes-part-refuses-a-shell
kind: issue
title: A corner where four flat faces meet refuses a shell, where the walls would split it
status: open
opened: 2026-12-30
priority: P1
cost: H
---

A block of 60 by 40 by 30 with its foot cut back all round up to a height of
13.26, and a slot in one side whose floor is at the same height: at the corner
where the slot comes out over the foot four planes meet. Moved in by a wall of
3.65 they share no point any more, and `topo::shell` refuses with
`TogetherCorner`, "the planes meeting here do not concur after the offset". Every
wall has room, by the grid that counts the hollow
(`sweep::test_support::cut_block`): the hollow has two corners and a short edge
there.

To do it the door would have to mint that edge, as a draft would for
`a-draft-that-would-split-a-corner-of-four-faces-refuses` (NEWVERBS).

It is the refusal that sound cut blocks meet most. Of 642 shells asked by the
random row `cut_blocks_shell_to_the_grids_volume`
(`crates/sweep/tests/a_slots_air_is_no_wall.rs`), 81 refused `ChartSenseMixed`,
and in every one of 540 such refusals that the review of PR 12362 took apart, a
corner's moved planes do not concur: the slot comes out at the foot. A floor
level with a foot on one surface shells where it has no such corner. So
`shell-refuses-a-finished-body-wearing-one-chart-both-ways` alone would not
serve them.

The row excuses it by both names, and met `TogetherCorner` itself once in some
240 shells, at `CAD_FUZZ_SEED=0xa4f93c0e392f9134 CAD_FUZZ_EFFORT=20`.
