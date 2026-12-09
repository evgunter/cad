---
id: main-red-the-filed-turn-reads-no-sector-rise-at-the-default-band
kind: issue
title: main red: a_near_right_angle_drum_pair::the_filed_turn_escalates_its_first_order_at_the_default_band reads no sector-bound rise at the default ε (got None)
status: closed
opened: 2026-12-07
priority: P1
closed: 2026-12-09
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

## Closed (2026-12-09)

Re-pinned to what main does, which is right. Since PR 8579's merge
(`34ebbacc2e`, `splice/germ-plane-since-7920`) both member orders at
the filed turn build SOUND at the closed form at the default ε
(`A ∪ B` pad 4.3e-10, `B ∪ A` 3.5e-10, v = 2.660151791): a sector bound
with a curve behind it is now read by where the curve goes past the
pierce (`boolean::sectors::side_read`, its departure), not by its
tangent ray's first-order rise, so the in-band rise (8.4e-9) no longer
escalates. The row is now
`the_filed_turn_builds_at_its_sliced_volume_at_the_default_band`
(its 1e-6 reading unchanged). Bisected on hosted probes: `1ea301fe89`
and `4ba4f2308f` green (runs 48265205352, 48266705962), `34ebbacc2e`
red (48266742557); the outcome read by a diagnostic probe of main
(48259236105).
