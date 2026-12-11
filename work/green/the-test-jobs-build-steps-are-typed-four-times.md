---
id: the-test-jobs-build-steps-are-typed-four-times
kind: issue
title: the gate test job's build, opt-level-0 wrapper check and test steps are re-typed in closure.yml, fast-set-drift.yml and probe.yml
status: open
opened: 2026-12-05
priority: P4
cost: M
---


ci.yml's `test` job, `.github/workflows/closure.yml`,
`fast-set-drift.yml` and `probe.yml` each spell the build, the
"every integration binary built went through the opt-level-0 wrapper"
check and a nextest run. `scripts/gates/build-default-env-agrees.sh`
holds their CARGO_*/RUST* env equal and checks the wrapper step's NAME,
not its body, and the copies had already drifted once (closure.yml's
first version dropped the `cat "$CAD_OPT0_LOG"`). A composite action
under `.github/actions/` for the build-and-check pair would leave one
copy. Found by the review of `tiered-closure-gate`.
