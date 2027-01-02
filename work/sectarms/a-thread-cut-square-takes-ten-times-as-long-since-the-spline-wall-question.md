---
id: a-thread-cut-square-takes-ten-times-as-long-since-the-spline-wall-question
kind: issue
title: a thread cut square takes ten times as long since the question that parts spline walls
status: closed
opened: 2026-12-29
closed: 2026-12-30
priority: P2
cost: E
refs: [12270]
---


`editor-core::all a_document_sweeps_along_a_screw::a_disc_square_to_its_axis_cuts_a_rod`
(`crates/editor-core/tests/a_document_sweeps_along_a_screw.rs`) took 0.3 s in
the hosted closure runs before PR 12270 merged (run 52617583985), and takes
3 to 4.8 s alone and 4 to 7 s beside others on every branch that has it since
(runs 52620154475, 52622954542, 52624850078, 52626294751). It passes.

The step "closure tests (outside the gate)" is red for it on each of those,
since a fast test may cost 1 s, and so on every later PR.

Not traced: the merge is known by the times alone. PR 12270 asks whether two
spline walls stand apart before it reads their section, and a rod's thread
walls are splines that lie close to each other turn after turn, so the
question may be paid there and answer nothing.

Done when the row is back near its old cost, or the cost is shown to be owed
and the row is in the slow set of `.config/nextest.toml`.

PR 12321 (BORDERS, 2026-12-29) put the row on the slow list, since it had
every PR's fast set red. The cost isn't shown to be owed: take the entry
out again with the cure. Until then nothing goes red for it.

## Closed

The question read each part's cone along the line off the exact pieces. It is
now metered off the part's control net and narrowed only where the net leaves
it open, and the row takes 0.43 s alone. Its entry in `.config/nextest.toml` is
out.
