## For Ev

**Recommendation (likely): one final state, settling points 1 to 6.** Both loops stop on what they observe of themselves. No site holds a count of float spacings, and every refusal's reason is read from an `Interval` enclosure.

**Terms.**
- *March*: the `f64` tracer that walks an intersection curve. Newton *settles* each state onto both surfaces.
- *Limb 2*: the edge certificate's bound on how far the curve stands from its surface, refined in rounds that halve the worst spans.
- *Spacing*: the gap between adjacent floats at a coordinate's size.
- *Cell* of a state: the box between the floats adjacent to each of its coordinates, the finest place the state can be named.

**1. What the march accepts.**
- Newton keeps its fixed cap (8 iterations) and its early exit at 1% of ε. It keeps the lowest-residual state it reached.
- A state is kept where that residual is within `SSI_SETTLE_MAX`·ε. That number stays: it is the certificate's share of ε, a budget like the fit's deviation share, not a statement about rounding.
- A state not kept is read once at `Interval`, over its **cell** rather than at its point:
  - Zero outside the enclosure: the state is readably off the curve. `StepRefinementFailed`, as today.
  - Zero inside: the floats cannot name a better state here. `SettlingUnresolvable`, carrying the enclosure and, for each frame the residual is read in (world, partner, chart), the coordinate's size and its spacing in metres. The coarsest of these names the lever. That is an exact comparison of facts.
- Deleted: `Readout` (and `louder`, `or_chart`), `SSI_QUADRIC_NOISE_ULPS`, `SSI_SPLINE_NOISE_ULPS`, `MarchTol`'s `settle`, and the refusal at mint. The step test reads ε plus the start state's own residual, as its doc already says.

**2. The carrier net's width number.** Delete `CarrierNet::rounding` and `NetSize.rounding`. Once the stop and the story below are in place, nothing reads them.

**3. Limb 2's stop and its kernel-limit story.**
- *Stop:* a span is at its floor once two halvings in a row fail to halve its bound. It is then no longer offered for halving, and the rounds end when none is left. That is the "two in a row" (`PATIENCE`) rule of the crate's `descent` module, applied per span. `limb2_quick` already stops on "a halving that no longer halves". `round_floored` and `ROUND_FLOOR_FACTOR` go.
- *The stop travels with the result:* floor, stall or work wall.
- *The story* is read from that stop, and a cause is claimed only from an enclosure:
  - **Wall:** the work budget ran out.
  - **Floor or stall:** read the distance at one point of the worst span at `Interval`.
    - If it is within the band, the bound over the span is what failed: last resort, no cause claimed.
    - If it reaches zero and passes ε, the point itself cannot be read at this tolerance, and the refusal names the coarse coordinate.
- `KERNEL_LIMIT_ROUNDING_FACTOR` and `KERNEL_LIMIT_EXTENT_FACTOR` go.

**4. "Split the edge into shorter edges": remove it.** Limb 2's net is written in the surface's own chart frame (`chart_frame(&twin)`), whose origin does not follow the edge. A shorter piece of a far edge stands just as far from that origin and rounds the same, so in today's code the lever is never true by construction (likely; read, not run). If the closed-form net is later re-posed (anchored at its own span), the far placement stops costing digits and no edge-length lever is needed either.

**5. Re-posing the march's residual: a separate row, not part of this answer.** Reading the residual about a frame local to the operands, and holding a far curved partner about a point of its patch, is owed under the ratified rule "re-posing, never charging", whatever is decided here. It is not a fork. It is what turns the in-box refusals into certifications. For example, a plane against a spline wall at 520 m with ε = 1e-12, an admitted run, refuses today only because the residual is read in world coordinates (8 × 1.14e-13 ≈ 0.91ε). Sequence it after 1 to 3.

**6. "Float rounding" (`crates/geom-core/README.md`): add two sentences.** They bind future work, so they are your call.
> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates, and its refusal names the stop that ended it and reads its cause from an enclosure. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of it standing for a computation's error is an estimate no site holds, and an enclosure's builder holds error terms only until they are the enclosure's ends."

- The first sentence settles what the brief could not class.
- The second says outright that the cell test and `exhaust`'s finest-cell floor are allowed and the ulp counts are not, and puts `ssi/compensated.rs` (an enclosure builder: double-word arithmetic with proved error terms, returning an `Interval`) outside the principle. Under PR 8299's sentence read literally, its `f64` error terms would be "combined", so that clause is worth saying.
- The `crates/geom-brep/README.md` paragraph on limb 2 (which names `round_floored` and the two factors) is reworded to match. Its story's shape (bound, extent, width) came from the PR 5728 fork you approved. The factors are agent text that landed with code.

