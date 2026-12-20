---
id: the-tilted-cut-later-aim-rows-read-every-side-on-the-first-aim-since-the-read-door
kind: issue
title: The tilted cut's later-aim rows read every side on its first aim since the read door
status: closed
opened: 2026-12-20
branch: boxfinish/two-doors-main-red-editor
closed: 2026-12-20
pr: 9649
---


Found by `boxfinish/two-doors-main-red` (PR 9638) while sweeping for rows
that share its cause. Both rows of `editor-core`'s
`tests/a_tilted_cut_read_on_a_later_aim_certifies_whole.rs` (slow set,
nightly only) are red on `origin/main` `3c66131e1`, read locally at
default ε (all opt 0, `RUST_MIN_STACK=64M`: at the default stack an opt-0
build overflows before it reads):

- `a_tilted_cut_read_on_a_later_aim_certifies_whole` (the assertion
  "some side read answers on a later aim"): "±0.2: some side read answers
  on a later aim (113 reads, all on the first)".
- `a_tilted_cut_certifies_whole_at_narrow_widths` (the leaf-count
  `assert_eq!`): "±0.025: the leaves the side read leaves".

**The cause is the one PR 9638 names for the topo and sweep rows.** The
read door (PR 8459; `geom_core::sym::read`'s `read_in`, its first-order
enclosure `first_order`) reads an aimed ray's advance to its own plane,
`solid_contain::ray_crossings`' plane arm, on its expression, where
the box's height cancels. The ray on the first aim now reads over boxes
where it was set aside before. The reader door (PR 8457) wrote these
rows' pins on a head without the read door. They were green there and
turned red when its final head merged main.

**What is owed.** Re-measure the tilted cut at ±0.2 and the narrow
widths with the read door open:
- either find a box or body where a side read still answers on a later
  aim, and pin the leaf counts the drive now gives;
- or say why the document no longer has one, and re-state or retire the
  later-aim row (the topo rows in PR 9638 found tilts that still reroute,
  `(0.6, 0)` and `(0.6, −0.45)`).

Each re-stated row is to be red under the mutants PR 8457's body lists
for it: M1 and M5 for the later-aim row on its old pin, M6 for the
narrow widths.
