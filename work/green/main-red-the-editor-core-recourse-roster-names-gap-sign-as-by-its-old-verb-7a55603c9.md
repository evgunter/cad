---
id: main-red-the-editor-core-recourse-roster-names-gap-sign-as-by-its-old-verb-7a55603c9
kind: issue
title: main red: editor-core recourse_roster::every_decided_name_is_read_and_every_site_is_listed at 7a55603c9, at_rest's gap_sign_as site listed as MeasureVerb::Gap, read as PairMeasure::Gap
status: closed
opened: 2026-12-06
priority: P2
cost: C
closed: 2026-12-22
---



Found by the one-walk unit's fix pass (PR 8456) running `editor-core`'s
slow set on the merge base `7a55603c9` and on its head: red on both with
the same text; no open row names it (the two open roster rows,
`a-src-change-that-moves-a-decide-site-skips-its-crates-recourse-roster`
and CIW's geom-brep one, are about the class and another crate).

## Measured

`crates/editor-core/tests/recourse_roster.rs`, line 154:

```
an indirect site not listed: checks/at_rest.rs: gap_sign_as: crate::measure::PairMeasure::Gap
a listed indirect site the census no longer finds: checks/at_rest.rs: gap_sign_as: crate::measure::MeasureVerb::Gap
```

`crates/editor-core/src/checks/at_rest.rs`'s `gap_sign_as` reads
`PairMeasure::Gap` since FORMWORDS' `d421f8182` (a measure between two
references is its own type, `PairMeasure`); the roster still lists the
site under `MeasureVerb::Gap`. A slow-set row, so the PR gate did not run
it. Likely the one-line re-spelling of the roster's entry.

**Closed 2026-12-22**: PR 9852 deletes editor-core's roster (PR 9460's step 2).
