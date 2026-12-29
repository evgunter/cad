---
id: main-red-the-small-column-is-refined-with-a-twentieth-of-the-fixed-work
kind: issue
title: Main red (slow set): a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one, the small column stops at 5590 of 120000
status: open
opened: 2026-12-28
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
