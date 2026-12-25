---
id: main-red-the-mate-corpus-solve-digest-moved-by-rounding-with-pr-10790
kind: issue
title: Main red (slow set): msolve14's f64 solve digest is off its pin since PR 10790, whose polar step moves one document's solved poses by rounding
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-24
---


## What

`crates/editor-core/tests/msolve14_run_scalar.rs`,
`a3_the_f64_solve_is_its_pinned_digest_on_the_mate_corpus` (slow set), is
red on main `e812471d6` at the default ε (1e-9):

> the f64 solve moved on the mate corpus at ε = 1e-9: 0x6d82369a641bf6dd

The pin is `0x6719_7950_7318_4e2d`.

**The cause is PR 10790** (`be97e3ab4`): the row is green on that merge's
first parent, `a7896e1c6`, and red on the merge with the same digest as
main. The PR gives every frame product one polar step, and takes a second
normalization off a mate's least turn (`mate/value.rs`). It does not name
this row.

## Solved poses moved, by rounding

What the digest feeds was dumped, 104 lines over the corpus, on both sides
of the merge:

- **The poses that moved** are in one document, `pinned-chain`: 3 of the
  corpus's 19 relative poses and the same 3 of its 18 placements. An axis
  entry moves by 1.1e-16 at most, and a translation by 4.4e-16 m. Each is
  the next float over, but for one entry near zero that moves by 2.5e-18.
- That document's evaluation digest moves with them. The other 7 do not.
- **Nothing else moved**: every fault, space, refused placement and node
  error is the same, and so are the ids.

The three placements are nearer rotations than they were: `MᵀM − I` has no
entry over 8.4e-17, where it had 2.4e-16 and 1.3e-16.

From the merge to `e812471d6` no line differs. Not read: ε 1e-6 and the
least ε, whose pins are likely to have moved too.

## The call (MSOLVE orchestrator, 2026-12-24)

The move is accepted as PR 10790's rounding: it is one float at most where
it matters, no verdict moves with it, and the frames are better.

## Done when

The three pins are re-cut, with a note of PR 10790 beside the others, after
reading at ε 1e-6 and the least ε that only poses moved, and by rounding.

## Closed (2026-12-24)

The same dump at ε 1e-6 and at the least ε (1.37e-12), on both sides of
`be97e3ab4`, reads as at 1e-9: the same three poses, by the same
rounding, and nothing else. The three pins are re-cut and pass on main.
