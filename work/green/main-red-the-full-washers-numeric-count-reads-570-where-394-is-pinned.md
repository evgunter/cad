---
id: main-red-the-full-washers-numeric-count-reads-570-where-394-is-pinned
kind: issue
title: main red: the full washer's latitude counts read 291 / 570 where 291 / 394 are pinned
status: closed
opened: 2026-12-20
closed: 2026-12-20
priority: P2
cost: E
refs: [main-red-nine-nightly-rows-no-row-holds-at-819bd42a26, 9514]
pr: 9702
branch: boxfinish/washer-numeric-count
---


Found by BOXFINISH's `boxfinish/boxed-vector-walls` (PR 9690). Its
slow-set job runs every test in a file the diff edits, and this row is
one of them. The PR does not touch the revolve: its diff is the
extrude's `Vector` arm.

`crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs`
`a_revolves_latitude_identity_is_symbolic_without_a_registration`:
"the full washer" reads `(true, 291, 570)` against its pin
`(true, 291, 394)`. The symbolic count holds; the numeric count rose
by 176. Reproduced on `origin/main` at `553da751c4`, default ε. Not
bisected. The pin was last re-blessed at 291 / 394 by GREEN's PR 9611,
after ONEROUND's PR 9413, so the move lands after that. The partial
washer's assertion is not reached, since the full washer asserts first.

What closes it: bisect the move, then decide whether 570 numeric
decisions is right (re-bless the pin, with its reason in the doc
comment) or whether the change that added them should not have (fix
it there).

## Closed

Bisected to PR 9514 (EMBEDSMOOTH's contact reader): green at
`46f92ad1cb`, red at its merge `cee484d9fd`. Every added decision is
under `geom_brep::contact` (C7), asked twice per edge: by the joint's
wedge fold (`edge_wedge::fold`, from `sweep::swept::rest_by_wedge`)
and by the certificate's crease check (`certify::edge_contact`). The
full washer gets +176 (92 + 84) and the partial +232 (120 + 112).
These are signs of definite crease margins and numeric by nature, and
the symbolic count holds. The move is right: PR 9702 re-pins the row
at `(true, 291, 570)` and `(true, 497, 872)`, with the cause in the
pin's doc.

