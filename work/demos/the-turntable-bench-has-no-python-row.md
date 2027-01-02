---
id: the-turntable-bench-has-no-python-row
kind: issue
title: the tour's bench stands on a turntable gauge and carries a crate on a nested gauge; no Python row authors either
status: closed
opened: 2026-10-02
priority: P3
cost: M
closed: 2026-12-26
pr: 11609
branch: demos/chain-kinematics
---


Found by SHOW's `bench-on-a-gauge` unit, which re-authored the tour's
bench onto gauges.

## What

`demos/tour/src/assembly.rs` (`stand_doc`, `turntable`, `bench`,
`poses`) now stands the mated stand on a turntable `Node::Gauge` whose
placement chain is `[to the pivot, Rigid(angle = swing), from the
pivot]`, with `swing` an Angle document parameter; the two mates go in
through `regauge_then_mate`. A crate instance stands on a shelf-top
gauge nested on the turntable, and its rest on the shelf is a mate
across the two gauges, which declares. Three `SetDocParamValue` edits
render `bench`, `bench60` and `bench90`.

`crates/pncad-py/tests/bench_scene.py`'s `stand()` still stands the
stand on the world, and no Python row authors the turntable, the
crate or the three poses. `docs/guide/north-star-audit.md` rows 43,
51 and 52 carry `YES\*` for exactly that.

## Evidence that it is a job, not a missing door

Every door is bound. A probe run against this branch's module
authored the turntable stand from `bench_scene`'s own parts:
`DocEdit.set_doc_param(swing, DocParam.angle(0 * rad))`, `Node.gauge`
over `Placement.literal(...).compose(Placement.rigid(..., angle=
doc.parse_expr("swing"))).compose(...)`, `DocEdit.set_gauge`,
`DocEdit.set_offset`, `Doc.regauge_then_mate` for both mates, then
three `DocEdit.set_doc_param_value` edits evaluated with `prior=`:
each re-ran 4 nodes and reused 2 (the stand without the crate; the
tour's bench, with it, reads 5 and 4), and `groups` answered one group
of three.

## The job

- Mirror the turntable in `bench_scene.stand()` (or a sibling the
  tests opt into: `TestBenchStand`'s `relative_freedom_components`
  and `last_maintenance` rows read the world-standing stand's exact
  component and records, and the gauge adds a coupling edge).
- Author the crate resting on the shelf's top face: a placing mate
  through `Doc.regauge_then_mate`, its shelf side
  `MateFrame.on_face(...)` slid along the shelf (the tour's `bench`,
  since PLACE's mate-frame-offset unit; the nested gauge is gone).
- A Python row executing the three swings, asserting what the tour
  asserts: the re-keyed node set, every placed vertex against the
  chain composed by hand, the volume at every swing, and a certified
  gate at each pose.
- Extend `test_assembly_eval.py`'s `TestTheSceneIsTheToursOwn` to the
  new constants (`CRATE_*`, `CRATE_SLIDE`, `PIVOT`, `SWINGS`).
- Flip rows 43, 51 and 52 and re-derive the page's tallies.

- 2026-11-03 — moved from LIB to PYDOOR by `git mv` when LIB closed, id and body unchanged; banded P3 and priced M in the move (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).

## Closed

`bench_scene.bench` (`crates/pncad-py/tests/bench_scene.py`) authors the
bench as the tour now does: the stand and its crate in a space of their
own, and one copy of the four spun about a datum's `z`. `stand` stays in
the world, for the rows whose subject is its mates.
`test_north_star.TestBench` turns it to the three swings and holds every
corner to the pivot's closed form, the volume, the one node that re-runs,
and the at-rest check. `TestTheSceneIsTheToursOwn` reads the crate's
sizes, `PIVOT` and the swings off the Rust source, and the audit's rows
44, 53 and 54 are YES. The gauges this row describes are gone.
