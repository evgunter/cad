---
id: a-zero-over-a-moved-bracket-is-handed-to-a-value-made-before-the-move
kind: issue
title: The identity test proves a value made before its bracket moved zero over the new bracket
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Found by `readreach/early-forms` while closing
`the-early-forms-are-not-forgotten-when-a-bracket-moves`.

**What.** A `Sym<Interval>` keeps the enclosure it was made with, and the
identity test (`Decide::sign_within` for `Sym`, `sym::ladder`) builds
its forms over the session's brackets of now. So a margin made over
`x ∈ [-1, 9]` and decided after `x` moves to `[1, 2]` is proven Zero over
the second box, where a member of the box it was made over gives another
sign. The read door has a rule for such a value (`sym::read`'s
`Memo::moved`: a measured zero then has to be the new enclosure's
alone); the identity test has none, and neither says which box a value
made before the move speaks for.

**Measured** (a throwaway row in `sym::tests`): with `m = select(-x, y,
z) - y`, `y ∈ [0, 1]`, `z ∈ [0, 2]`, `m` made over `x ∈ [-1, 9]` reads
`[-1, 2]`; after `param_over(x, [1, 2])`, `m.sign_within` answers Zero,
proven, whether or not `m` was asked before the move.

**Where it bites today.** Latent, as the closed row was: a bracket moves
within one session in tests alone (three editor-core rows evaluate one document over two boxes in one session). A deferring session's
`Pending::Zero` is the same shape: it holds the enclosure read when the
decision was taken and is discharged over the brackets of later.

**A fix to weigh.** Say that a session's brackets do not move and assert
it in `Session::bracket`, which would retire `Memo::moved` and the tests
that move one; or carry which brackets a value was made over.
