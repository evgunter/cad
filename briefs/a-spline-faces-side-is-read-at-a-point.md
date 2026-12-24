# Unit: which side of a spline face its loops bound is read at a point clear of them

Row (P1): `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, "The design for the sites that stand", **unit 4, the spline face**. Rule: `docs/DESIGN.md` `[topology.operators]`, "Which way a loop turns"; `[topology.tiers]`, "What it cannot read, it refuses as undecided"; `[failure]`, "A cap decides whether there is an answer, never which". The planar reader: `crates/topo/src/loop_winding/turn.rs` (PR 10435; read its body, and the module docs in full). Common brief: `briefs/implementer-common.md`. Branch `scalar/a-spline-faces-side-is-read-at-a-point` from `origin/main`.

**Today** `spline_trim::chart_side` sums the loops' signed area in the chart, turns it into a lower bound on a mean width in metres (`Tiling`, its floors, `CHART_RUNGS`, `AREA_PIECES`, `TILE_READS`), and holds that against ε as `LoopWindingRead::RingRun`, through `loop_winding::winding_refined`. Two things are wrong with it:

- **A mean width is no distance.** A face 5ε wide that nothing within ε can turn over reads `Thin`.
- **Check 6 passes what it does not read** (`validate.rs`, `if let Ok(side) = chart_side(…)`). Every variant of `ChartSideUnread` is an exemption, the spent budgets among them, so a larger cap can turn an answer into a refusal, and a wall inside out can pass as sound.

`spline_trim::loops::loops_bound_a_region`, on which a face's volume rests, reads each loop by the same sum.

**What I believe, to be checked and not followed.** The rule asks for a point that the loops wind round and that every edge stands ε or farther from, in space. `Trim::place` answers most of that today for one query: whether every piece of the trim is clear of it past a band, in metres, by the arms of the chart in a window round the *query*, and on which side it lies. A reader made of such queries needs no area, no bound on the metric over the whole face, no tiles and no floors: only a search for a point, and the sign with which the loops pass round it. That also reads a loop that winds a closed channel, since the boundary on either side of the point says which way it runs. If it holds, a good part of the `Tiling` machinery goes.

## Report to me before you build

Measure first, then send one message (`send_message` to `@parent`) with your answers and your proposal. **Do not build the reader before I answer**; go on with what does not hang on it.

1. **What passes unread today.** An instrument, not in the diff, over the fast suites of `topo`, `sweep`, `verbs`, `editor-core`, `step-import` and `step-export`, at ε 1e-9 and 1e-6: every spline face that check 6 and `loops_bound_a_region` read, its answer or its variant, and whether the body passed. By name, whatever passed unread. This says what a refusal would cost.
2. **What a movement by ε in space is in the chart.** The planar proof is about a loop's points that move by less than ε. State it for a point of a spline face: over what neighbourhood the arms have to hold, what a fitted image's allowance adds, what the band has to be (`Trim::place` asks for clear *past* the band, which is Kε, where the rule asks for ε: a point ε clear is enough). A proof, not a sample.
3. **Where to look for the point**, so that no thin face is missed that main reads today, and what it costs beside today's reading. The planar search (`turn.rs`) misses some points, and they are filed; do not copy it without asking whether it fits a chart.
4. **What becomes of each variant of `ChartSideUnread`** once check 6 refuses what is not read: which are a gap in the kernel (a class of its own, with its row), which an undecided question at ε, which a cap, which another check's. A fold is told today from tiles; say who tells it after.
5. **What is deleted**, by name, and what else reads it (`Tiling::speeds_over`, the area terms, `strip_channel`, `winding_refined`).

## Then

Two PRs, if your answer to 1 says that the second is more than a few lines: the reader, then check 6's refusal. The refusal of an unread turn on a plane is being built in `scalar/check-6-refuses-a-turn-it-cannot-read` (its slit, its three findings): yours is the same rule on another chart, so meet it and do not write a second one.

## Done when

- `chart_side` holds no mean width; `LoopWindingRead::RingRun` and `winding_refined` go if nothing else asks them; DESIGN's *Not yet*, the audit's row and the module docs say what is so.
- No bound on work picks an answer: a search that ends without a point says so, a floor apart from a cap (`work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md`, unit 4, PR 10672).
- Rows at `f64` and `Interval`, at ε 1e-6, 1e-9 and 1e-12, on a face of either sense: strips 1.5, 2.5, 5 and 9ε wide on a sheet whose metric varies a hundredfold over it; one wide at one end; a ring; a tube between two rims; a wall with a collapsed side. Each reddens under a mutant that you name.
- The row that holds the promise: loops moved in space by just under ε never turn over where the reader reads.
- Every spline face of the suites reads as it did or better, and any that reads the *other* way is named and traced. The cost, median and worst, beside today's.

Rows of other programs that touch it: RESTFRONT's `a-wrong-sense-spline-wall-whose-windings-the-strip-form-does-not-read-passes-check-6`, `a-spline-loop-whose-rows-do-not-lift-is-exempt-from-check-6`; BOXFINISH's `a-fold-the-tiles-do-not-resolve-reads-a-side`; SECTARMS has a small open change in `spline_trim.rs` (`sectarms/two-spline-faces-one-surface-2`). Beside you: the cylinder's reader (PR 10675), which touches `loop_winding.rs` and not your files.

Letter H, DUAL: two reviewers on one frozen head. A side read the wrong way passes a body that is inside out.
