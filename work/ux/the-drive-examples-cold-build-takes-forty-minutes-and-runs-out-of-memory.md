---
id: the-drive-examples-cold-build-takes-forty-minutes-and-runs-out-of-memory
kind: issue
title: a cold release build of the drive example took 42 minutes on four cores, after the default job count ran out of 15 GB building editor-core
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found setting up the daily UX drive of 2026-12-24 on a fresh 4-vCPU,
15 GB cloud container, main `a7ec4731b`.

## Finding

`cargo build --release -p viewer --features app --example drive` (the
command `crates/viewer/examples/drive.rs` and the README give) was
killed for memory at the default job count: `editor-core` alone reached
about 6 GB resident while `pncad` and `viewer` built beside it. Run
again with `-j 2` it finished in 42 min 30 s. Once built, each script runs
in well under a second.

`work/ux/plan.md` says the example "runs in about two seconds per
script in a debug build", while the example's header says to build
`--release` because "in a debug build tessellation and index builds take
minutes". Either way a drive on a fresh box waits most of an hour before
its first click, past the 15-minute bar for a local development step
(`memories/orchestration-model.md`, "Friction is a finding"). A profile
for drives (release with less optimisation, or debug with the kernel
crates optimised) could be measured.

Filed by the daily UX drive.
