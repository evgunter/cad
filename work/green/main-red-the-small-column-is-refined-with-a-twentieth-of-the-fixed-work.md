---
id: main-red-the-small-column-is-refined-with-a-twentieth-of-the-fixed-work
kind: issue
title: Main red (slow set): a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one, the small column stops at 5590 of 120000
status: closed
opened: 2026-12-28
closed: 2026-12-30
---

## What

`crates/sweep/tests/a_questions_refinement_is_the_same_on_a_large_body.rs:64`,
at ε 1e-9, on main at 17b15543f9c, the test's body run alone:

    small: 2580 read, 5590 refined; large: 291110 read, 117820 refined
    the small column is refined with the fixed work 120000: 5590

A branch on 0a429e6f53a that does not touch measures reads the same numbers.
The row asks for a resolution that the fixed work reaches on neither column,
and wants more than three quarters of it spent on each. The small column stops
at a twentieth, so either it now meets the resolution, and the row wants a
harder question, or its refinement stops early. Not read further.

## Moved to its owner (2026-12-30, GREEN lane A)

Bisected to CANAL's PR 10641 (a high-order rule): the small column meets its resolution,
and the row's question is now too easy for it. Held, with the readings at three ε, on
`work/canal/a-questions-small-column-meets-its-resolution-on-a-fraction-of-the-fixed-work-since-pr-10641.md`,
where the row is pinned.

