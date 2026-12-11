## For Ev

**Recommendation (likely).** Neither loop should hold a number for how large rounding is. Three rules replace both numbers:

1. **A stop is observed, never predicted.** A loop ends when its steps stop lowering the lowest value it has reached, and reads that lowest value. This is already the crate's stop rule (`geom_brep::descent`); these two loops are the ones that also predict a floor.
2. **Why it stopped is a point reading at `Interval`.** Where a loop stops short, the quantity is read at that one point as an enclosure and decided against the band like any reading. An enclosure that reaches zero and passes the target says, by construction, "the kernel cannot read this finer here".
3. **The spacing of floats is a fact, not a rounding bound.** A site may hold it and compare it exactly. It only names whose coordinates are coarse in a refusal's words, and is never multiplied by a count.

The stop has one plainly right answer. The real choice is what the refusal says (A, B or C below).

**Terms.**
- *March*: the `f64` tracer that walks an intersection curve. Each step ends with Newton corrections that *settle* the state onto both surfaces. Its states are candidates; a certificate re-derives them at `Interval`.
- *Limb 2*: the edge certificate's bound on how far an edge's curve stands from its surface, refined in *rounds* that halve the worst spans.
- *Net*: the curve as control points with `Interval` coordinates, written in the surface's frame.
- *Spacing*: the gap between adjacent floats at a coordinate's size (1.1e-13 m at 1 km).
- *Kernel limit*: the refusal for "the certificate did not get under ε and measured no miss".

### Premise check

1. **The two numbers are different kinds.**
   - The march's `Readout.noise` is a fitted count (2 or 8) times the spacing. It is an `f64` estimate of the residual's rounding that is read, combined (`max`, `louder`) and decided (past ε/2 it refuses), so it is a rounding bound in the principle's sense. (sure)
   - `CarrierNet::rounding` is an enclosure's width, the `Interval` lane's own product. At a parameter-family scalar it is the data's spread, so its name says two things.
   - At that site the principle reads on the three constants beside it: 16 and 16 ("the composite adds a few roundings") and `64 · extent · f64::EPSILON` ("the extent's rounding"). (likely)
2. **Each number decides something a user reads.** "Not a verdict's charge" is true of bodies. But one number picks `SettlingUnresolvable` ("move the geometry nearer the origin") over `StepRefinementFailed` ("the march's own limit"), and the others pick "split the edge into shorter edges" over the last resort. Under `[tolerance.recourse]` the recourse is part of the decision. (sure)
3. **The stop and the story are two questions.** The stop needs no number. Limb 2 already runs under the descent rule, with `round_floored` as "one stop more". (sure for limb 2, likely for Newton)
4. **Most of what the march's number catches is a frame, not `f64`'s limit.**
   - In the session box at ε = 1e-9 the estimate never reaches Newton's 1%·ε target (8 × 1.1e-13 m against 1e-11 m). It acts only below ε ≈ 1e-10, on chart parameters far from zero, and on a curved partner with a far centre. (sure, arithmetic)
   - The far partner is a stored form that loses digits: `(|p − c|² − r²)/2r` read from the centre, the surface twin of the far-centre conic. It is owed the same re-posing (held about a point of the patch it serves). Its lever today, "use a curved partner whose radius is nearer the face's own size", is not one a user holds. (likely)
5. **Both fitted stories can be wrong today.** (likely; read, not run)
   - The spline count's own doc says "not a bound". A wall that needs more than 8 spacings fails Newton and is told "the march's own limit", while the code beside it asserts scale "refuses first".
   - "Shorter edges" is inferred from a width near `extent · 2⁻⁵²`, but the net is written in the surface's stored frame, which does not follow the edge.

### Final states

**A. Observe the stop; read the reason at a point (recommended).**
- **March.**
  - Newton keeps its fixed cap of 8 and its early exit at 1%·ε, which is a share of ε and not a rounding size. Within the cap it keeps the lowest-residual state and stops once two corrections in a row fail to lower it.
  - A state is kept where that residual is within `SSI_SETTLE_MAX`·ε.
  - `Readout`, both `NOISE_ULPS` constants, `louder`, `or_chart` and `MarchTol`'s `settle` go. Minting a march tolerance can no longer refuse.
- **A state not kept** is read once at `Interval`, the residual's enclosure at that point:
  - It excludes zero: the state is readably off the curve and Newton failed. This is `StepRefinementFailed`, as today.
  - It reaches zero and passes the target: `SettlingUnresolvable`, carrying the enclosure and, for each frame the residual passes through (world, partner, chart), the coordinate's size there and its spacing. The frame with the coarsest spacing in metres names the lever. That comparison is exact.
