---
id: main-red-the-filed-turn-reads-no-sector-rise-at-the-default-band
kind: issue
title: main red: a_near_right_angle_drum_pair::the_filed_turn_escalates_its_first_order_at_the_default_band reads no sector-bound rise at the default ε (got None)
status: open
opened: 2026-12-07
priority: P1
---


## Finding

`sweep`'s `a_near_right_angle_drum_pair::the_filed_turn_escalates_its_first_order_at_the_default_band`
(`crates/sweep/tests/a_near_right_angle_drum_pair.rs`) fails at the
default ε on main: "A ∪ B: the sector bound's rise escalates in band,
got None".

- main's nightly, run 47756289266 (default-eps shard 2 of 3);
- a probe of `origin/main`, run 47804215923;
- the gate of PR 8703 (run 47814250717), which runs the file's rows
  because it adds a row there; that PR's change is not in this test's
  path (it was red on main before).

When it went red is not bisected. The test was last edited by GERM
(`germ: the filed turn is a truncated right angle on purpose`), and
the file is CIW's and GREEN's territory. Filed by the EMBEDWALK
orchestrator, which met it on PR 8703's gate.
