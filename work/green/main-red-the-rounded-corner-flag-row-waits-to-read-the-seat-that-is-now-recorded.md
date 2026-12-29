---
id: main-red-the-rounded-corner-flag-row-waits-to-read-the-seat-that-is-now-recorded
kind: issue
title: Main red (slow set): the flag row of a rounded corner asserts no seat, and main now records it
status: open
opened: 2026-12-26
priority: P0
cost: E
---

`flag_and_pivot_structural::a_part_split_or_rounded_later_keeps_what_its_flag_states`
(`crates/editor-core/tests/flag_and_pivot_structural.rs`) is red on main at
`0e17ef1ab`, on a clean checkout, at the default tolerance:

    assertion `left == right` failed: a rounded corner
      left: ["SameOpposite SameConstruction", "SameOriented MarginIdentity"]
     right: ["SameOriented MarginIdentity"]

The row held a defect, and its comment says that mending it turns this line
red, to read `[SEAT, FLUSH]`, which is what it reads. The defect is
`work/atrest/one-rounded-corner-leaves-a-parts-flat-seat-undecided.md`, closed
on 2026-12-26.

## Done when

- The last line of the row reads `[SEAT, FLUSH]`, and its comment no longer
  names a defect.
