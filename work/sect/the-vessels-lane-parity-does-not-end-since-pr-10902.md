---
id: the-vessels-lane-parity-does-not-end-since-pr-10902
kind: issue
title: The vessel's lane parity and its zero-width replay do not end since PR 10902's clearance question
status: closed
opened: 2026-12-25
priority: P2
cost: M
closed: 2026-12-25
---


## What

Two `editor-core` slow rows no longer end since PR 10902 (`ffa9908e8bf`, a path
past a curved face's edges crosses only those it is not shown clear of):

- `the_lanes_record_alike_at_the_nominal_interval::vessel`
  (`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs`):
  99 s on that merge's first parent `bdf3800aa9`; stopped unended at 425 s on
  main `4ab56f77a9`, and at 4,561 s on PR 10503's head, which has that main in.
- `a_zero_width_replay_records_alike_with_the_read_door_open_or_shut_interval::vessel`:
  stopped past 8 minutes on that main; not timed on the parent.

These measurements are ATTEMPTS', in GREEN's row
`main-red-the-vessels-lane-parity-does-not-end-since-a-path-reads-each-edge-clear`,
which this row now holds.

## Why

Three stack samples of each run, all alike: `topo::region`'s `Leg` asks whether
an edge's cover stands clear of it (`past_twice_the_band`, over a
`SphereRegionRead`), and the time goes to the symbolic tier's `powi_form`, in
polynomial gcds and exact divisions, under `decide_sign`. PR 10902 added that
clearance question. How many are asked, or how long one takes, was not measured.

## Fix

Count the clearance questions on the vessel and time one, then make the
question cheap at the symbolic tier (or ask it only where a crossing could
follow), so that both rows end in about the time they took before PR 10902.

## Reproduce

    cargo nextest run -p editor-core --profile ci --ignore-default-filter \
      -E 'test(/the_lanes_record_alike_at_the_nominal_interval::vessel$/)'

## Closed (2026-12-25)

SECT's own PR 11078 (`sect/clearance-ends`) fixed it while this row was
being filed: the clearance is now decided as a bound and asks for no proof.
GREEN's row `main-red-the-vessels-lane-parity-does-not-end-since-a-path-reads-each-edge-clear`
was closed by that PR.