- **Limb 2.**
  - `round_floored`, `ROUND_FLOOR_FACTOR`, `CarrierNet::rounding` and `NetSize.rounding` go. Rounds end on the descent rule and the work bounds.
  - The kernel limit carries the distance read at one point of the worst span, in place of (bound, width, extent) and two factors.
  - If the point reads within the band, the bound over the span is what failed: last resort, no cause claimed.
  - If the point reaches zero and passes ε, the point itself is unreadable at this tolerance. This is the "ill-posed formula lands in the band, terminal" case of "Float rounding".
  - A lever is named only where the coarse coordinate is one the user moves. "Shorter edges" is named only where the frame's origin follows the edge; a coordinate fixed by the surface's radius or stored origin names none.
- **Makes true.**
  - Every state settles as fine as it can, not to an estimate at the operands' furthest reach.
  - A branch near the origin of far-reaching operands marches.
  - Every state kept today is still kept, since its passing residual is within ε/2 and the lowest is no higher. (likely)
  - Limb 2 is read on the lowest round, so more rounds can pass more edges and never fewer. (sure)
  - A story claims a cause only on an enclosure.
- **Leaves possible.**
  - An enclosure wider than a sharper reader would give, so "cannot read finer" is about the kernel as built.
  - A refusal in the box at an admitted ε. The admission rule covers `f64` verdicts with K's headroom, not a certificate under ε, so that zone stays, and it is told honestly.
- **Reversible:** yes; nothing new is stored.

**B. Keep predicting, through the one `Tolerance` door.** The march's floor becomes the admission floor scaled to the states' reach (16 unit roundoffs), as the rounding reach `R` is already read.
- For: rounding keeps one home and one constant, and the refusal comes before any work.
- Against:
  - It is still an `f64` value for the size of rounding that is compared, so the pending sentence would need an exception.
  - 16 is a short chain's count, and a spline evaluation is not a short chain, so it stays fitted and can be wrong both ways.
  - It refuses more than today (quadric pairs go from 2 to 16) and settles every state to the furthest reach's floor.
  - It has no form at limb 2.

**C. A without the point reading.** A state that will not settle, or a bound that stalls, ends as a kernel limit with the measured value and the spacing as data, claiming no cause.
- For: the least code, and nothing asserts a cause.
- Against: the user loses a true lever ("move nearer the origin") that `[tolerance.recourse]` says is always offered.
- C is A's first step, and reversible into A.

I lean A. C is defensible if a refusal reachable only near ε's minimum does not earn a reading of its own.

**Set aside: `ssi/compensated.rs`.** It is out of the principle's scope. Its error terms leave it only as an `Interval`'s ends, and nothing at `f64` decides on them. It is `Interval` arithmetic, the same kind as outward rounding, and the gate's "error-free transformation" reason already fits. (likely)

### Worked examples (numbers illustrative)

- **Plane × spline wall at 600 m, ε = 1e-12.**
  - Today: 8 × 1.1e-13 = 9.1e-13 > ε/2, so it refuses before marching, though the measured need was 4 to 6 spacings.
  - Under A it marches. A state whose corrections stop at 4.6e-13 is kept, and the certificate decides.
  - A state that stops at 6.5e-13 is read at a point, say [−1.2e-12, 1.3e-12]. That reaches zero and passes 5e-13, so the refusal says the residual reads no finer than 1.3e-12 m where coordinates stand 600 m from zero, 1.1e-13 m apart. Lever: move nearer the origin.
- **A rim circle on a 335 m cylinder, ε = 1e-12** (a pinned red row: extent 670.8, bound 1.33e-12).
  - Today the width is within 64 × 670 × 2.2e-16, so the story is "split the edge into shorter edges". Half the rim still stands 335 m from the axis in the frame the net is written in, so it rounds the same. (likely)
  - Under A the point reading reaches zero and passes ε, and the coarse coordinate is the radius. No lever is claimed: last resort. The kernel owes the re-posing, anchoring each span at its own point, which is an open row.

### Ratified text I would change

- **"Float rounding"** (yours, PR 6329; the two sentences of PR 8299 pending). The pending sentence does not say whether spacing, or an enclosure's width, is "a rounding bound", which is why these sites could not be classed. I propose stating it, as a fork for you and not as my reading of your principle:
  - "The spacing of adjacent floats at a coordinate says where a value can be stored and is not a rounding bound: a site may hold it and compare it exactly, and never multiplies it by a count to stand for a computation's error."
  - "A loop that refines toward a target stops, short of it, when its steps stop lowering the lowest value reached; why is read at a point at `Interval`."
  - "An enclosure's builder holds error terms only until they are the enclosure's ends."
- **`crates/geom-brep/README.md`, C2's limb-2 paragraph** (`round_floored`, the two factors).
  - The kernel-limit story's shape (bound, extent, width; "near the width: the input's extent") is the converged text of the fork on PR 5728, which you approved with "this seems good".
  - The factors and `round_floored` are agent text that landed with code.
  - A changes what "near" means (a point reading) and when the extent is named.
- **The march's readout** is agent design from PR 3707, a month before PR 6329. I found no comment of yours on it.

