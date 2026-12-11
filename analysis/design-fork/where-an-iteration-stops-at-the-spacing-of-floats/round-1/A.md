## For Ev

**Recommendation (likely).** Neither iteration needs a number saying how large rounding is. Each should stop on what its own iterates show: the state stops improving, or a span's bound stops halving. Each refusal's story should then be *which stop fired*, carried as data. That deletes `Readout`, the two `*_NOISE_ULPS` counts, `ROUND_FLOOR_FACTOR`, `NetSize.rounding`, both `KERNEL_LIMIT_*` factors and the "split the edge into shorter edges" arm. No ratified text has to change: after this both sites obey "at `f64` nothing reads, combines or decides [a rounding bound]" as written. I propose one added sentence for "Float rounding" (end of this section). That sentence binds future work, so it is your call.

**Premise check (sure).** The brief asks "what number does such an iteration stop on, and is it a rounding bound?" That question already assumes a number. There are two different kinds of float-spacing fact in the tree:
- *The spacing of adjacent floats at a coordinate* (`exhaust::coordinate_gap`, `finest_at`). This is an exact fact about representable numbers. `SweepFloor::mint` decides on it exactly ("below which the split of that cell returns the cell itself"). It is not an estimate, and it is fine.
- *An ulp count times that spacing*, or *an enclosure width times a factor*. These are predictions of how much rounding a computation will have. Their own docs say so: "1.3 to 2 times the measured need, not a bound"; "an order of magnitude". Those are the rounding bounds the principle forbids.

The march's own record shows the prediction is the wrong kind of thing. It misses in both directions:
- Too optimistic: a branch was lost at 2 ulps and found at 4.
- Too pessimistic: it refuses up front from the far corner of a box, before any state has been tried.

### 1. The march's settle target (`ssi/march.rs`)

**Today.** `MarchTol::mint` predicts noise from the box and ulp counts. It sets Newton's target to max(1%·ε, noise). It refuses `SettlingUnresolvable` before marching if that target is past ε/2. `newton_refine` returns `None` if the target is not met within 8 iterations.

**Proposed final state:**
- Newton targets 1%·ε only (`SSI_NEWTON_TOL`; a fraction of ε, not a rounding figure).
- It keeps the best state it saw (lowest residual), and stops at the target, at the fixed cap (D9), or when a correction no longer moves the state.
- The settled state carries its own residual, an `f64` value taken as exact under `[simple.conditioned]`.
- It is accepted where that residual is at most `SSI_SETTLE_MAX`·ε. That constant is about how much room the certificate needs, not about rounding, so it stays.
- The step test's "ε plus the settle" becomes ε plus the start state's own residual, which is what its doc already says.
- **Only on a refusal**, the residual is read once at `Interval` at that state:
  - If the enclosure reaches zero, the coordinates there cannot read the residual finer than the enclosure's width. The march refuses `SettlingUnresolvable`, and the payload carries the state's coordinates (where it is), that width, and the lane that reads it. The width is the Interval lane's own bound, which the principle allows.
  - Otherwise Newton failed on its own terms, and it is `StepRefinementFailed`, with its existing story.
- One `settle` function serves every caller of `settling()`: boundary crossings, `corner_crossing`, `settle_crossing`, `refine`.

**What it makes true:**
- No march refuses for a state it never tried.
- A target too fine for the coordinates can no longer lose a branch: missing the target is no longer a failure; only a residual past ε/2 is.
- "The coordinates are too coarse" is said only when an enclosure shows it, so the story is right by construction.

**What it removes:** `Readout` (`spatial`, `on_operands`, `about_partner`, `louder`, `or_chart`), `SSI_QUADRIC_NOISE_ULPS`, `SSI_SPLINE_NOISE_ULPS`, and `ReachBound::Domain`: states lie on the geometry, so the domain never bounds them.

**Sub-choice (unsure).** On a chart lane, the residual depends on both the chart parameters and world coordinates. Telling which one binds would mean comparing two estimates again. I would name both levers on that lane (the existing `CHART_SCALE` text nearly does already) rather than pick one.

**Reversible:** yes, it is local to `ssi`.

**Alternative 1b: stop on stagnation only, no Interval read.** Classify any refusal past ε/2 after the state stopped moving as `SettlingUnresolvable`.
- For: cheaper and simpler.
- Against: a Newton stall caused by conditioning would tell the coordinate-scale story. The cause would then be inferred, not shown.
- I lean against it.

**Alternative 1c: keep it as it is and exempt it as an "untrusted generator heuristic."**
- Against: it keeps the fitted counts, the up-front refusal from a box corner, and the measured branch loss. It also needs a carve-out from your sentence.
- Not recommended.

### 2. The carrier net's refinement stop and the kernel-limit story

