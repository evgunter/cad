---
id: a-seeded-pair-contact-fuzz-run-decides-a-rescued-joint-transversal
kind: issue
title: The shared-end rescue's fuzz row finds rescued pairs whose joint decides (Transversal, and once Tangent) instead of escalating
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

## Merged from `a-rescued-adjacent-pair-whose-joint-decides-tangent` (2026-12-24, tracker clean-up)

*The shared-end rescue's joint-coupling fuzzer finds a pair whose joint decides Tangent*

### What

`crates/profile/src/seg.rs`, `pair_contact_tests::every_pair_the_shared_end_touch_rescues_escalates_at_its_joint`
(a shape-1 fuzzer, `test_utils::fuzz`), went red on hosted CI at the
default ε on PR 5635 (CI run 40023948365, job 120655712172). That PR
does not touch `crates/profile`. The row's claim is that every pair
`touches_only_near_the_shared_end` rescues also escalates at
`joint_tangency`. This draw breaks it: the pair was rescued, and the
joint DECIDED `Tangent` on `path_junction_turn`.

```text
prev (529.9224040052325, -386.85094177922434) → (-4.670652184157155, -9.718533077548313)
next (-4.670652184157155, -9.718533077548313) → (-344353.06262695126, 242913.2618424182)
CAD_FUZZ_SEED=0x092282367a715284 CAD_FUZZ_EFFORT=1
```

Here the short leg arrives (the reversed-traversal arm) and the long
leg is about 4·10⁵ m. Per the row's docs, a joint that decides where
the pair pass escalated lets a loop through that the pair pass
escalated. That is either a soundness question for the rescue rule or
a gap in the row's own model of the joint's lever. Undiagnosed. The
first step is to replay the seed and pin it as a deterministic row
beside the fix (discipline §8).

## Another seed (2026-12-27)

At ε = 1e-6 the joint decides `Tangent` on `PathJunctionTurn`, two lines, with
`CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_SEED=0xbe93401452ef6c27 CAD_FUZZ_EFFORT=1`.
Replayed on main the same day: the same pair, the same verdict.
`plane_differential::every_row_shows_the_differences_it_lists`, which runs this
row, fails with it.
(ONEROUND, the profile's far arcs)
