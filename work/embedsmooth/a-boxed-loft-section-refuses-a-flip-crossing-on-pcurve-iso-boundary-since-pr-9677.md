---
id: a-boxed-loft-section-refuses-a-flip-crossing-on-pcurve-iso-boundary-since-pr-9677
kind: issue
title: Since PR 9677, the drive over a loft section's width refuses its one leaf with a FlipCrossing on pcurve_iso_boundary (Positive to Zero) where it certified
status: closed
opened: 2026-12-23
priority: P2
cost: M
closed: 2026-12-23
pr: 10036
branch: boxfinish/a-wall-is-compared-with-its-edge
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

## Closed

The loft states the junction of two walls as the row it built, and nothing compares the two copies (`crates/sweep/src/loft.rs`). So the box and its witness take one route, and `m10_4_stackup_interval::a_loft_section_seed_rides_the_section_to_the_measure` certifies its one leaf with its pin off.
