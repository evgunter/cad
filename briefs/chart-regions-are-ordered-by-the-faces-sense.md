# Unit: a chart region is ordered by its face's sense, and not by a mean width

Read `briefs/implementer-common.md` first. Row: `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md` (P1), **unit 5** of its plan. Units 3 and 4 are on main once PR 10970 is, so what unit 5 waited for is there. You wrote both, so this says only what is new. Size M, one PR, a single review. Unit 6 (`props`) is not yours: it waits on the at-rest gate's embedding question.

## What is wrong

`crates/topo/src/chart_region.rs`, `ScaledFace::build` turns each loop's polygon counter-clockwise by the sign of `over_lever(2A, P)`, a mean width held against ε (`ChartRegionRead::Orientation`). A loop whose mean width is in the band refuses (`DegenerateLoop`, or escalates), and nothing about any point of it is within ε of being wrong. The page's rule is `[tolerance.margins]`; the row's census has the site.

## What it becomes

The polygon's order is known: the face's sense and its loops' roles say which way each loop runs in its chart, and check 6 holds them against each other. So order it by that and make no decision. The area's magnitude is still wanted by the readers after it, and it is a number there and not a question.

## Settle these first, and send me the answers before you build

1. **Which doors reach `ScaledFace::build`, and has each run check 6 on both bodies before it?** The census inside tier 3 runs beside check 6 or after it, and may read a face that check 6 has just refused. The contact doors, the at-rest gate and the assembly's census may read a body that came by another way. Give a table: door, what has held the sense by then, what a wrong sense would do.
2. **Where one has not:** I expect one of two ways, and which it is depends on the table. Either the door's own refusal comes first, or the loop is read by the reader of unit 4 (`ChartWinding`, `one_region`), which says its turn or why it cannot. A polygon that is clipped in the wrong order must not give an answer in silence: say what stops that.
3. **The pair's charts.** Two faces are read in one chart. Where the second face's image comes through a reflection (the module says itself that a reflection does not fix the orientation), the sense has to be read with it. Say where that sign is known, and that it is a structure and not a measurement.
4. **A ring** contributes `|2A|` and its perimeter to the shared-area margin. With the order known, what does a ring whose polygon comes out with the other sign mean: a defect to refuse, or a sliver whose rounding is larger than its area? The second must not be read as a defect.

## What it must not do

- Change the shared-area margin (`ChartRegionRead::Area`, `CylinderBandArea`): it has its own row, `whether-two-faces-share-an-area-is-held-against-epsilon-as-a-mean-width`.
- Turn a refusal into a claim of `Empty`. A pair that was undecided may now be answered; it may not be answered *apart* because its polygon was clipped the wrong way round.

## What I read at the end

- The table, in the PR body.
- A body with a trim strip a few ε wide whose contact refused before and is read now, and the same strip under a flipped sense, which refuses and names why.
- What moved: the verdicts of the census over the fast suites of `topo`, `sweep` and `editor-core`, before and after, at ε 1e-9 and 1e-6, compared through to the finding. Each one that moved is named.
- `ChartRegionRead::Orientation` and `DegenerateLoop`, if nothing asks them any more, go with their roster rows and their Python tags. Search the tools that read source text as well (`tools/k-lint/tests/predicate_roster.rs`): no workspace run compiles them.
- The row's end: unit 5 done, unit 6 stands and what it waits on.

## Added 2026-12-25 09:55Z: a loop round a hole, on a chart that is closed both ways

On a torus (and on a spline chart closed in both channels) a loop that winds neither channel bounds a disc and the rest of the surface, and both are regions. A face that is the rest of it has its loop run the other way about its material, and it is **sound**: check 6's lane built one, a donut less a cap (`briefs/the-torus-is-claimed-once.md`). So on those charts:

- a turn against the sense is not `SenseInverted`, and "a body that check 6 accepts holds no such face" is not true there;
- the loop's polygon is the **hole**, and not the face. The door on main takes it as the face whichever way it runs, so two faces that share an area outside the disc may read `Empty`. The reviewer of PR 11058 is asked to show whether they do.

With the sense in hand the door can tell the two apart. The least that is right is a typed refusal that says the face is the rest of the surface round its loop, for every reading that takes the polygon as the region. A reading that answers there (an area shared with a rest is never empty but where the other face lies in the hole) is welcome if it is short.

Rows: a torus face with a four-sided patch cut out (two arcs along each channel, so that the trims are straight in the chart) against a face elsewhere on that torus, against one inside the hole, and against one across its edge.

## Added 2026-12-25 10:20Z: shown, and this unit goes before the torus's census

The reviewer showed it: `briefs/reports/review-loop-that-winds-c.md`, and the row `work/scalar/the-region-door-reads-the-rest-of-a-torus-as-its-hole.md` on `scalar/orchestrator` (P1), which this unit closes. Besides a wrong `Empty` for a face elsewhere there is a wrong `PositiveArea` for a face inside the hole, so both answers are refused or read right. Its tables (`rest_of_a_torus::c_the_rest_against_patches`, seed in the report) are the test.

Today check 6 refuses such a face, so no finished body reaches the door. The torus's cover census stops that, and waits for this unit. So this comes first once PR 11058 is merged: if the rest of unit 5 needs longer, send this part as a PR of its own.
