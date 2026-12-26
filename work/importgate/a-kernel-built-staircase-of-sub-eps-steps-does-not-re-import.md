---
id: a-kernel-built-staircase-of-sub-eps-steps-does-not-re-import
kind: issue
title: A kernel-built staircase of steps under ε does not re-import: no record holds its set, and two ratified sentences disagree
status: closed
opened: 2026-12-23
closed: 2026-12-26
priority: P2
cost: M
design: true
---

Found by the review of PR 10209 (2026-12-23). `topo::union` builds four
posts on one base, their tops at 0, 0.8, 1.6 and 2.4 ε. The body finishes
and exports, and `import_step` refuses the file at the tolerance the body
was built at, in every order of the four `PLANE`s
(`crates/step-import/tests/one_record_forms_its_sets_first.rs`,
`a_chain_no_record_holds_refuses_in_every_order`). Import refused it before
PR 10209 too, as an ambiguity in band at the third top.

Each top reads one locus with the next, so the four records are one set, and
every one of them stands 1.6 ε or more off some other top, so none holds it.

## Two ratified sentences disagree on this body

- DESIGN `[tolerance.boundary]`: "a file the kernel exports from a finished
  body imports, at the tolerance the body was built at, to a body within ε
  of it."
- `crates/topo/README.md` `[topo.one-record.refusal]`: "A class that no
  record holds refuses". PR 8221's decision 1 takes that rule for import's
  sets, over the file's order.

PR 10209 follows the second. Its refusal (`Refusal::Unheld`) names two ways
out, and both import such a file: an ε_in and a run's ε finer than the steps
keep the four records, and an ε_in past the farthest top's distance makes
them one.

## To decide

Which sentence gives way, or how both hold. What the choice is between, not
weighed:

- a set no record holds stays as the records it is where no edge joins its
  faces, as an undecided pair does, so nothing is built on it;
- the set is split at some step, which is a guess at which link to drop, as
  `[topo.one-record.refusal]` says of a class at a glue;
- the promise of `[tolerance.boundary]` excepts such a body.

## Closed

By the first of the three. DESIGN `[topology.conventions]`, as Ev approved it
on PR 10863 (2026-12-26): faces not shown to be one surface stay two, so a set
no record holds stays as the file states it. `[topo.one-record.refusal]` is a
rule for what an operation glues. The staircase imports with its four records
in every order (`a_chain_no_record_holds_stays_whole_in_every_order`).
