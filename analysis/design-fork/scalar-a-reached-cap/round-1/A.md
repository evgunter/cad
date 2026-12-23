REPORT A: a-reached-cap

## Recommendation (likely)

**A reached cap is not one thing, and only one of its kinds is "a cap reached" in Ev's sense.** A loop that refines until it resolves can stop short of an answer in exactly two ways, and the kernel already has words for both (`geom_brep::descent::Stop`, `topo::props::settle::Stop`):

- **floor**: refinement stopped paying (idle rounds, float resolution, a bound that no longer falls). More work would not help. This is the existing kernel-limit class (`Refusal::Unsettled`, "loosen the tolerance, as a last resort; may indicate a kernel bug").
- **wall**: the work allowed ran out while refinement was still paying. More work would help. This is Ev's "always reachable in principle", and it is the only thing the new class covers.

The rule I recommend, as five statements:

1. **Every refinement returns what it reached and why it stopped.** `[tolerance.measure]` already says this of a measurement; it is the general rule.
2. **A wall is never what ends a loop; it only ends it sooner.** Every loop ends by itself (answer, a reading definite in the band, or its floor). So "stopped at the wall" always means "still narrowing, stopped for cost". Where a floor and a wall end the same round, the floor speaks (`descent`'s precedence, already in code).
3. **A stop at the wall is one typed refusal, with a standing of its own** (working name `Refusal::Spent`). It names the wall, its unit, the work allowed, and sits beside what the site reached. It blames neither the input nor the kernel. If what was reached is itself definite on the refused side, the refusal is the decision's own and not this one (`[tolerance.recourse]` (iv)).
4. **The work allowed chooses between an answer and no answer, never between two answers.** A constant whose value changes the bits of a successful answer is sizing, part of the build, and stays a constant.
5. **Its recourse is the work allowed: one work scale, stated where ε is stated**, default 1, multiplying every question's wall. It lands with the class, because it is the recourse, and a refusal may offer only "a change that would answer the refusal" (`[tolerance.recourse]`).

The reason: today the same event (work ran out) stands under every class the kernel has, and the opposite event (a stall) is filed with it. The missing concept is the **stop** as something separate from the **reading it stopped on**. Sites turn a stop into a verdict ("miss", "unsupported", "a double root", "no root", in band), and the verdict's class then blames somebody.

## Premise check

- **"Has no typed refusal of its own" is true of the standing, not of the idea.** `[failure]` already ratifies "one fixed bound on its work, in its own unit ... its refusal reads that bound", and `descent.rs` already types `Stop::{Stall, Wall(W)}` for four loops (offset fit, limb 2's hull, limb 3's cover, the clearance bracket). The measurement door has `Stop::{Settled, Met, Floor, Wall, Band}`. What is absent: a kernel-wide home, a standing, and the other ~40 refusing sites on it.
- **The row's sketch ("one cap-reached refusal ... a census of the kernel's caps, moved onto it") would move stalls and float-resolution stops onto it too.** That offers "more work" where no work helps. `bisect.rs`'s own doc says two suite rows run past `PIECE_BUDGET` "by construction, each a reading with no answer outside the band".
- **Ev's own question on PR 8918 ("is this a 'prevent running forever' kind of cap or something else?") is the split above.** A loop that only its cap ends is the first kind, and under statement 2 it is a defect: it lacks a floor.
- **"Fixed constant" is provisional in Ev's words** (`work/quad/log.md`, PR 6102: "fixed constant for now because it's easy and we can change it later"; `work/embed/log.md`, PR 7101: "a backstop against an ask that does not end, not a sharp bound").

## What the sites are (census of ~150 constants; about a third refuse)

Not caps in the sense above:
- **Sizing** (initial pieces, sample counts, schedules): `CLOSED_FORM_SPANS`, `EXTENT_PIECES`, `SSI_CERT_SPANS`, `PXN_FIT_SAMPLES`, `ENCLOSURE_PIECES`. A refusal that follows from too coarse a sizing that nothing refines is a floor at round zero (`work/ssiedge/plane-nurbs-certificate-bound-does-not-refine-with-eps.md` is this).
- **Float-resolution stops**: `HALVINGS` 52/1100, `CROSSING_HALVINGS`, `NEAR_HALVINGS`, `INVERT_DEPTH`, `PIECE_DEPTH`, `CELL_DEPTH`, clearance's depth 40. These are floors.
- **Admission limits on input**: `MAX_NESTING` (three crates), `eval/parts.rs` `MAX_DEPTH`, STEP's `CONVERSION_DEPTH_LIMIT`, `MAX_WINDING`, `MAX_DEGREE`. Row 1 or row 2 as now.
- **Retry menus**: `STEPS_DOWN`/`MOST_TRIES`, `PLACEMENT_TRIES`, `SSI_TUBE_RUNGS`. A finite list of attempts, not a refinement.
- **Caches**: `memo::CAPACITY`, the `sym` memo caps.
- **Fallback stops**: the loop gives a weaker, sound value and something later may refuse (`RUN_BUDGET`, `outward`'s `DOUBLINGS`, `ARC_SPLIT_BUDGET`, blend `CELL_BUDGET`, `TOUCH_ROUNDS`, the `sym` budgets). Statement 1 covers them: the value carries its stop, so the later refusal can say which it was. `sym` already does (`Undischarged::OverTheBudget`).

Walls, by how they read today:
- **Already right in shape**: offset fit (`WallReached` against `RefinementStalled`), clearance `BracketBudget` against `BandGap`, `RangeBudget`'s `Unfinished`/`Stalled`/`Floor`, limb 2's `HullStop::Work`, the editor's member budget (the one site that says "raise the budget").
- **Wall and floor merged**: `carrier_image::capped` (below), `MassPropsError::Undecided` (both end "There is no way through yet", which Ev ruled out on PR 8918), `ValidationError::VolumeSignUnresolved`, ruling `BUDGET` (`spent_on`), ring `Undecided`.
- **Wall worded as the input's fault**: `SsiError::CellBudget`, `SideSignBudget`, `PairBoundaryUnresolved{Budget}` (all in band, "move the surfaces"), shell `CavityUncertified` ("change the wall thickness"), contact `DEPTH`/`READS` and wedge `SPAN_HALVINGS` (an in-band margin).
- **Wall worded as unbuilt**: `TRIM_IMAGE_SPANS`, `patch.rs` `MAX_PIECES`, chart `WITNESS_*_CAP`, `REFINE_HALVINGS` (`TangencyUnsupported`), `chart_singularity` `WALK_BUDGET`.
- **Wall worded as a fact or a defect**: `offset_derive` `NEWTON_STEPS` ("does not meet the edge"), mesh `MAX_CORRECTION_ROUNDS` ("kernel-side defect"), step-export `SPIRIC_MAX_NODES` ("cannot be printed").
- **Payload-free**: `bisect::Exhausted` and everything built on it (`roots::Unsettled::Exhausted`, `PieceWalkRefusal::Exhausted`).

`TRIM_IMAGE_SPANS` is a wall known in advance: the first round alone would pass the work allowed. Same class, same recourse, refused before the loop.

## Worked example: the image of a curve on a spline wall (`carrier_image.rs`)

`capped(asked, round, held)` is `asked == 0 || round == IMAGE_ROUNDS || held + asked > IMAGE_KNOTS`, and a collocation that no longer solves is sent the same way. All of them become `ImageRefusal::Miss`, rendered in the edge certificate's second limb's words as a margin, which reads as "this edge misses its wall".

- Today: three stops, one verdict, blaming the edge.
- Under the proposal: `asked == 0` and the unsolvable collocation are floors (kernel limit, naming the stall, with the miss reached). The rounds or knots running out is the wall: `Spent { image knots, 4096 }` beside the sampled miss, "raise the work scale". The edge is never refused, which is what Ev decided on PR 8918.

## The final state in code

- `geom_core` holds the one form (moved up from `descent.rs`, where `geom` and `geom-core` loops cannot see it): `Stop { Floor, Wall(Spent) }`, and a work meter that generalises `bisect::Budget`. `Spent` has no public constructor: only a meter running dry mints it, so no site can call something else a cap, and `Exhausted` (a unit struct) goes.
- A wall is built only through the door that reads the work scale, so no site holds a bare constant as its wall.
- `ladder::Refusal` gains the standing and `Ending` its words. Each refusal type's standing method states it for its wall variant (the ratified `Standing` trait, `work/onecopy/row-2-is-a-typed-standing-in-code.md`, is the same edit).
- One question has one meter, handed down to its inner loops (`bisect::Budget` already "may span several walks"). Inner constants are then floors or sizing. This is `[failure]`'s "one fixed bound" made structural.
- The next loop somebody writes takes a meter and returns a `Stop`. A counted loop that does neither is what a gate finds.

Left possible that should not be: a loop with no floor can still draw from a meter and mint `Spent`. I see no type that prevents it; it is a review rule and a row per site (`bisect` could take the floor as a required argument, which closes it for piece walks).

## Ratified text I would change

`[failure]`, replacing the "Every traversal is bounded" paragraph:

> **Every traversal is bounded, and its bound is never what ends it.** A kernel question that refines until it resolves ends by itself: it answers, its reading is definite in the band, or refinement stops paying (its floor). Beside that it states one bound on its work (its wall), in its own unit, named on its design page, so that it ends soon. It returns what it reached and why it stopped. A stop at the wall says only that the work allowed ran out while refinement still paid: it is a typed refusal that names the wall and carries what was reached, it is a verdict on neither the input nor the kernel, and its recourse is the work allowed. Where a floor and the wall end the same round, the floor speaks. The work allowed chooses between an answer and none, never between two answers; a constant that changes an answer is sizing, and part of the build ([determinism]). Today's means: each wall is a constant times the run's work scale, which is stated where ε is.

`[failure.taxonomy]`, a row after row 2: "Reachable by input, **valid, unresolved within the work allowed** | typed error, standing `Refusal::Spent`", with a bullet: "It is not row 2: more work reaches it. A stop at a floor is not this row; it is row 1's precision limit."

`[tolerance.recourse]`, in the list of recourses, ahead of *Loosen*: "*Allow more work*: where a wall stopped a refinement that was still paying. It gives up nothing the run asked for." And *Loosen* drops spent budgets from what it covers (`KERNEL_LIMIT_LAST_RESORT`'s doc lists "a quadrature budget spent").

`[tolerance.measure]`: "The kernel's own questions each state a fixed constant" becomes "... each state a constant, scaled by the run's work scale"; and the last bullet splits: undecided at the wall is the work refusal, undecided at the floor is the kernel limit.

`crates/geom-core/README.md`, "Which ending a refusal offers": one row for the same. `crates/geom-brep/README.md`'s *Not yet* stays until the image is moved.

Provenance: the checkout is shallow, so `git log -S` cannot show who wrote "one fixed bound". The two log entries quoted above are the only evidence I found, and both make "fixed" Ev's interim choice.

## Alternatives, as final states

- **Keep it in the kernel-limit class and fix the mislabelled sites.** Coherent and smallest. Lost: that class's recourse gives up correctness and says "may be a kernel bug", neither true of a wall; and Ev asked for its own class.
- **Every cap reached is the new class, floor or not (the row's sketch).** One type, simple census. Lost: the recourse cannot answer a stalled loop, and stall stays merged with wall at the sites listed above.
- **One fuel pool for a whole operation.** Consistent by construction. Lost: whether a face refuses would depend on what earlier faces spent, against `[tolerance.measure]` ("never on how its surface is cut into faces") and PR 6102's "the bound attaches to the question".
- **A named knob per cap.** Most control. Lost: about forty implementation names become API, and the recourse names an internal (as `FitError`'s "raise FIT_REMOVAL_BUDGET" does today).
- **A stated budget at every public call, no default (the measurement door's form everywhere).** Coherent, and already ratified for measurement, where how narrow is enough depends on the purpose. A boolean's work has no such purpose, so every caller would pass a number it has no reason for. Close to the scale; either can become the other later.

## What Ev has to decide

Follows from what Ev said on PR 8918, no question needed: typed and never a panic; one consistent form; not "not yet"; configurable.

1. **That "a cap reached" means the wall only**, and that a loop only its cap ends is a defect that owes a floor (statement 2). Until such a loop has one, it stands as a kernel limit, as `Unsettled::Exhausted` does today. This is the decision the rest hangs on.
2. **That the work allowed never chooses between two answers** (statement 4), which is what lets a scale exist without touching `[determinism]`.
3. **The form of "configurable"**: one work scale beside ε (my lean), against per-call budgets or per-cap knobs; and whether the document records it as it records ε. Unsure on the recording: if statement 2 of this list holds everywhere, it need not be.
4. **Whether the scale lands with the class.** If not, the wall's ending has no recourse a user can follow, and what it says meanwhile needs Ev's word.

## Confidence and gaps

- The floor/wall split is the right cut: sure. That every refusing loop can be given a floor: likely; piece walks near a tangency are the hard case, and `tangency_floor` exists for it.
- Statement 4 holds at today's walls: likely, unchecked. A measurement that would decide it: run the suite at twice and half every wall and diff the bits of every answer that succeeds at both.
- The census was read by three helpers from the code; nothing was run. I re-read `carrier_image.rs`, `ladder.rs`, `bisect.rs`, `descent.rs`, `recourse.rs`, `settle.rs` and the SSI recourse strings myself. "Would a larger constant help" is a reading of doc comments throughout.
- Brief: `curve_pair/polish.rs` `STEPS` and `piece.rs` `HALVINGS` are sizing and a float stop, not caps. `editor-core`'s `drive.rs` already carries the node it stopped on (`work/boxfinish/a-budget-refusal-drops-the-node-it-stopped-on.md` is closed).

Off the question, from the census and not re-read by me; each wants a row if it holds:
- `topo/src/validate.rs` (~9492) takes `if let Ok(side)` on a spline face's side reading, so a face whose reading ran out is silently exempt from the sense check.
- `ruling.rs`'s `COVERAGE_*` walls end in a `debug_assert!` only, so release builds do not run the check and debug builds panic on a cap.
- `pair_section.rs` `whole_reading_refused` flattens typed budget refusals into `SectionError::Unaccounted { cause: String }`, which aborts; `crossing_refused` turns `CellBudget` into `Pinched`, a tangency.
- `edge_nurbs.rs` turns `SurfaceInversionRefusal::Budget` into `FootPointInconclusive { sample: 0, last_distance: NaN }`.
- `PairBoundaryUnresolved.pieces` reports the face cap whatever the cause.
