---
id: main-red-the-partial-washers-latitude-count-reads-509-where-497-is-pinned
kind: issue
title: main red: the partial washer's latitude counts read 509 / 872 where 497 / 872 are pinned
status: closed
opened: 2026-12-24
closed: 2026-12-24
pr: 10404
priority: P2
cost: E
---

`sweep`'s
`a_sweep_keeps_the_frame_it_is_handed::a_revolves_latitude_identity_is_symbolic_without_a_registration`
(slow set): "the partial washer" reads `(true, 509, 872)` against its pin
`(true, 497, 872)`, 12 more symbolic decisions. The full washer's half
passes.

Found by PR 10292's lane, which changes the revolve's admission: with
main's own `crates/sweep` in place of the branch's (main at
`c572201695`), the row reads the same, so the move is main's. PR 10323,
which was in that main, changes nothing under `crates/sweep`.

Not bisected. The pin's doc (`crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs`)
gives each earlier move with its cause, so a re-pin owes one more such
sentence.

## Closed (2026-12-24, PR 10404)

Re-pinned at 509, the cause in the pin's doc. PR 10346 reads a line on a
plane at its two ends where it was one question at a free parameter, and the
partial washer has twelve such readings: its two caps' four edges each, and
the four of them that bound its two flat walls. The full washer has none. The
count is read off the washer's shape and matches the twelve; no bisection was
run. The row was green on PR 10404's branch before it merged main past
`d5dadc670a`.
