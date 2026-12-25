---
id: main-red-a-boxed-lofts-census-and-five-tilted-cut-rows-at-61ddfee
kind: issue
title: Main is red on six slow editor-core rows at 61ddfee: a boxed loft's census and five tilted cuts that expect a leaf to part
status: closed
opened: 2026-12-24
closed: 2026-12-25
pr: 10503
---

Met by `ux/census-log` (PR 10762), which moves none of them: at CI's build
settings and the default ε each fails the same way with that branch's
library code and with main's `61ddfee9bf`'s `product.rs` in its place. They
are in the slow set, which a pull request's checks do not run. What moved
them was not looked for.

All are in `editor-core::all`.

| Row | What it says |
|---|---|
| `a_boxed_lofts_copies_census_as_at_the_nominal::a_boxed_lofts_copies_census_as_at_the_nominal` | the same rails overlap, but the box reports four findings more than the nominal, of a kind that the nominal has none of |
| `a_tilted_cut_is_read_through_the_door_interval::review_the_cuts_root_leaf_parts_at_the_subtract_its_volume_check_decided` | the leaf's subtract decides `VertexFaceRead::Plane` 32 times, as its witness does, where the row wants the two to differ |
| `a_tilted_cut_is_read_through_the_door_interval::where_the_door_carries_the_cut_to_the_subtract_each_leaf_certifies_or_parts_there` | at ±0.05 one leaf certifies where one is pinned as parted |
| `a_tilted_cut_is_read_through_the_door_interval::the_tilted_cuts_certified_set_ends_short_of_its_real_change` | at ±0.4 no leaf parts at the subtract, where four ranges are pinned |
| `a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_at_narrow_widths_certifies_or_parts_at_the_pair_walk` | door open, ±0.05: one certified and none parted, pinned the other way |
| `a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_read_on_a_later_aim_certifies_shut_and_parts_with_the_door_open` | door open, ±0.2: five certified and none parted, pinned three and two |

The five tilted cuts all certify where they are pinned to part, which is
what the unit on the Boolean's pair walk asks for
(`work/attempts/the-booleans-pair-walk-leaves-its-route-on-the-record-so-a-decided-leaf-parts.md`),
so their pins may only be stale. Their sibling
`a_tilted_cut_with_a_pocket_parts_and_is_never_a_flip` is red too, and is
held in
`work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`.

**2026-12-25, measured** on main at `a1af15a715a` with PR 11023 on it, default ε: the boxed loft's row passes, and so does
the tilted cut with a pocket. The other five are red with the messages above, so PR 10731's change to the solid's rays did
not move them.

**Closed by PR 10503**, which re-takes the five tilted cuts: each was pinned
as parted at a candidate that the Boolean's searches read clear, and none
parts now. All pass there in the slow set. The boxed loft's census is still
red on that branch, with the same four extra findings, and is held by
`work/boxfinish/main-red-a-boxed-lofts-two-copies-escalate-four-contacts-the-nominal-does-not.md`.
