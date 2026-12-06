---
id: a-cones-circle-legs-pin-reads-30-on-a-ci-runner-and-29-locally
kind: issue
title: topo's a_cones_circle_legs_read_no_chart_frame_at_the_escalation read 30 against its pin of 29 on a hosted run, at every eps, and passes locally on the same main
status: open
opened: 2026-12-01
priority: P2
cost: E
---


Seen by `vgeom/node-failure-site` on PR 7944's CI. The merge ref was
`68da9e4`, PR head `82354f62f` merged into main `ec4d733ee1`, and the
job was `test (kernel)`. The row failed at the default eps, at 1e-6 and
at 1e-12, at `crates/topo/src/ruled_region_rows.rs:902`: "queries a
frame answers at the escalation", left 30, right 29.

That PR touches no `topo` source, and the kernel job excludes
`editor-core`, so the topo the job ran is main's.

The row does not reproduce here. It passes on a clean `ec4d733ee1`
with the kernel job's workspace selection and `--profile ci`, at
`RAYON_NUM_THREADS` 1, 2 and 4. It also passes on `fbb76b1f18`.

The pin counts queries at the band's escalation, where a reading flips
between decided and escalated
(`work/onecopy/a-cone-or-torus-leg-carries-its-charts-frame-into-a-crossing-at-the-band.md`,
closed). A count that moves by one between machines would make it
flaky. Wanted: say whether the count is a function of the inputs alone,
and if it is not, pin it as a bound or find what varies.
