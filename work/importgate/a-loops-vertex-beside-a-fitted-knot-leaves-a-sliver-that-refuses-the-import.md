---
id: a-loops-vertex-beside-a-fitted-knot-leaves-a-sliver-that-refuses-the-import
kind: issue
title: A loop's vertex just beside a fitted knot leaves a sliver span, and the edge's meeting there refuses the import
status: closed
opened: 2027-01-02
priority: P2
cost: M
closed: 2027-01-02
---

## What

Found by reading bored balls back from STEP, on main `15b92f8b5bd`. A ball of radius
10 cm with a bore of radius 6.5 mm, 0.5 µm off its centre, builds and exports at ε 1e-9, and its
import refuses: "the meeting reading of two edges did not settle"
(`PairWalkRead::OneStretch`). So does a 100 m ball bored 2 mm off centre at ε 1e-6, by
the same charge beside a sliver of 1.9e-12.

**Since PR 11224** (`2db5e2c2fe7`, a fitted section holds only the spans it needs).
Both read at its first parent `0395ab8a0e8`, and refuse at the merge.

## Why

The meeting is the ordinary one, of two edges at the vertex that they share, with no
gap between them. No wrong step is taken and no pose stands on the line: a bound is
far too wide.

1. A loop's spans are eighths halved (`first_breaks`,
   `crates/geom-brep/src/ssi/fit.rs:85`), so its knots stand at even places. Near
   symmetry the loop's vertex falls beside one. Here the edge starts at
   -0.0156250000003246 and its next knot is -1/64, 3.2e-13 on.
2. Over that sliver the bound on the importer's own carrier's second derivative
   (`accel_upper_bound_over`, `crates/geom/src/curves/nurbs.rs:1698`) reads 2.4e6.
   The edge next to it, of the same loop, reads 0.257.
3. The pair's proof (`strayed` and `off_chord`,
   `crates/geom-brep/src/curve_pair/walk.rs:1931` and `:582`) takes that bound for the
   whole piece, so it charges half the arc's length, 9.75e-9 m, where the edge next to
   it is charged 7.3e-15. The band leaves 9e-9 m at ε 1e-9. The pieces are at their
   last size, so the pair refuses.

Before PR 11224 the knots stood at the march's samples. The same ball's nearest knot
to a vertex was 1e-4 off or more.

## How often

146 balls of 10 cm with bores up to about 2 µm off centre, at ε 1e-9 on main. They are
the part of a wider draw that was written in its time limit, so this is no rate for
ordinary bodies:

| least gap from an edge's end to its next knot, in the file | read | refused so | refused otherwise |
|---|---|---|---|
| under 1e-11 | 59 | 10 | 4 |
| wider | 73 | 0 | 0 |

So a sliver is needed, and is not enough. A bore exactly on centre has no fitted edge
and is not affected. All ten came from our own exporter; no other system's file was
tried. Nor was any reader but this one asked what it makes of such a sliver.

P2, as the bodies are ordinary in size and at the default ε but the bore has to
stand within microns of the centre.

## Not the row beside it

`work/attempts/a-strayed-pairs-arc-is-charged-whole-at-its-fastest-leg.md` is of the
same charge at a crease. This edge has none, and its speed is even, so a charge leg by
leg at the speed would come to the same.

## PR 11743 does not reach it

That PR cuts a whole loop at the knot nearest its vertex, where the knot is within ε/16
(`opened`, `crates/step-import/src/build.rs`). On its head `ee9b08e9234`, the ten balls
of 10 cm at ε 1e-9 and two of 100 m at 1e-6 all still refuse, by the same sliver.

These loops have two edges each, so no edge is a whole loop. `opened` takes its other
arm and cuts the loop in the middle of the part that the edge leaves out, which is
harmless. The sliver comes after it, in `params`, at the call of
`NurbsCurve3::cut_to` (`build.rs:5223` on that head;
`crates/geom/src/curves/nurbs.rs:2437`), which cuts the turn at the edge's own two ends.

`cut_to` does move an end onto a knot, but only within the rounding of the end
(`END_ROUNDINGS`). Here the slivers stand past that and far within ε/16:

| balls | sliver | rounding, about | ε/16 |
|---|---|---|---|
| ten of 10 cm, ε 1e-9 | 2e-15 to 2e-13 m | 7e-16 m | 6e-11 m |
| two of 100 m, ε 1e-6 | 2e-10 and 6e-10 m | 7e-13 m | 6e-8 m |

So a cut at the knot would have to be made there, for each end of an arc. `cut_to` knows
no ε, and the kernel cuts its own sections by it, so the caller is the one that could
say how near is near. Not tried.

## Closed

The caller says it, as above. `params` cuts each end of an arc at the knot beside it
(`knot_beside`): one within ε/16 along the curve, that stands at the built vertex no
worse than the end itself does, by the run's band. That is the rule by which a whole
loop is cut (`opened`). The vertex does not move, so two edges that share it still meet
there: neither is cut at a knot past ε of it where its own end is within.

Both files read, the 10 cm ball at ε 1e-9 and the 100 m one at 1e-6, and both refuse
as before with the rule off. `a_ball_bored_beside_its_centre_reads_back` holds it.
