---
id: main-red-the-full-washers-latitude-counts-read-291-and-394-where-535-and-502-are-pinned
kind: issue
title: main red: the full washer's latitude counts read (291, 394) where (535, 502) are pinned
status: closed
opened: 2026-12-19
closed: 2026-12-20
priority: P2
cost: M
pr: 9702
---

Found by BOXFINISH's line-pair merge of main (PR 9083). The row is in
the slow set, so the PR gate runs it only on a diff that edits its
file; line-pair edits it, and main's own nightly is red on it too.

## What

`sweep`'s
`a_sweep_keeps_the_frame_it_is_handed::a_revolves_latitude_identity_is_symbolic_without_a_registration`
(`crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs:1026`):

    assertion `left == right` failed: the full washer
      left: (true, 291, 394)
     right: (true, 535, 502)

The same on main's nightly run 50448586029 (main at `819bd42a26`,
2026-12-19, every suite job that runs the row) and on line-pair's
merge of main at `eb7d6574d6` (hosted run 50509186317, and locally).
The partial washer's half of the row is not reached. On 12-13 the row
was green at its pin on main (line-pair's hosted slow set at
`90f2e6df84` ran it green).

244 fewer symbolic decisions and 108 fewer numeric ones: a whole
class of the washer's decisions is no longer asked, not moved from
one count to the other. Which change between `3220734c95` and
`819bd42a26` did it is not yet bisected; the pin's doc lists each
prior move with its cause, so the re-pin owes one more such sentence.

## Closed

The move was PR 9413's (`Construct::mev_copy`, `Construct::fuse`), as
the pin's doc records. PR 9611 re-pinned the row at
`(true, 291, 394)` with that cause and left this row open. The next
move, to 570 numeric, is
`main-red-the-full-washers-numeric-count-reads-570-where-394-is-pinned`,
closed by PR 9702.

