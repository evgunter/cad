---
id: main-red-the-drum-unions-ask-now-answers-embedded
kind: issue
title: Main is red in its slow set: the near-right-angle drum union's ask answers Embedded where its row wants the departure refusal
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: E
---


Found by the fix pass of PR 10051 in `sweep`'s slow set. It is not that PR's:
main at `2a915dcfc3`, the commit merged into it, fails alone with the same
first line.

`a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row`
(`crates/sweep/tests/a_near_right_angle_drum_pair.rs`,
`unions_ask_refuses_early`), ε 1e-9, opt level 1, 55 s:

> A ∪ B: refuses the departure at an edge, got Embedded

**Since when.** The nightly of main at `d35fffba5b` (2026-12-23T05:22Z) does
not list it, so a merge between the two moved it. The merges to
`crates/topo/src/injective.rs` in that window that are about a stuck side or
a row are PRs 9990 (a tied proof before a stuck side) and 10029; neither has
been tried alone, and no bisection was run.

**Narrowed** (PR 9031's slow run, 2026-12-24). Still red on main at
`c2bc46108a`, the same line, in a debug build. Green on the admission
floor's branch at `738dd97d0c`, whose main is `d110898afe` (the merge base
of the two). So the move is in `d110898afe..c2bc46108a`.

**What is to settle.** The row pins a refusal, and an answer of `Embedded`
may simply be the kernel deciding a body it could not. If the union is a
simple body, as the file's other rows build it, the row should ask for
`Embedded`; the stuck wall it was written to end early
(`injective::unsigned_by_row`) then needs another witness. If the walk now
certifies a pair that it does not hold, it is a wrong verdict and P0. Nothing
here says which.

## Closed (2026-12-24, tracker clean-up): fixed

The row was re-pinned at `Embedded` as
`a_near_right_angle_drum_pair::the_unions_solid_is_embedded_where_a_seam_pierces_its_wall`,
whose doc says how the wall's part at the pierce is now read (one run through the vertex).
The early refusal it used to witness has a hand-built row instead (commit `314ea6134`).
