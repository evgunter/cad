REST ASK SECOND LOOK
**PR 10220 at `2445efaae3`. Verdict: NOT-MERGEABLE-AS-IS, for one new MAJOR.** Both old MAJORs are mended at the root. But a rod with a round cross hole, an everyday body, is refused with the rests asked and embeds without.

Probes: `embed/rest-ask-review-ebeaf1` at `234a281405`. "Off" below is this head with no rest asked. I built no separate main. eps is 1e-9 unless said.

## New MAJOR. A cross-drilled rod is refused. DEMONSTRATED. Code.
A cylinder of diameter `z` and length `2z`, less a round through-hole square to its axis (`topo::subtract`). 20 mm rod, four poses each:

| hole over rod | off | on |
|---|---|---|
| 0.1 | 4/4 embedded, 4 to 6 s | **"turned" refused**, 70 s; the rest 16 to 19 s |
| 0.4 | 4/4, 4 to 6 s | **"turned" refused**, 68 s; the rest 13 to 15 s |
| 0.8 | 4/4, 5 to 10 s | **"turned" refused**, 156 s; the rest 12 to 19 s |
| square hole | 4/4 | 4/4, under 1 s |

- With the 0.4 hole it is also refused at 1 m as built (179 s) and at 5 mm turned. Both embed off.
- The refusal: `BracketBudget`, 4,096 cuts, naming `Rest` of a **spline edge** (both ends shared) against a **cylinder face** of 4 edges. Both heads end at `Leave`, at 10.94 eps, and the low end reaches **9.934 eps** of the 10 it needs. So the rest all but clears, and the cuts run out.
- Cause: **not traced**. The refused face is a cylinder, so PR 10176's spline *faces* do not obviously reach it. I did not run `3c6a59a7dd`, or the pipe change you have in flight. If either is meant to mend it, please have this body asked there.
- You asked me not to time pipes. I give times because this is a refusal, and a minute or more of reading on the way to it.
- The row's sentence "None that embeds without it was refused with it" (:220) has to change.
- Not known: whether the first head refused it too. I had no such body then.

## 1. The two MAJORs
**Small turned parts: mended at the root.** Every cell walk in `part_distance.rs` now goes through one cut, `cell_halves` by `longer_side`, and the second way is gone. On against off, 0.3 mm to 100 m, whole and as 1 and 4 rad wedges:
- Countersink, cone tip, teardrop: 135 of 135 each. `lentil`: 159 of 159 finished. `spin-biconvex`: 12 of 12.
- **Shapes the author has not seen**: counterbore, O-ring groove, bead, nozzle, pulley, needle, rivet: 81 of 81 each. A plate drilled and countersunk by a boolean: 12 of 12.
- At eps 1e-6 and 1e-12, five families: the same verdicts on and off.

**The apple's panic: mended at the root.** The foot is held to the sheet where a chart place is made, so no reader gets one off it. No embedding question panicked in any run.
- `apple1` 135 of 135; `p-apple` 30 of 30; goblet 93 of 93 finished, and 20 of 20 more at the small sizes my time limit had cut.
- **Not seen before**: a barely-apple, an apple cored off its axis, a half apple, an apple run into a cone: 81 of 81 each.
- A very wide apple (bulge 5) cut to a 1 rad wedge **100 m** across: 2 of 16 poses refuse `BandGap`, and 16 of 16 embed off. At 1 m and 50 mm, 16 of 16 embed. MINOR, for its size: a tracker line will do.

## 2. MINORs and style
- **M1 (what is lost)**: row done, but for the sentence above. **The PR body is not**: it says "being mended", and still holds the old list and the old costs.
- **M2 (the 10 to 11 eps bar)**: accepted for the bar. The README now gives about 10.97 eps, and my table agrees: 10.1 to 10.95 refuse, 10.99 clears, in three poses each.
  - **Left**: an edge that rises to just under 11 eps, dips, and *then leaves for good* still refuses as a `Sliver` (2 in 310 ridges). It has a head and a rest, and the README beside it still says that how low a head runs is not asked. The page should say that a head ends at the first place that will do. The body's "such an edge is all head" is wrong for this shape.
- **M3 (refusal texts)**: done, and well. `StrangerPart::Rest`, `RunFloor` naming its part, `HeadFloor` without the grid, and `length` defined case by case.
- **M4 (thin lens)**: tracked as P2. Accepted.
- **M5 (tracker)**: the axis row is closed. **`a-circle-edge-on-the-lofted-leafs-…` is still open at P1 and still says that the wiring waits on it.** Ask the body again and close it, or name it in the PR.
- **M6 (no small body)**: done. I ran 5 of the rows' size and pose cases on the first head: 3 refuse and 2 panic, so the rows can go red.
- **Reach guard**: dropped with its reason. Accepted.
- **Style**: one cell cut, one home for the poses, the module docs, `ask` split in four, and the slab's bar at its true place with a slab just either side: all done. `rest_reads` is kept, and says that it is not `ask`: accepted.

## 3. What the fix pass brought in
- **A second copy. Style, sure.** `on_the_sheet` (`part_distance.rs:2639`) works out the apex's angle by `acos(-R/r)`. `geom::sheet_apex(R, r).v` is that angle, calls itself "its one home", and takes care at a horn, where `acos` is ill-conditioned. I found no wrong verdict from it.
- **New constants**: none that a verdict rests on. `BAR` in the slab's test is a test's own.
- **Rests no longer asked**: none found. `ask_rest` keeps the order and the short-head test.
- **Returns wrongly accepted**: none in 310 ridges.
- **Rows that cannot go red**: none found. With no rest asked, the two returning-edge rows go red; with the short head tested at the level, they and its own row do. The row says itself that dropping the `short_head` call altogether is caught by nothing: honest, and worth a row when a body is known.

## 4. The design text
The README's embedding section says what the code does at this head, but for the dip above. Its two *Not yet* marks are right.

## Executed, and only read
- **Executed**: 25 body families on and off; 310 ridges and 10 peaks; two planted faults; the first head's binary on 5 row cases.
- **Only read**: the merges' resolutions, PRs 10325, 10176 and 10153, the tour, `sweep`'s slow rows, clippy.
- One slip, caught: my first build failed, and I ran an old binary. Those results were thrown away and nothing here comes from them.
