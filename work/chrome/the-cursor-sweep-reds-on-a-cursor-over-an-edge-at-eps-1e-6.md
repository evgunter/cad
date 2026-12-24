---
id: the-cursor-sweep-reds-on-a-cursor-over-an-edge-at-eps-1e-6
kind: issue
title: viewer's cursor sweep expects no refusal, and a drawn cursor over a slab's edge answers Ambiguous at eps 1e-6
status: closed
opened: 2026-12-07
closed: 2026-12-24
priority: P4
cost: E
refs: [8613]
---


## Finding

`viewer::all review_gui2_r2::cursors_across_the_pane_never_disagree_with_the_id_map`
(`crates/viewer/tests/review_gui2_r2.rs`) went red at `CAD_TOLERANCE_EPS=1e-6` on PR 8613's
head `4feb5ab8522` (run 47724856629, `test (app)`), with the seed its fuzz line printed:
`CAD_FUZZ_SEED=0xf14c4e403a69151a`, effort 1.

The row draws cursors over the pane and unwraps the pick with `.expect("no refusal")`. One drawn
cursor's ray meets the slab (0.03 by 0.02 by 0.01) beside its vertical edge at x = 0.03,
y = 0.02, and the pick answers `Ambiguous` with two hits on the two lateral faces that meet
there: `t` 0.06198096857305638 at (0.03, 0.019992397, 0.000955441) and `t` 0.06199000300081851
at (0.029998638, 0.02, 0.000950755). The hits are 9e-6 apart along the ray.

Not established: whether `Ambiguous` is the right answer for that ray at ε 1e-6 (the row was not
replayed, and the band the pick ties two hits within was not read). The body is all planes and
the pick names faces of the B-rep, so nothing PR 8613 changes (how a curved face is meshed) is
on the path; it was found there because that run drew this seed.

## Fix

Replay the seed at ε 1e-6 first. If the tie is the pick's contract (two faces within its band of
one another along the ray), the sweep takes `Ambiguous` as a typed answer and goes on, and the
cursor is pinned as a deterministic row that expects it. If it is not, the pick is the defect
and the cursor is its witness.

## Closed (2026-12-24, tracker clean-up): merged into `the-pick-fuzzer-expects-no-ambiguous-pick-at-coarse-eps`

The same premise in a second fuzzer: a pick near an edge never answers `Ambiguous`. The seed is carried there.
