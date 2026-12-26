---
id: a-boxed-loft-section-refuses-a-flip-crossing-on-pcurve-iso-boundary-since-pr-9677
kind: issue
title: Since PR 9677, the drive over a loft section's width refuses its one leaf with a FlipCrossing on pcurve_iso_boundary (Positive to Zero) where it certified
status: closed
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-24
pr: 10661
branch: boxfinish/the-edge-rule-on-main
---

Found by GREEN lane B on 2026-12-23, sorting the two `editor-core` rows CIW added to `work/green/main-red-six-sweep-loft-rows-are-red-on-main-at-5d6d276dc2.md`.

## What

`m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure` (`crates/editor-core/tests/m10_4_stackup_interval.rs:1807`, its pin there, the row after it) lofts a section whose width is a seed `w`. It drives `w`'s box, and asserts that the box certifies in one leaf. Since PR 9677 (`embedsmooth/loft-shared-row`, merge f243c72b6e), that leaf refuses:

```
a boxed section certifies at Interval: Some(FlipCrossing { flipped: FlipEvidence { first: Verdict { node: RecipeNodeId(MintId { ordinal: 30, .. }), role: Choice, flip: VerdictFlip { predicate: "pcurve_iso_boundary", from: Positive, to: Zero } }, .. } })
```

The receipt is `certified: 0, refused: 1, splits: 0`, where `certified: 1` was pinned. It passes at f2a51e8cb0 (the merge's first parent) and fails at f243c72b6e. Both builds were local, editor-core's `all` at opt-level 1. The nightly shows it green on 12-20 and red on 12-21, and probe run 51236225142 shows it red on main.

## Why (not traced)

PR 9677 states a loft's junctions as shared rows of both walls' charts. It says that at `Interval` a junction held in wide enclosures reads no identity (`one_row` answers `Nets`) and can be held on one wall. So the witness and the box's leaf may state one junction differently, and the leaf then reads an iso-boundary check whose sign the witness did not record. That is a guess, not traced: which junction, and whether the flip is that posture or a defect, are open.

## Fix

Trace the flipped verdict (recipe node ordinal 30) on the witness and on the leaf. If the leaf states a junction on one wall where the witness states a shared row, decide whether the drive should read the two alike (one statement at every scalar of a run), or whether the box's refusal is the honest reading. Then lift the pin, or re-bless the row with the reason.

The row is pinned red (`test_utils::pinned_red::row`) on this item.

Reproduce: `cargo nextest run -p editor-core --ignore-default-filter -E 'test(=m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure)'` (passes under the pin; remove it to see the refusal).

## Merged from `main-red-a-boxed-lofts-build-parts-from-its-witness-at-pcurve-iso-boundary` (2026-12-24, tracker clean-up)

**Where the two records part.** Before the loft's finish, while its walls' rows are minted: entry 770 of the node's record, on `boxfinish/delete-sweep-leaf-switch`. There the box lane goes on to certify an edge (`session_box_reach`, `nurbs_span_meter`), and `f64` reads a row's interval (`pcurve_interval_meter`). They do not part there at a box of no width.

`the_lanes_record_alike_at_the_nominal_interval::loft_prism` is red on main too, at the nominal. Its first difference is the same two routes, `pcurve_interval_meter` against `session_box_reach`. That the two tests have one cause is inferred, not traced.

Band P2 → P1 (2026-12-24) with the merged row, which was P1.

## Traced on `loft_prism`, and cured on PR 10036's head (2026-12-24, ATTEMPTS)

On main `9a29b55b9a2`, `loft_prism`, each of its 26 variables alone at ±1e-3, one
leaf: `state_junction` (`crates/sweep/src/loft.rs`) is handed `Ok` at all 104
junctions at `f64`, and `Err(OneWall::Nets)` at all 104 over the box. The choice
is `one_row`'s comparison of the two walls' stored copies, and nothing records
it. Variables 8, 10, 24 and 25 decide everything and are refused `Parted`; the
other 22 stop undecided.

On PR 10036's head `cb69f0cc21` those four certify, and none parts. Its changes
move to a new branch from main, where the four are worth reading again.

## Closed

The loft states the junction of two walls as the row it built, and nothing compares the two copies (`crates/sweep/src/loft.rs`). So the box and its witness take one route, and `m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure` certifies its one leaf with its pin off.
