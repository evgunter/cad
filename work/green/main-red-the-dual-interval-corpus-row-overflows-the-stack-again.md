---
id: main-red-the-dual-interval-corpus-row-overflows-the-stack-again
kind: issue
title: Main red (slow set): editor-core's Dual<Interval> corpus row overflows the test thread's stack again
status: open
opened: 2026-12-15
priority: P2
---


Filed by ONEROUND's orchestrator on 2026-12-15, from PR 9016's hosted
run 49481043906 (slow set), reproduced on main by the certified-role
lane.

`editor-core`
`m10_di_dual_corpus::dual_interval_evaluates_with_the_interval_value_channel`
(`crates/editor-core/tests/m10_di_dual_corpus.rs:367`, the `die` and
`loft_prism` documents evaluated at `Dual<Interval>`) aborts with
"has overflowed its stack" (SIGABRT, after 17.2 s on the hosted
runner) at the per-PR slow set's settings: the `slow:` job in
`.github/workflows/ci.yml`, opt-level 1 with integration binaries
rewritten to opt-level 0 by `scripts/rustc-test-crates-opt0.sh`.

- On PR 9016's head `693651eac4` the hosted slow set fails this way.
  The slow set selected the row only because that PR edits two doc
  comment lines in its file.
- The certified-role lane ran the row at the slow job's settings
  (that env plus the opt-level-0 wrapper, a fresh target dir per tree):
  PR 9016's head `693651eac4` overflowed at 5.63 s, and its main parent
  `817f348802` at 6.25 s. A plain dev-profile run on main `907fb945c5`
  also overflowed (28.9 s).
- Main's nightly of 2026-12-14 (run 49219902661, `df8b29aa7b`, full
  suite at the default ε) passed the row in 6.2 s. The nightly builds
  at opt-level 2 without the opt-level-0 wrapper
  (`.github/workflows/nightly.yml:603-617`), so it does not run the
  per-PR frames. Whether the row passed at the slow set's settings on
  an older main is unmeasured, so the nightly's pass does not bound
  where the regression entered.

The same symptom was closed on 2026-11-10 by PR 6785
(`work/onecopy/main-red-two-dual-interval-corpus-rows-overflow-the-stack.md`),
so this is a regression of that fix or a deeper path since it.
Not yet measured: which commit brought it back, and which frame grew.
