---
id: a-merge-run-is-left-on-one-record-on-its-pairwise-verdicts
kind: issue
title: A merge run is left on one record on its pairwise margins, not on one verdict read over every face the act moves
status: closed
opened: 2026-11-11
closed: 2026-12-26
priority: P2
cost: H
design: true
---


Found building the one-record act (PR 6505, fix pass 2). The merge
decides a run's faces one carrier pair by pair across its edges
(`Body::faces_continue`, each pair read over its two faces'
`pair_extent`). Its act (`Body::one_record_of_run`,
`crates/topo/src/one_record.rs`) then leaves the whole run on one
record. `[coincidence.door]` reads a verdict once over the decided
faces and every face it moves. A chain of pairs each Zero over its own
two faces can stand up to the band times its length apart end to end,
and no reading covers the run's whole extent.

Today the act's write gate certifies every moved boundary on the kept
chart, so a run whose far member stands off the kept record refuses
rather than shipping wrong. Wanted: the run's verdict read once over
the run (the merge's token's extent), refusing with the coincidence
decision's lever where it is in band, or a ruling that pairwise reading
suffices for a run.

## Read 2026-12-26 (nothing run)

`Body::one_record_of_run` no longer exists. `merge_coplanar_faces_staged`
(`merge_faces.rs`) still joins a run's faces pair by pair
(`faces_continue`), but the act now takes one token for the whole run:
`Body::class_token` (`one_record.rs`) collects each record the run wears
with the closure of faces it would move, and `mint` keeps a record only if
it holds every cell the act moves, else `ClassUnheld`, which the merge
returns as `MergeCoplanarError::ClassUnheld`. That looks like the first of
the two outcomes the row asks for. The refusal carries its lever too:
`ClassUnheld::refusal` gives the worst cell's margin where the reading is
in band or only bounded, with `CLASS_LEVER` ("tighten ε below the gap
between the faces, ..."). By reading, nothing the row asks for is left, so
the next step is to check it against its owner's intent and close it.

## Closed

Read a second time on 2026-12-26 (nothing run). The run's verdict is read once
over the run: `merge_coplanar_faces` mints one token per run through
`Body::class_token` before any surgery, and `mint` keeps a record only where
`worst_cell` reads every boundary cell of every face the act moves Zero against
it, so a chain of pairs each Zero refuses where its ends stand apart. The
refusal is `MergeCoplanarError::ClassUnheld`, whose text offers `CLASS_LEVER`
in band. The pairs (`faces_continue`) now only propose the run.