### Feasibility, said separately

- Without `round_floored`, a refusing edge spends rounds up to the existing work bound (`SSI_HULL_WORK`; its doc records 0.3 to 1.2 s for the worst rows). (unsure on the measured cost)
- If that matters, the exact early stop is a break whose point value lands in the band. It sits beside the existing "a break's value past the band" stop and needs no factor.

## For the orchestrator

- **Nothing was run.** Every claim is from reading `origin/main` at `863b3823a0`. No worktree was made, and nothing was left on disk.
- **Brief corrections.**
  - `kernel_limit_end` does not read `rounding`. It reads `NetSize.width` (the net's whole width, remainder included) and `extent`. Only `round_floored` reads `rounding`, and the README says the stop's and the story's factors are separate constants.
  - The march site is not on the bare-rounding list: `scripts/gates/bare-rounding-sites.tsv` has no `ssi/march.rs` row. The gate sees `f64::EPSILON` and `running`'s doors, not a count times `finest_at(..).width()`, so the class "spacing × count" is invisible to it. `recourse.rs`'s one `re-pose` row is `kernel_limit_end`'s `EPSILON`. `projected.rs`'s row is `segment_form_sup`'s `rounding_charge`, a different site.
  - A third loop already has the exact form: `exhaust::SweepFloor::mint` refuses a floor below the finest cell, where a split returns the cell itself. That is the model for rule 3 and needs no change. `props::quad::Run`'s `FLOOR_SHARE` is a fourth: it reads a round's own split, dimensionless.
- **Provenance limits.** The checkout is grafted at 2026-11-01, so `git log -S` could not date `round_floored`, the README paragraph or the march constants. I used PR search instead: 3707 (the march readout), 5728 (fork row 203) and 7350. I did not read review threads beyond Ev's own comments on 3707 and 5728.
- **Assumed.** `SSI_SETTLE_MAX` (0.5·ε) and `SSI_NEWTON_TOL` stay: they are shares of ε, like the fit's deviation share. A point enclosure of each lane's residual is at hand (`enclose::implicit_enclosure` over a degenerate `Box3`, `NurbsBoxes::rect_box` with `compensated::nurbs_point`, `ImplicitForm`'s floor and ceiling in metres); I checked that the functions exist, not their widths.
- **Details for the unit.**
  - The step's residual test reads `tol.meters() + tol.settling()`. Under A it reads ε plus the start state's own residual, which is how the module doc already words it.
  - `SsiError::end`'s comment on `SettlingUnresolvable` says "decided exactly". That holds for `FloorUnresolvable` only. Under A the arm is an enclosure in the band (an undecided arm, not sign-certain).
- **Suggested cut, smallest first.**
  1. Limb 2: delete `round_floored` and the `rounding` fields, and measure rounds and wall time on the refusing rows at 1e-12.
  2. Newton: lowest state within the cap, delete `Readout`; differential at 1e-12 and on the far-partner rows (`tests/m5_pr7_ssi.rs` near its `SettlingUnresolvable` pins, `implicit_chart_section.rs`, `plane_nurbs_readings.rs`).
  3. The point readings and the two stories.
  4. The re-posings, each its own row: the partner read about a point of the patch, and span anchoring.
  - Ev's PR 7140 condition: I expect no newly refusing class from steps 1 and 2; step 3 changes words only.
- **Defects off the question** (I am read-only; these belong on ONEROUND's re-posing row or as rows of their own).
  - `PARTNER_SCALE`'s lever offers "or a coarser tolerance" beside other levers. `[tolerance.recourse]` allows loosening only as a last resort where no other recourse exists.
  - The `StepRefinementFailed` arm's comment ("settling a coordinate scale cannot resolve refuses first") rests on `SSI_SPLINE_NOISE_ULPS` being a bound, which its doc denies.
  - The "shorter edges" ending is probably unfounded where the reach is the surface's radius (`Limb2Net::of` frames at `chart_frame(&twin)`, the stored frame). `work/shell/main-red-two-review-4781-rows-refuse-at-limb-2s-kernel-limit-since-5728.md` is a fixture to check it on, and `work/shell/the-closed-form-net-builder-rounds-at-a-km-radius-not-at-the-span.md` is the re-posing it waits on.
  - `CarrierNet::rounding`'s doc says that at a family scalar it is "the data's spread over the box". The name is wrong there whatever is decided.
  - `compensated.rs` is enclosure arithmetic living under `ssi`. Its home is beside `geom_core::exact` and `Interval`; this is a move with no design implication.
- **Not weighed.** Raising ε's minimum so that no in-box certificate can stall (fork 203's follow-up "ε_min against the certification constant"). It would make the in-box refusal unreachable, but the constant cannot be derived (it depends on each reader's formula length and frame), and far partners and chart parameters lie outside the box rule. It is a separate question for Ev if wanted.
