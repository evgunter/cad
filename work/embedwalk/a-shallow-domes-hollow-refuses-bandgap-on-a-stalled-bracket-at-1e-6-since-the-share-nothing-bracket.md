---
id: a-shallow-domes-hollow-refuses-bandgap-on-a-stalled-bracket-at-1e-6-since-the-share-nothing-bracket
kind: issue
title: The shallow dome's hollow refuses BandGap at 1e-6 on a share-nothing bracket that stalls with its upper end at 0.47, where the walk certified it embedded before PR 9445
status: open
opened: 2026-12-19
priority: P2
cost: M
refs: [the-share-nothing-brackets-upper-end-narrows-only-with-its-cells-so-in-band-pairs-refuse-at-its-budget-or-a-loose-edge, share-nothing-curved-walls-over-a-whole-turn-keep-a-bracket-lower-end-of-zero-so-they-spend-the-walks-budget]
---

Found by GREEN lane B on 2026-12-19, sorting nightly run 50448586029 (main 819bd42a26).

## What

`a_shallow_dome_holds_at_its_circle::a_shallow_dome_holds_along_its_circle_at_f64` (`crates/sweep/tests/a_shallow_dome_holds_at_its_circle.rs:224`, its pin at :227, the row in `a_shallow_dome_holds_along_its_circle_at_f64_row` at :241, the failing assertion in `assert_embedded` at :196) asserts that the nearly domed vessel and its hollow (`topo::shell` at `t = 0.05`) are `Embedded` at `f64`, in five poses and at three gaps. At ε 1e-6 the hollow at gap 1e-9 (`1e-3·ε`), as built, now refuses:

```
Refused(BandGap { predicate: "self_intersection_gap", a: FaceKey(2v1), b: FaceKey(5v5), separation: (1.6227768081522598e-6, 0.4664854095225935) })
```

with the receipt `candidates: 15, discharged: 8, refused: 1, splits: 2, abandoned: 8`. The row is red at 1e-6 only, from the 2026-12-19 nightly on (green on 12-16, 065417abc3).

Bisected locally (sweep's `all` at opt-level 1, as CI) over main's first-parent merges: it passes at 56f93362ff (PR 9466) and fails at e565440412, the merge of PR 9445 (`embedwalk/slab-caps`, the share-nothing bracket). The two commits between them change no code.

## Why (as far as read)

PR 9445 gives two faces that share nothing one bracket of their least distance (`clearance::least_distance`, `crates/topo/src/clearance.rs:4513`) and refuses `BandGap` when the bracket's lower end is in the band at a stall (`geom_brep::descent`'s two levels that do not narrow it). Here the lower end is `1.62e-6`, inside the band at 1e-6, and the upper end `0.466`, far past it: the stall the PR names as weak evidence ("a `BandGap` whose upper end is past the band may hold a pair a deeper bracket would part"). Whether faces 2v1 and 5v5 are truly a band apart is not traced. Before PR 9445 the walk certified the hollow `Embedded` at this ε.

## Fix

Trace the two faces and their least distance. If they are apart past the band, refine the bracket past the stall (or hand the pair back to the walk as `Open`) so the hollow is embedded again, then lift the pin. If they are a band apart, the refusal is the band's finding and the row's claim is wrong at this gap: re-bless it there.

The row is pinned red at 1e-6 (`test_utils::pinned_red::row`) on this item.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --ignore-default-filter -E 'test(=a_shallow_dome_holds_at_its_circle::a_shallow_dome_holds_along_its_circle_at_f64)'` (passes under the pin; remove the pin to see the refusal).

## Since check 4 reads a crease by the faces' parting (PR 10099)

The pose above is no longer built: a dome `1e-9` short of tangent parts
from its wall by that gap, which is under the band at every ε the suite
runs but `1e-12`, and the revolve refuses the joint (`SliverJoin`). The
row's gaps are now `20ε` and `200ε`, and at 1e-6 its hollow holds with no
pin. The stalled bracket itself is unchanged and has no body here.
