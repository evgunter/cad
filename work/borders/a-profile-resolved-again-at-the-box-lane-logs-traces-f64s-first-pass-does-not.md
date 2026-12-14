---
id: a-profile-resolved-again-at-the-box-lane-logs-traces-f64s-first-pass-does-not
kind: issue
title: ProfileLane::pass_one keeps the first pass's form at f64 and none at the box lane, which resolves the profile again with its traces, so the lanes' logs part at path_leg_length against trace_plane_* (M13: 21 builds)
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Filed by BOXFINISH's lane-partings unit (PR 9112, 2026-12-13), on its
review's fix list. The unit closed without measuring M13's population
again, and this group had no row.

**The measurement.** M13 (the build-record measurement,
`probe/M13-REPORT.md` on `boxfinish/probe-build-record` at
`447298e0b`, 2026-11-24): 2,311 of 8,673 fully decided builds part in
their `f64` and box-lane logs with the build the same. In 21 of them,
`f64` logs `path_leg_length` where the box lane logs a `trace_plane_*`
run.

**The site, read by M13b** (`probe/M13b-REPORT.md`, `3cd35c15fb0`; not
run). `editor-core`'s `eval/mod.rs`, `ProfileLane::pass_one`, returns
the first pass's form at `f64` and `None` at the box scalar. There the
profile resolves again with its traces (`wire::trace`). So the box lane
runs a pass that `f64` takes from its first, and the two log different
decisions. This is the one pair whose extra pass builds something: the
lane's own profile form.

**Owed.** Run the 21 builds again on main, since PR 9112 repaired other
partings and M13's figure predates it. Then decide what both lanes log
there: whether the first pass is reused at every scalar, or the
resolution's own decisions are logged alike.
