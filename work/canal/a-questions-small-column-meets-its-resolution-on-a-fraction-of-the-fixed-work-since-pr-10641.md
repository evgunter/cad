---
id: a-questions-small-column-meets-its-resolution-on-a-fraction-of-the-fixed-work-since-pr-10641
kind: issue
title: Since PR 10641's high-order rule, the large-body question's small column stops refining far short of the fixed work at every ε
status: open
opened: 2026-12-30
priority: P2
cost: E
---

Found by GREEN (lane A, round 18) from the 12-29 nightly. It takes over
`work/green/main-red-the-small-column-is-refined-with-a-twentieth-of-the-fixed-work.md`.

## What

`crates/sweep/tests/a_questions_refinement_is_the_same_on_a_large_body.rs`,
`a_question_on_a_large_body_is_refined_as_far_as_on_a_small_one`, asks two lofted
columns (2 stations and 120) a resolution of ε under a fixed work of 120000, which the row
says neither meets, and wants each to spend more than three quarters of that work refining.
On main `ead2af0cdc1` (debug, opt-level 1), measured with the same question:

| ε | small: read, refined, stop | large: read, refined, stop |
|---|---|---|
| 1e-9 | 2580, 5590, `Met` (pad 1.7e-11) | 291110, 117820, `Wall` |
| 1e-6 | 2580, 0, `Met` (pad 1.3e-8) | 291110, 0, `Met` |
| 1.37e-12 | 2580, 14190, `Met` (pad 2.1e-14) | 291110, 117820, `Wall` |

With the fixed work raised to 1e6 the small column reads the same, so it meets the
resolution rather than running short. Its volume, 0.105518071174, agrees to 1e-11 at
the three ε. So the answer is sound, and the row's question is now too easy for the small
column at every ε, and for both at 1e-6.

## Since when

**CANAL's PR 10641** (`canal/band-measure`, merge `57ce9f96c57`), which reads cells by a
high-order rule. The row passes at the merge before it, EMBEDGATE's PR 12047
(`041c7228a6d`), and fails at it.

It is pinned at every ε (`test_utils::pinned_red::row`), citing this row.

## Done when

The row asks a question that the fixed work meets on neither column at any ε, so it still
tells a reading charged to the fixed work from one that is not, and the pin comes off.

