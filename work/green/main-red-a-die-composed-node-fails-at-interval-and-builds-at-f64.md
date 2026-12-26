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

<<<<<<< HEAD
## Closed (2026-12-26): green on main

`editor-core`'s `m10_p_fence::the_corpus_evaluation_at_interval_has_the_f64_outcomes`
passes alone on main `e5036646f6d` at the default ε (GREEN, lane A, round
10, locally), and passed on the 12-25 nightly `977a256b551`. Node 93 of
`die_composed` builds at `Interval` as at `f64` again. What cured it was not
bisected.
=======
## Read 2026-12-26 (nothing run)

- The test can say no more than this row does: it compares `outcome_row`
  strings, `failed` against a body, and drops the refusal. The error has to
  be read off the node itself at `Interval`.
- Of the first-parent merges between `6cb5361b3` and `da1eed6f3`, these are
  likelier to reach it, judged from titles and lists of files in `topo` and
  `geom-brep`, with no diff read, so others are not ruled out: 10923, 10891,
  11043, 10977, 10934, 10504, 10527, 10873, 10925, 11005.
- Next step: print the refusal of node 93 at `Interval` first. Its decision's
  name likely picks one of those without a bisect.
>>>>>>> origin/main
