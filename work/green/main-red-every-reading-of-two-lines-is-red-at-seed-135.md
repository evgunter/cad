---
id: main-red-every-reading-of-two-lines-is-red-at-seed-135
kind: issue
title: Main red at one seed: every_reading_of_two_lines_holds_of_the_segments finds no run where a reading says one
status: open
opened: 2026-12-29
priority: P2
cost: E
---


`geom-brep` `curve_pair::lines_beside_rows::every_reading_of_two_lines_holds_of_the_segments` is
red at `CAD_FUZZ_SEED=135`, on main `18f1e90f9b` and on PR 12166 alike:

    crates/geom-brep/src/curve_pair/lines_beside_rows.rs:733
    no run there: an L, ε 1e-9, K 2.1

A drawn row, so a merge's fast set meets it by chance. Found by the review of PR 12166, which
ran it on both trees. Not traced: whether the reading or the row's oracle is wrong there is not
known.

**What would close it:** the pose is a row of its own, green with the reason.
