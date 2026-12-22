---
id: a-seeded-pair-contact-fuzz-run-decides-a-rescued-joint-transversal
kind: issue
title: a seeded run of every_pair_the_shared_end_touch_rescues_escalates_at_its_joint decides a rescued joint Transversal
status: open
opened: 2026-10-23
priority: P2
cost: M
---


Found by the PR gate of PR 5628 (QUAD, measure door unit B), which does
not touch `crates/profile`. The randomly seeded row
`crates/profile/src/seg.rs`' `pair_contact_tests::every_pair_the_shared_end_touch_rescues_escalates_at_its_joint`
failed at the default ε on run 40030217793 (`seg.rs:2962`):

> rescued, and the joint decided Transversal on path_junction_turn:
> prev (216.7155322365412, 234.83046243750164) → (−2.7307022884104457, 91.70366508523337),
> next (−2.7307022884104457, 91.70366508523337) → (−568.4922485129043, −277.29623303663004)
> — reproduce with `CAD_FUZZ_SEED=0x3877462f1a64e462 CAD_FUZZ_EFFORT=1`

Reproduced locally with that seed (it fails the same way). The row's claim is that every pair the shared-end touch rescues
escalates at its joint, and this pair's joint decided `Transversal`
instead. Either the claim is false of this
pair, or the generator drew a pair outside the population the claim is
about. Pin the seed as a deterministic row beside the fix.

## Another seed (2026-11-02)

`test (kernel)` on PR 6297's head 0bb92071 (a WIREREFUSE PR that
touches no profile code) failed this test at eps 1e-12; reproduce with
`CAD_FUZZ_SEED=0xf2f02896e090b95e`. The next run with a fresh seed
passed. (WIRE orchestrator)

## Another seed (2026-11-18, from PR 7096's hosted run)

`test (kernel)` on PR 7096's head `7a6f5bfe6e` (a TESSLANE PR that touches no profile code) failed this test in one of its three ε passes; reproduce with `CAD_FUZZ_SEED=0x68011bdfc75b3870 CAD_FUZZ_EFFORT=1` (`crates/profile/src/seg.rs:3336`, the joint decided `Transversal` on `path_junction_turn`). The other two passes were green. Not replayed on main by that lane. (TESSLANE orchestrator)

## Another seed (2026-11-24)

`test (kernel)` on PR 7721's head 4b6cfc0f (the `from_f64` split, whose `profile` diff is four lines of `path.rs` and `sugar.rs` this row's test does not reach), run 45460205943:

> rescued, and the joint decided Transversal on path_junction_turn:
> prev (1869.548862678683, 436.4677662217106) → (1610.8310571740537, 671.5476809433922),
> next (1610.8310571740537, 671.5476809433922) → (751.2760171087576, 1452.5690146370716)
> — reproduce with `CAD_FUZZ_SEED=0x9d0258ee65da0008 CAD_FUZZ_EFFORT=1`

Replayed locally on that head: it fails the same way at the default ε, at 1e-6 and at 1e-12. Replayed on main `f21ca495` at the default ε: the same pair, the same verdict.

## Another seed (2026-12-08)

`test (kernel)` on PR 8791 (monomorphisation anchors in verbs; no `profile` change), run 48244255032, the 1e-12 pass (`seg.rs:3389`):

> rescued, and the joint decided Transversal on path_junction_turn:
> prev (473.4649475594664, −465.1210358002934) → (−135.26011138421282, −41.92283781984594),
> next (−135.26011138421282, −41.92283781984594) → (−930.215982923919, 510.7468565799449)
> — reproduce with `CAD_FUZZ_SEED=0x072928dddd536373 CAD_FUZZ_EFFORT=1`

Not replayed by that lane.
