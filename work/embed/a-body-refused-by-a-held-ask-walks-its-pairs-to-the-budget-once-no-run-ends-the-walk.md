---
id: a-body-refused-by-a-held-ask-walks-its-pairs-to-the-budget-once-no-run-ends-the-walk
kind: issue
title: A tongue in the band, refused by a held ask, takes about 2.7 times as long to refuse once no run gates a cell
status: open
opened: 2026-12-23
priority: P3
---


## Finding (`embed/no-run-gate`, PR 8537, 2026-12-23)

`topo`'s slow row
`near_run_bodies::at_f64::rows::a_part_within_the_band_of_the_other_face_refuses_by_name`
(`crates/topo/src/near_run_bodies/rows.rs`) takes 83 s on main
`e0bf0052da` and 225 s with PRs 8537 and 8634 in, the two run side by
side (opt-level 1, default ε). It passes on both, so no verdict moves.

An ask's refusal is held while the pair is walked, since a crossing the
walk proves outranks it (ruling B on PR 8452). Two things that ended such
a walk early are gone: the departure's refusals at a run, and
`EngineRefusal::OpensWithinBand`. Which of the row's bodies takes the time,
and whether that is what does it, is not traced. PR 8537 alone was not
timed.

The second review of the two PRs measured the same over a family (debug
build, a loaded box): 84 hand-built tongues in the band, each under a
budget of 4,096 pairs, take 111 s where main takes 37 s, 3.0 times. The
worst single ones go from about 0.01 s to 2.4 s. The bodies built by a
door, the narrow arms and the star prisms that it compared grow no split
count past 1.3 times. No profile or boolean that it tried builds a body
in the band, so what pays this is a body built or imported by hand.

A related cost is in
`work/embed/the-control-tongues-pair-a-g-refuses-departure-at-interval-at-eps-1e-12.md`:
the control tongue at `Interval` at ε 1e-12 spends its pair budget in
about 33 s where main refuses at once.

## Done when

The time is traced to a pair, and either the walk after a held refusal
stops where no crossing can be proved, or this row says why it must not.
See `work/embed/every-pair-is-asked-after-a-refusal-is-held-though-nothing-reads-the-answer.md`.
