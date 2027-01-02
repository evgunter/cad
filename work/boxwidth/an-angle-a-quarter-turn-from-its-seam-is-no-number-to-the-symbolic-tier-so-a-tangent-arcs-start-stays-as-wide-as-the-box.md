---
id: an-angle-a-quarter-turn-from-its-seam-is-no-number-to-the-symbolic-tier-so-a-tangent-arcs-start-stays-as-wide-as-the-box
kind: issue
title: The symbolic tier reads no number in atan2(r, 0), so a cut fillet's arc starts at a minimum it cannot take, and the walk of a line and its tangent arc refuses over a box
status: open
opened: 2026-12-26
priority: P1
cost: M
branch: boxfinish/a-search-over-a-box-holds-no-more-than-it-reads
---

**The document.** The L of `after-two-arcs-are-left-unread-over-a-box-a-search-spends-seconds-and-settles-nothing`: its inner
corner rounded at 0.2, one wall at `1 + s`, extruded 1 m, its lower half cut off by a slab, `s = ± 1e-3`.

**What is so** (main `f53f2eb43b`, ε 1e-9, `Sym<Interval>`). On the cut face, a line runs into the fillet's arc and touches it at
the vertex they share. `geom_brep::curve_pair::meet` refuses the pair on `EdgePairPose::LevelArc`, `[-15.7, 15.7]`. The reading
that would have answered before it is `EdgePairPose::FoundRun`, `[0, 3.2e-4]`, whose form holds the arc's start as
`min(atan2(r², 0), 0)`. The two ends of the arc stand at a quarter turn and at zero. `atan2(0, N)` folds to 0 where `N` is
non-negative by its form (`sym::combine`); `atan2(Y, 0)` folds to nothing, so the read at `min` has no enclosure of it and
declines. The start keeps its value's enclosure, `±3.1e-4` on a leaf of 6e-5.

Over a box where the RADIUS moves, `atan2(0, 0.2 + s)` does not fold either: its sign is a fact of the box and not of the form.

**Tried on the pair alone**, in a throwaway tree: `atan2(Y, 0) = π/2` where `Y` is positive by its form or by the certified read
that `min` takes, and `atan2(0, N) = 0` by the same read. `meet` then answers with one meeting in each of ten boxes, up to ±1e-2
for the wall and ±1e-3 for the radius, and the search past the shared end is not asked. Not yet run on the documents.

**Next to it**: `a-circles-closed-foot-leaves-a-second-order-remainder-in-its-gap-over-a-box`, whose rule is for `sin` and `cos` of
an `atan2` and is in work with the arcsine's.

**Done** when the L, by its wall and by its radius, answers over ±1e-3 without that search, or this row says what stops it.

On main `e3c2872b30` (2026-12-26) `meet` still refuses the pair on `LevelArc`; the reading behind it now shows the two apart (PR 10556).

## Whose it is (2026-12-26)

The half that reads the form is built in the arcsine's unit (`boxfinish/the-sine-and-cosine-of-an-arcsine`, at `98347dfebb`, not merged):
`atan2(Y, 0)` is a quarter turn where `Y` has a sign by its form. On the pair alone `meet` then answers at every box tried where the wall
moves, up to ±1e-2, where main refuses from ±1e-4 up. The whole document was not run on it.

**What stays open here is the boxed radius**, refused at ±3e-4 and ±1e-3 there as on main. A radius `0.2 + s` has no sign in its form, and
the tier reads none off the box, so the sign that the trial above read off it is not to be built. Where the arc's start is written, the
quarter turn may be known outright; which site writes it has not been found.
