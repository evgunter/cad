---
id: a-lofted-lens-blade-row-fails-in-a-release-build-and-no-row-holds-it
kind: issue
title: sweep's lofted lens blade row fails in a release build at 671265c43b, and no open row names it
status: closed
opened: 2026-12-15
closed: 2026-12-24
priority: P3
cost: E
refs: [9312]
---


Filed by the TESSLANE orchestrator, 2026-12-15, from the run of PR 9312's implementer. It is one reading in one container and is not known to be a red on main's own builds.

## What was seen

`cargo nextest run -p sweep --release` (default profile, slow set included) in the implementer's cloud container: 4,465 run, 28 failed, at PR 9312's head `4a25ca9160` and the same 28 at its base `671265c43b` (the head of PR 8761's branch, which adds README text to main). So the 28 are not the PR's. I matched each of the 28 names against `work/`: 27 are named by an open row (most under `work/green/`, ten of them by `main-red-ten-sweep-slow-rows-red-at-0bc2bfd6e-on-an-optimized-dev-build`). The one that no open row names:

- `sweep::all` `a_lofted_lens_blade_certifies_its_sign::a_lofted_lens_blade_certifies_its_sign_and_its_number` (`crates/sweep/tests/a_lofted_lens_blade_certifies_its_sign.rs`; in the slow set, `.config/nextest.toml`).

Two closed rows name the file for other tests and other causes (`work/onehome/main-red-four-sweep-slow-rows-refuse-outside-session-box.md`, `work/quad/lofted-lens-blade-no-longer-reaches-the-budget-exit.md`).

## Not known

- **Its panic.** The implementer deleted the release builds when its disk filled and kept no line for this row.
- **Whether it is red where it counts.** A release build is not the nightly's, and the row reads a certified sign and a number, so it may turn on the build. The nightly's `sweep::all` report at the default ε settles it; that report was not read here.
- Whether it still fails on today's main: the base it was read at is a day old.

## What would close this

Run the one row as the nightly builds it. Red: it is a main red, and this row takes its panic and its owner. Green: it is one more row that differs by build profile, and its evidence belongs with `platform-dependent-test-pins-from-std-transcendentals-in-fixtures` or the optimized-dev-build row above.

## 2026-12-20: its panic, in a debug build

BOXFINISH (`boxfinish/spline-sense-gate`, a branch whose change adds an
error to the at-rest gate and reads no volume), the `ci` profile's
debug build with `--ignore-default-filter`, one container: the row
fails at its bit pin, `a_lofted_lens_blade_certifies_its_sign.rs:171`,
`the blade's bits at the default ε`: `volume` bits
`4585148064831112139` against the pinned `4585148064831112160`, and
`volume_pad` bits `4517295967773305516` against `4517295967774266710`
(`0.034605955568629186 ± 9.929642616849739e-7`, stop `Met`). The sign
and the bracket assertions above it pass. Not run at that branch's base.

## Closed (2026-12-24, tracker clean-up): merged into `platform-dependent-test-pins-from-std-transcendentals-in-fixtures`

PR 9849 (`91bc87c1d`, 2026-12-23) re-took the row's pad pin on main. The two reds here came from other builds and were not re-run against today's pins, so nothing shows that they are gone. The fixture places its stations with std's `sin_cos` and `powf`, which is the survivor's class, and this row's own closing rule sends the evidence there.