**Why the cell and not the point (likely; the one place I still differ from both other reports).** A state can be stuck one float away from the curve: the correction rounds away, so the state does not move. Its point reading then has a narrow enclosure around a nonzero residual, which excludes zero, and that would be told as "Newton failed". This is most likely on a chart lane, where the state is a pair of parameters and one parameter gap times the surface's speed is the floor. Over the cell, the enclosure contains the root's neighbourhood, so it reaches zero and the floats are correctly blamed. The cell contains the point, so it never wrongly says "the floats cannot do better" where the point reading would show zero excluded by more than the cell's spread.

**What this final state makes true:**
- No march refuses for a state it never tried.
- A target too fine for the coordinates no longer loses a branch.
- Limb 2 is read on its lowest round. More rounds can pass more edges and never fewer (sure).
- No story claims a cause without an enclosure showing it.

**What stays possible:** a refusal inside the box at an admitted ε. The admission rule protects verdicts through K's headroom, not a certificate held under ε. That refusal is now told honestly, and the re-posings in point 5 shrink it.

**Reversible:** yes. Nothing new is stored, and the change is local to `ssi`, `pcurve_cache` and `recourse`.

**Confidence:**
- Point 1: likely.
- Points 2 and 3: likely.
- Point 4: likely, since the frame is the surface's.
- Point 5 being its own row: sure.
- Point 6's wording: unsure. The sentences are mine and need your judgement.

## For the orchestrator

**What moved me, and what did not:**
- *Moved (1):* `SSI_SETTLE_MAX` is a share of ε, the certificate's budget, not a rounding figure. Keeping it lets the march refuse with the specific lever before the certificate spends work. I withdraw deleting it.
- *Moved (2):* nothing reads the net's width number once the stop and the story change, so delete it. I withdraw "keep it, renamed".
- *Moved (3):* the per-span floor of two failed halvings is better than my bare `descent` stall. It answers the liveness gap the current doc admits, and the wall-time cost the third report raises (0.3 to 1.2 s per refusing row up to `SSI_HULL_WORK`). The other report's point reading supplies the cause, which a stop alone cannot tell. I combine the two: the stop says which stop fired, and the point reading says why.
- *Moved (4):* checked `chart_frame(&twin)` at the `framed_carrier_net` call sites (`pcurve_cache.rs` around 4371/4429, `by_turn_rows.rs`). The frame is the surface's own, so I drop my "keep the arm where the frame follows the edge": it never does.
- *Moved (5):* re-posing is already owed under ratified text, so it is a row, not part of this fork.
- *Moved (6):* I adopted the third report's explicit clause on spacing being a fact, since the cell test relies on it, and its enclosure-builder clause. I kept them to two sentences.
- *Not moved:* a point reading versus a cell reading at a short stop (argued above). Neither other report addresses the case of a state stuck one float off the curve.
- *Second report's sub-choice:* it would name both levers on a chart lane. I take the third report's exact comparison of per-frame spacings in metres instead.

**Errors in my first report:**
- I called `CarrierNet::rounding` "keep and rename"; superseded.
- I tied the kernel-limit lever to the frame's origin; settled by the read above.

**Not measured.** I made no worktree and ran nothing. These rest on reading:
- whether every state kept today stays kept (it should: same budget, and the lowest residual is never higher);
- the cost of rounds under the per-span floor;
- whether the 520 m wall certifies after the point 5 re-posing.

The smallest measurements that would settle them, in order:
1. Per-span floor plus deleting the width number: rounds and wall time on the refusing rows at 1e-12 (`work/shell/main-red-two-review-4781-rows-refuse-at-limb-2s-kernel-limit-since-5728.md` is the fixture).
2. Newton keeping its lowest state, with `Readout` deleted: run `tests/m5_pr7_ssi.rs` near its `SettlingUnresolvable` pins, `implicit_chart_section.rs` and `plane_nurbs_readings.rs`.

**Off-question items** (the other two reports already list most of them):
- the slab bisection in `march.rs` reads any Newton failure as "outside";
- the comment on `SsiError::end`'s `SettlingUnresolvable` arm says "decided exactly", which is wrong under this design (it becomes an undecided arm);
- `scripts/gates/bare-rounding-sites.tsv` cannot see a "spacing × count" site, so a gate row or a pattern for it belongs with the track;
- `ssi/compensated.rs` belongs beside `geom_core::exact`, a move with no design implication.
