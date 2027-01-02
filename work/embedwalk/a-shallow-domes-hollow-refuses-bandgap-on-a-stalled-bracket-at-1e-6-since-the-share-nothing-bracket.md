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

## Traced (2026-12-28): the two faces are 0.05 apart, so a valid body is lost

`2v1` is the vessel's own dome, the sphere of radius `0.5 + 1e-9` above its
circle at height 0.6. `5v5` is the hollow's inner wall, the cylinder of radius
0.45, up to the inner dome's circle at `0.6 - 1.62e-6`. Their least distance is
the wall's thickness, 0.05, or `5e4·ε` at ε 1e-6. The hollow is embedded and is
refused. It is refused in all five poses at gap 1e-9 (the same pair, lower ends
`1.62e-6` and, off the dyadic grid, `1.54e-6`), and at neither other gap. At ε
1e-9 the test's own gaps are all `Embedded`, and nearby ones are not (below).

**The lower end is a height, not the faces' distance.** `1.62e-6` is how far the
inner wall's top circle stands below the dome's. Read as boxes over a whole turn,
the two faces overlap in plan and part in height alone, by that. The bracket
shows the 0.05 only when its cells beside the two circles are narrow enough round
the axis for their boxes to part in plan, and until then no halving raises the
lower end. Two rounds that do not are a stall (`geom_core::descent`'s
`PATIENCE`), and a stall with the lower end in the band is `BandGap`. By
reading: the levels were not printed.

**How thick a wall is refused**: up to 0.28 of the radius, and it is embedded
from 0.30, alike at ε 1e-6 and 1e-9 and at radius 0.5 and 0.05 (at 0.5: refused
at 0.14, embedded at 0.15). It takes the two circles' heights being about 1 to
10 ε apart, the band. An exact hemisphere, whose circles are level, is embedded
at every thickness from 0.004 to 0.96 of the radius, and so is every dome read
whose circles are 12 ε apart or more. A sweep of 17 thicknesses, two radii and
eight heights, at `f64`, as built, on main `82e48cc9ed`; a few of the domes were
refused earlier, by the profile or by the shell. At ε 1.37e-12 it says nothing:
the gaps it needs are lost in the radius's rounding.

**The upper end moved on 2026-12-27**, from `0.4664854095225935` to
`0.6448601190654789`, the lower end unmoved to the last digit, with PR 9588
(`3b289eb4f8`; its first parent `b8e0a5103c` passes under the pin, and the merge
fails it). That PR moves where a face's window starts on a periodic axis, and so
the stations that the upper end is read at. The body and the verdict are the
same. The row was red at 1e-6 on main from then until PR 12057, because the pin
named the old upper end. It now pins the refusal, its two faces and the lower
end alone.

## Fix

The faces are apart past the band, so refine the bracket past the stall (or hand the pair back to the walk as `Open`) so the hollow is embedded again, then lift the pin.

The row is pinned red at 1e-6 (`test_utils::pinned_red::row`) on this item.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --ignore-default-filter -E 'test(=a_shallow_dome_holds_at_its_circle::a_shallow_dome_holds_along_its_circle_at_f64)'` (passes under the pin; remove the pin to see the refusal).
