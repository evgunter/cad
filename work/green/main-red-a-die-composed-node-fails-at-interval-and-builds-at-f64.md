---
id: main-red-a-die-composed-node-fails-at-interval-and-builds-at-f64
kind: issue
title: Main red: node 93 of die_composed fails at Interval and builds at f64, at the default eps (the_corpus_evaluation_at_interval_has_the_f64_outcomes)
status: closed
opened: 2026-12-25
priority: P1
closed: 2026-12-26
---

`editor-core::all m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes`
(`crates/editor-core/tests/m10_p_fence.rs`, slow set) is red on main
`da1eed6f39` at the default ε, run alone there (2026-12-25, by the lane of PR
11007, whose branch reads the same). One node of the corpus differs, and one
is poisoned through it:

- `die_composed`, `MintId { ordinal: 93, digest: 17312362118274954961 }`:
  fails at `Interval`, a body at `f64`;
- `die_composed`, ordinal 102: poisoned through it.

It was green on `a650e82fd`, PR 11007's branch with main `6cb5361b3` merged,
so what turned it red merged between `6cb5361b3` and `da1eed6f3`.

**Not traced**: which merge, and what the node refuses with. The row is in the
slow set, so no PR's gate ran it.

**Done** when the node builds at `Interval` as it does at `f64`, or the
refusal is right and the row says why.

## Closed (2026-12-26): green on main

`editor-core`'s `m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes`
passes alone on main `e5036646f6d` at the default ε (GREEN, lane A, round
10, locally), and passed on the 12-25 nightly `977a256b551`. Node 93 of
`die_composed` builds at `Interval` as at `f64` again. What cured it was not
bisected.
