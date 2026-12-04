---
id: the-umbrellas-join-stop-check-never-runs-and-main-has-drifted-from-it
kind: issue
title: walls.rs's umbrella check never compiles (the tour lib has test = false), and main has drifted from it: klein walls 3 and 4 name a closed row
status: closed
opened: 2026-12-03
closed: 2026-12-03
pr: 8081
branch: splice/umbrella-check-runs
priority: P1
cost: E
---



Filed by `splice/teapot-joined-montage` (the row
`the-teapots-spout-union-builds-and-the-montage-draws-it-apart`).

## What

`demos/tour/src/walls.rs` carries a `#[cfg(test)] mod tests` with
`the_umbrella_waits_on_every_join_stop` (the curved-join stops' rows
and `curved-demo-joins-build`'s `blocked_on` are one set) and
`each_join_wall_has_one_entry_and_a_stop`. Neither is ever compiled:
`demos/tour/Cargo.toml` `[lib]` sets `test = false`, and the tour's one
test binary (`tests/all.rs`) mounts only `tests/*.rs` suites. No other
module under `demos/tour/src/` has a `#[cfg(test)]` block (grep for
`#[cfg(test)]` in `demos/tour/src`, 2026-12-03), so this is the only
dead one there. `curved-demo-joins-build` cites the test as its guard
(its body: *"`walls::tests::the_umbrella_waits_on_every_join_stop` fails
unless this…"*), and the guard has not been standing.

Main has drifted from it. `walls::CURVED_JOIN_STOPS` lists bottle walls 3
and 4 (`klein.rs` `join_wall("bottle", 3, …)` and `(…, 4, …)`) as waiting on
`a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band`, which
is closed. Their current stop, by the umbrella's own table, is
`sectarms/a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`, and
that row is not in the umbrella's `blocked_on` either. So moving the test
where it runs turns it red at once.

## Fix

Mount the two tests in `tests/all.rs`, for example as a `walls` suite.
They read only `CURVED_JOIN_STOPS` and `UMBRELLA`, which are public. Then
re-derive bottle walls 3 and 4's entry and the umbrella's `blocked_on`
from what klein's probes pin today. Adding the sectarms row to the
umbrella's `blocked_on` raises its band under the band rule, so check
`scripts/work.py lint` on that.

A related shape the re-derivation should weigh: `walls::JoinStop.rows` is
one flat list per wall, while a wall's stop can differ by ε. Teapot wall 3
waits on the tesslane sphere row at ε 1e-6 and 1e-9, and on the sectarms
imaging row at 1e-12. The flat list holds the union, which is what the
umbrella's `blocked_on` needs, but it cannot say which row stops which ε.

## Closed (2026-12-03, PR 8081)

The two tests are the tour suite's `walls` module
(`demos/tour/tests/walls.rs`, mounted in `tests/all.rs`), and the dead
`cfg(test)` module is gone. Bottle walls 3 and 4 stop at
`sectarms/a-nurbs-face-against-a-cone-or-sphere-has-no-section-arm`
(`klein::wall3_pinned`), and the umbrella's `blocked_on` carries it.
`JoinStop.rows` stays one flat list, documented as the union over the
ε rows: its one reader, the umbrella's `blocked_on`, needs the union,
and the probes and the umbrella's table already say which row stops
which ε.
