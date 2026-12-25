---
id: main-red-two-gates-flag-the-census-after-pair-findings
kind: issue
title: main red: the question-mark gate and the reader-door gate each flag one line of the census
status: open
opened: 2026-12-25
priority: P1
cost: E
---

`scripts/run-gates.sh` is red on main at `412286d5107`, on two lines:

- `escalation-question-marks`: `crates/topo/src/census.rs`,
  `line_segments_meet`, `on_edge_interior_reading(q, e, band)?` in a loop,
  with no `question-mark` marker.
- `reader-door-catches`: `crates/topo/src/census/curved.rs:158`, a
  `reader_door: refusal` marker that the gate calls stale.

Both lines were written by `d19fcd1b040`, of PR 11042. Main's gates on
readings changed the same day (PR 10891).

**Done when** both gates pass on main: the loop is ported or marked with its
class and reason, and the marker is removed or put where the gate reads it.

Found by CENSUSREAD's `touch-ends`, whose branch shows the same two reds and
no others.