**Today.**
- `round_floored` stops limb 2's rounds once three things hold: the bound did not halve since the last round, it is within 16× the net's `rounding` (the widest control before the Taylor remainder), and that rounding is at least 16·ε.
- `kernel_limit_end` then works out after the fact why it stopped. It compares the bound with 16× `width` (the whole width, remainder included) and that width with 64·extent·2⁻⁵², and picks one of three stories.
- `subdivide_until` knows which stop actually ended the rounds (clear, floor, idle stall, or work wall), but drops it: "which stop spoke is not read here".
- So "the carrier's own rounding" is described twice and read two different ways (`rounding` for the stop, `width` for the story). That is a sign the concept is wrong, not that the two need reconciling.

**Proposed final state:**
- **Per-span floor.** A span is at its floor once two successive halvings each failed to halve its bound. It is then no longer offered for halving. The rounds end when no uncleared span is left to halve (the loop's existing "exhausted" stop).
  - `limb2_quick` already stops this way ("a halving that no longer halves the bound"), so this makes one rule out of two.
  - "Two in a row" is the same `PATIENCE` the crate's `descent` module already uses.
  - Why halving is the right test: if a span's bound is b(h) = c·h² + r, where c·h² is what refinement removes and r is what it cannot, then failing to halve means r > c·h²/2. The non-removable part dominates, and nothing has to name r.
  - This also fixes the liveness gap the current doc admits: with one net-wide rounding, a window can be stopped while its own parts would still fall.
- **The stop travels with the result.** `Subdivided::Bound` carries which stop ended it: Floor, Stall or Wall.
- **The `KernelLimit` story is read off that stop:**
  - Floor or Stall: no refinement lowers the bound at this placement. It is the kernel's approximation limit, with the last-resort story `[tolerance.recourse]` prescribes.
  - Wall: the work budget ran out before the bound was settled.

  The bound, the extent and the uncleared spans stay in the payload.

**What it removes:** `CarrierNet::rounding`, `NetSize.rounding`, `round_floored`, `ROUND_FLOOR_FACTOR`, `KERNEL_LIMIT_ROUNDING_FACTOR`, `KERNEL_LIMIT_EXTENT_FACTOR`, and the "split the edge into shorter edges" arm. I believe that arm is wrong (likely):
- Its only fixture is a 12 km line along a cylinder axis, run at ε = 1e-12 with `fine_band`. Its far end sits about 12000 m from the plane's frame origin, so its controls round at about ulp(12000) ≈ 1.8e-12 m.
- Splitting the edge leaves its far piece just as far out, so the advice would not help.
- That setup is also below the admission rule's least ε: 16·u·box/(K−1) ≈ 2e-12 m at a box of about 10 km. No admitted run reaches it, and inside an admitted run the residue is the last-resort limit.

**Reversible:** yes. The cost is liveness only: a falsely frozen span refuses, it never passes a bound wrongly.

### 3. The neighbour, `ssi/compensated.rs` (sure)

This is a builder of an enclosure, not a site that holds a rounding bound. Its `err` terms are proved double-word bounds (Joldes, Muller and Popescu), and its output is an `Interval`. It is the Interval lane's own machinery, just as outward rounding is, so it is outside the principle's scope. I would set it aside.

### Ratified text

Nothing needs changing. Proposed addition to "Float rounding" in `crates/geom-core/README.md`, for your sign-off:

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates, and its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, decided exactly; a count of ulps of it is an estimate, which no site holds."

**Confidence:**
- Premise correction: sure.
- Recommendation for the march: likely.
- Recommendation for limb 2: likely.
- The "shorter edges" arm being wrong: likely (reasoned from the code, not run).
- The exact pass/fail effect on the current corpus: unknown. An implementer has to measure it; it is not the justification for the change.

## For the orchestrator

- **Brief accuracy.**
  - The brief says the kernel limit "reads the same width". It does not: the stop reads `NetSize.rounding` (no remainder) and `kernel_limit_end` reads `NetSize.width` (remainder included). Both docs call their value "the carrier's own rounding".
  - `subdivide_until` discards which stop fired ("which stop spoke is not read here"). That is the root of the after-the-fact story.
- **Not checked:**
  - Whether every `LocalSystem` can evaluate its residual at `Interval` (surfaces are generic over the scalar, so it looks feasible).
  - Whether `Hull` can track a parent bound per span across rounds; spans are rebuilt from their cuts each round, so the parent can be matched by break range.
  - I ran nothing and created no worktree; there is nothing to clean up.
- **Off-question, worth filing:**
  - (a) `closed_form_limb2.rs` `a_twelve_kilometre_edge_refuses_as_the_kernel_limit_at_its_extent` pins a story that is outside admission and whose lever likely does not help.
  - (b) `topo::census::SPAN_PRECISION_RECOURSE` also tells a "shorter edges" story off an f64 span charge. It is the same family of after-the-fact story and is worth checking under the same track.
- **Where to look:**
  - `props::quad::run` (`FLOOR_SHARE`, removable share) is the precedent for "stop on the part refinement removes".
  - The `descent` module doc already lists the lanes that read their own floor.
