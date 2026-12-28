---
id: a-keyed-pipes-cap-is-refused-over-the-box-at-the-least-eps
kind: issue
title: A keyed pipe's cap is refused over the box at the least ε, on an undecided germ join
status: open
opened: 2026-12-26
priority: P2
cost: E
---


Filed by GREEN (lane C) from `work/green/main-red-a-keyed-pipes-cap-is-refused-at-the-least-eps.md`.

## What

`editor-core`'s `a_faces_loop_as_a_reader_meets_it::a_keyed_pipes_cap_walks_alike_at_every_scalar`
(`crates/editor-core/tests/a_faces_loop_as_a_reader_meets_it.rs`, slow set) is red at the least ε,
1.37e-12, and passes at 1e-9 and 1e-6. It has been red there since FACELOOP PR 11395 added it (merge
`cb9c039cbb9`, run locally at that commit), so no later merge turned it.

The walk that stops is the box lane (`over_the_box`, `Sym<Interval>`). Node 48, the keyway's cut,
is refused:

    Boolean { error: Escalated(AskedReading { decision: Coincidence(Join, Moot),
      diag: Indeterminate { margin: Enclosure { lo: -5.16e-10, hi: 5.16e-10 }, ...,
      band: Band { zero: 1.37e-12, escalate: 1.37e-11 },
      predicate: Some("topo::GermJoinRead::Nearest") } }) }

The enclosure of the germ join's nearest reading is ±5.2e-10, wider than the band's escalation at
that ε by about forty times. So over the box the join of two germs is left undecided, where the
drawn and `Interval` walks decide it.

## Owed

Either the keyed pipe builds over the box at the least ε, or the row says why that ε is out of its
reach. Until then the row is pinned red at the least ε on that refusal. The test's `body` helper
now panics with the node's refusal, as `table` does, so that a pin can name it.

The refusal as the test now prints it: "the Boolean op refused: how the sections' ends pair up where
the two solids meet is undecided".
