# Where an iteration stops: the three designers' final reports

Three designers weighed the question over ten rounds and agree on the final state. Their final reports follow whole, labelled A, B and C. Figures in them are each designer's own runs, on fixtures it names; re-take what you rely on. The text they recommend is with Ev as PR 9022 and is not ratified.

---

# Designer A

## For Ev

**Decision (likely).** Ratify two sentences in "Float rounding" and one sentence in DESIGN `[tolerance.recourse]` (iv). All three design reports hold this final state. They differ only on whether to write the (iv) sentence, or to leave you to say that (iv) already means it. I recommend writing it.

**1. `crates/geom-core/README.md`, "Float rounding", two sentences added:**
> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

**2. `docs/DESIGN.md` `[tolerance.recourse]` (iv), one sentence added after its definition of "definite":**
> "The same holds of a refusal no predicate decided: an approximation that stops short of its target (a settle, a fit, a projection, a refinement) is read at the value it stopped at, definite only where that value certainly lies on the refused side, and otherwise undecided, ending as its undecided sibling does."

**Terms.**
- *Spacing*: the gap between adjacent floats at a coordinate; 1.1e-13 m between 512 m and 1024 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided.
- *Definite* (sign-certain): certainly on the refused side. A refusal's *arm* is definite or undecided.
- *Sibling*: (iv)'s word for the other arms of one decision, which tell one story.
- *Stop*: what ended a loop: its target met, a *stall* (two rounds in a row with no improvement), or its work cap.
- *Past a build*: a door reading a finished or imported body. There, a definite miss ends "kernel or file defect".

**Why sentence 2 is needed, and why it goes in (iv).**
- **The tree reads this case three ways today** (`crates/geom-brep/src/ssi.rs`, `SsiError::end`):
- Five endings call an approximation that stopped short definite, with no value read: a step or end root that will not settle, a lost crossing, a march short of its fit, and failed fits.
- The foot projection's ending says the opposite: "never decided".
- Stalled refinement takes no arm at all.
- **(iv) does not settle it.** It is headed "The rule binds a predicate's DEFINITE arms too", and these refusals come from no predicate.
- **The effect today:** past a build, a step that only float spacing stalled ends "kernel or file defect". That is false.
- **The undecided arm is the true one for such a stall.** DESIGN `[verdicts]` already says "K's headroom absorbs f64 rounding by the run's admission rule", so the stall never lies past K·ε.
- **(iv) is the one place DESIGN gives a refusal's arm,** and the case is wider than float spacing: three of the five endings are not settles. A clause in "Float rounding" would be a second place, and would cover two of the five.
- **If you would rather rule that (iv) already says this:** leave sentence 2 out, and the five endings are filed as defects against (iv). The code is the same either way.

**What the code becomes** (told, not asked; all three reports agree):
- **Intersection march.**
- Newton keeps its best state and stops at 1% of ε, on a stall, or at its cap.
- A state is kept when its residual is within ε. A state not kept refuses on the arm its residual gives.
- Deleted: the predicted rounding counts (2 or 8 spacings), `SSI_SETTLE_MAX`, the refusal before marching, and its endings.
- **Limb 2**, the edge certificate's distance bound:
- It stops on its existing stall and work stops, and says which one fired.
- Deleted: its 16× rounding floor, its 16× and 64× story factors, and "split the edge into shorter edges". That advice is measured false: the far half of an edge keeps the whole edge's bound.
- **The foot and curve projectors** stop on their own progress, not on an absolute 1e-13 m, which is less than one spacing past 512 m.
- **The certificate's refinement loop and its tube ladder** stop on the stall rule. Today they run to their caps, 8–10 s on far rows.
- **No site holds a number that stands for rounding.**

**The order** (follows from your PR 8299 answer, "with re-posing is good").
- The march's new stop lands together with its door's *re-posing*: reading a far piece about a point of its own, by exact subtraction.
- Landed alone, it would cost seven in-box rows near the least admitted ε their immediate "move nearer the origin". Four of those would wait 8–10 s for an undecided refusal.
- The other loops refuse nothing that certifies today, and land at once.

**Confidence.** The final state and the order: likely. That (iv) needs the sentence: likely. The wording is yours.

## For the orchestrator

**The (iv) wording** combines the other two reports' wordings with mine:
- "The same holds of a refusal no predicate decided" is from one report. It ties the sentence to (iv)'s predicate heading, which is the exact gap.
- The parenthesised list, "certainly lies on the refused side" and "ending as its undecided sibling does" are from the other. They use (iv)'s own vocabulary.
- Dropped: that report's "past the band". A decision's refused side is not always past the band.
- Dropped: my own "of the band" wording, which the combination supersedes.

**Write it or leave it to Ev:** write it. The tree reading this case three ways is evidence the text does not say it. The one report that would write it only on Ev's ruling agrees with the home and the content, so the alternative is stated in one line in `## For Ev`.

**To file** (`geom-brep` program; check the tracker first):
- the five sign-certain endings in `SsiError::end` against the foot's "never decided" comment;
- `STEP_BUDGET_FLOOR_RECOURSE`'s argued cause ("the arithmetic's floor, not the geometry's size"), which should name the stall and drop the inference;
- `refine_by_certificate` and the one-arc tube ladder running to their caps while "Stalled";
- `kernel_limit_end`'s false "shorter edges", and its pinned 12 km fixture, which lies outside admission;
- the comment and ending near `ssi.rs` line 1681;
- `SSI_SETTLE_MAX`'s doc, which was measured at a raised target;
- the foot row (`work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`), to close by the stop rule;
- red on main: `recourse_roster::every_decided_name_is_read`; and at 1e-12, `review_r1_rational_probes::probe_scale_extremes` and `probe_sphere_octant`.

**Relied on, not checked by me:**
- the placement table and the seven-row cost (another report's runs at `4e91ffa08a`);
- `Unsized::Fit`'s defect ending past a build;
- that no door past a build runs a march (that search was not exhaustive).

**Ran nothing this round.** No worktree, nothing running.

---

# Designer B

## For Ev

**Decision (likely; all three reports recommend this final state).** Ratify two pieces of text.

1. **"Float rounding"** (`crates/geom-core/README.md`), two sentences added:
 > "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

2. **DESIGN `[tolerance.recourse]` (iv)**, one sentence added after "…so a proved zero tells the story of its exact and in-band siblings.":
 > "The same holds of a refusal no predicate decided: an approximation that stops short of its target is read at the value it stopped at, so its miss is definite only where that value certainly lies on the refused side."

If you hold that (iv) already says this, drop sentence 2. The code is the same either way.

**Terms.**
- *Spacing*: the gap between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided.
- *Arm*: which of those a refusal stands on. *Definite* means certainly on the refused side.
- *Approximation that stops short*: a loop that ends before reaching its target, such as a root that will not settle onto a surface, or a fit that ends short of its bound.
- *At rest*: a finished or imported body being checked. There, a definite miss ends "kernel or file defect".

**Why sentence 1.** Today several loops stop on numbers that stand for float rounding:
- the intersection march predicts its rounding as 2 or 8 spacings, and refuses before trying any point;
- limb 2 of the edge certificate stops at 16 times a "rounding" width, and picks its story with factors of 16 and 64;
- the foot projector accepts only within an absolute 1e-13 m, which is less than one spacing past 512 m.

Your principle (PR 6329, kept on PR 8299) forbids holding such figures. Sentence 1 says what a loop stops on instead. It also lets the one exact scale check that is right by construction stand: a cell finer than the floats can cut is refused.

**Why sentence 2.**
- (iv) defines "definite" for a predicate's reading, under the heading "The rule binds a predicate's DEFINITE arms too". It does not say what the reading of a loop that stopped short is.
- **The tree takes this case two opposite ways** (`crates/geom-brep/src/ssi.rs`, `SsiError::end`):
- five endings label such a stop definite with no value read: a step that will not settle, an end that will not settle, an unmatched crossing, a march short of its fit, and fits that fail;
- the foot's ending says the opposite: "limb 1 was never decided, so no door may read it as a definite miss".
- **Past a build, a definite label on a stall caused by rounding ends "kernel or file defect", which is false.** K's headroom absorbs `f64` rounding (`[verdicts]`), so such a stall read at its value lands undecided.
- **The home is (iv), not "Float rounding".**
- The case is wider than float spacing: three of the five endings are not settles.
- DESIGN's table of canonical places gives a refusal's recourse to `[tolerance.recourse]` alone.

**Told, not asked.** This goes in with the code:
- **March.**
- Newton keeps its best state and stops at 1% of ε, after two corrections that do not improve it, or at its cap. A state is kept when its residual is within ε.
- A state not kept refuses with its residual, on its band arm.
- The slab bisection reads only a definite miss as "outside".
- Deleted: the predicted rounding counts, `SSI_SETTLE_MAX`, the refusal before marching and its endings.
- **Limb 2** stops on its existing stall and work stops and says which fired.
- Its 16× floor and its 16× and 64× story factors go.
- "Split the edge into shorter edges" goes. It is measured false: the far half of an edge keeps the whole edge's bound.
- **The foot and curve projectors, the certificate's refinement loop and its tube ladder** stop on their own progress. Today the refinement loop and the ladder run to their caps, 8–10 s, while reporting "Stalled".
- **Order.**
- The march's change lands together with the re-posing of its door (reading a far-placed piece about a point of its own), per your PR 8299 answer that a charge goes with its site's re-posing. So no in-box body trades today's instant refusal for a slow undecided one.
- Everything else lands at once; none of it refuses a body that certifies today.
- **Not asked:** whether placement in the box may change an outcome. `[simple.conditioned]` already owes the re-posing. A partner's size alone is not a cause: partners of radius 100–1000 m stall within ε.

**Confidence.**
- The final state: likely.
- The facts of the tree: sure.
- The wording of sentence 2: your call.

## For the orchestrator

**The (iv) sentence I sign** combines two of the other reports' wordings with mine:
- "The same holds of a refusal no predicate decided" from one: it bridges (iv)'s predicate heading.
- "Read at the value it stopped at, so its miss is definite only…" from the other: it is the shortest form.
- "Certainly lies on the refused side" from mine: it echoes (iv)'s own definition.
- I dropped my "ends as its undecided sibling does": (i)'s one-story rule already gives that.
- I would have it written, not left to Ev as a ruling: the tree reads the case two opposite ways, which shows the text does not say it today. Ev can still drop it, as the `## For Ev` above says.

**To file** (`geom-brep` program):
- The five definite endings in `SsiError::end` (`Unsized::Fit`, `SignCertain(None)`: `StepRefinementFailed`, `EndNotOnLocus`, `CrossingUnmatched`, `MarchShortOfFit`, the `Fit(...)` arms), against the foot's comment and sentence 2.
- `STEP_BUDGET_FLOOR_RECOURSE` (`ssi.rs:2350`) asserts "the arithmetic's floor, not the geometry's size" from a stall. It should name the stall and the last resort only.
- Refinement and the tube ladder running to their caps while reporting "Stalled".
- The foot row (`work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`): close it by the observed stop, not by an acceptance relative to resolution.
- `closed_form_limb2.rs`'s 12 km fixture pins the false "shorter edges" story.
- Red on main: `recourse_roster::every_decided_name_is_read`, plus at 1e-12 `review_r1_rational_probes::probe_scale_extremes` and `probe_sphere_octant`.

**Relied on, not checked by me:**
- the measured figures (the placement table, the partner radii, "shorter edges" false), which come from the other reports' runs;
- that `Unsized::Fit` aborts with the defect ending past a build;
- that no door past a build runs a march (that search was not exhaustive).

**Ran nothing in any round.** No worktree; nothing running.

---

# Designer C

## For Ev

**Decision (likely).** Ratify two pieces of text. Everything else below is told, not asked. All reports agree on this final state.

**1. `crates/geom-core/README.md`, "Float rounding"**, two sentences added:

> "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

**2. `docs/DESIGN.md` `[tolerance.recourse]` (iv)**, one sentence added after "…so a proved zero tells the story of its exact and in-band siblings.":

> "An approximation that stops short of its target (a settle, a fit, a projection, a refinement) is read by the value it stopped at: its refusal is definite only where that value certainly lies on the refused side, and otherwise ends as its undecided sibling does."

If you read (iv) as already saying this, strike sentence 2. Nothing else changes.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m.
- *The floor*: the least ε a run is admitted at, 2e-13 m at K = 10.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", between is undecided.
- *Arm*: which of those a refusal stands on. *Definite* means certainly on the refused side. Its *undecided sibling* is the same refusal on the undecided arm, which for an approximation ends "loosen the tolerance, as a last resort; this may indicate a kernel bug".
- *March*: the untrusted `f64` tracer of an intersection curve. Newton *settles* each state onto both surfaces; the *residual* is how far off it stays.
- *Certificate*: the `Interval` proof run after the march. *Limb 2* is its hull bound; the *foot* is a sample point projected onto a face.
- *Stall*: two rounds in a row with no improvement.
- *At rest*: a finished body being checked, not built. There a definite miss ends "kernel or file defect".
- *Re-posing*: reading a piece about a point of its own, by exact subtraction, instead of in far world coordinates.

**Why text 1.** Three loops today hold a number that stands for rounding, which your principle forbids.
- The march predicts its rounding as 2 or 8 spacings and refuses before it starts.
- Limb 2 stops at 16 times a "rounding" width and picks its story by factors of 16 and 64.
- The foot accepts only within an absolute 1e-13 m, which is under one spacing past 512 m.

Each can instead stop when its own iterates stop improving. The second sentence keeps the one honest use of spacing, an exact comparison, and rules out a count of spacings as an error estimate.

**Why text 2, and why in (iv).**
- **Main reads one event three ways** (`crates/geom-brep/src/ssi.rs`, `SsiError::end`).
- Five endings stand definite with no value read: a step that will not settle, an end root that will not settle, a lost crossing, a march short of its fit, and fits that fail on their own arithmetic.
- The foot's ending says the opposite: "limb 1 was never decided, so no door may read it as a definite miss".
- Refinement's stalled ending takes no arm.
- **(iv) does not settle it.** It is headed "The rule binds a predicate's DEFINITE arms too", and its "a number decided it" lets an author count "it missed its own target" as definite.
- **The event is wider than float spacing.** Only two of the five endings are settles, so the rule belongs where arms are defined, not in "Float rounding".
- **What it changes.** At a build, nothing a user sees. At rest, a state that rounding stalled no longer ends "kernel or file defect".
- **Why the band's arm is right for a rounding stall.** `[verdicts]` says K's headroom absorbs `f64` rounding, so such a stall never reads past K·ε. Measured worst: 4.4·ε.

**Told, not asked: the loops.**
- **March.** Newton keeps its best state and stops at 1% of ε, on a stall, or at its cap. A state is kept when its residual is within ε. The predicted rounding, the refusal before marching and its endings go.
- **March refusal.** A state not kept refuses with its residual: undecided up to K·ε, definite past it.
- **Limb 2** stops on the stall and work stops it already has, and says which fired. Its 16× floor, both story factors and "split the edge into shorter edges" go. That advice is measured false.
- **The foot and curve projectors** stop on their own progress.
- **The certificate's refinement loop and tube ladder** stop on the stall rule. Today they run to their caps, 8 to 10 s on far rows.
- **Stories claim no cause.** Refinement's stalled ending drops "it is the arithmetic's floor, not the geometry's size", which is inferred, not shown.

**Told, not asked: placement and order.**
- **A body that refuses only because of where it sits in the box is the kernel's to fix**, by `[simple.conditioned]`: "a formula or stored form that loses digits is re-posed".
- Measured at 300 to 900 m: read in world coordinates the worst state stalls at 0.5 to 4.4 floors; re-posed, under 0.003. Every subtraction was exact.
- Size alone causes no refusal: a partner of radius 100 to 1000 m stays within ε.
- **Order, from your PR 8299 answer ("with re-posing is good").** The march's stop lands with the re-posing of its door, as one unit. The other loops land at once; they refuse nothing that certifies today.
- Landing the march's stop first would cost seven in-box rows near the floor today's instant "move nearer the origin", four of them after 8 to 10 s.
- The cost of waiting: rows that would certify under the stop alone (ε = 6e-13 and 1e-12 at every placement) wait for the unit.
- **Not built.** The door's re-posing and the band-arm refusal are argued and measured in parts, not built whole.

**Confidence.**
- The loops and the order: likely.
- Text 1: likely.
- Text 2's home: likely. Its wording is your call.
- The measurements: sure on their fixtures; the by-body figures use a one-direction Newton standing in for the march.

## For the orchestrator

**The (iv) wording I sign is the third report's, verbatim** (the one with the parenthesis). It is better than mine on three counts.
- It uses (iv)'s own test, "certainly lies on the refused side". Mine said "past the band", a second way of saying it.
- It says what the not-definite case ends as, which also covers an approximation with no value to read (a lost crossing, a failed fit).
- Its parenthesis scopes "approximation". The shortest wording lacks both of the last two.

**Write it, not "only if Ev rules".** I held the conditional form last round. I drop it: I argued myself that (iv) does not clearly bind, and the tree's three treatments are the evidence. Ev can still strike it in one word, and the report says so.

**No difference remains** that I know of: same two "Float rounding" sentences, same home for the arm, same order, no cause clause.

**To file** (I am read-only).
- The five definite endings in `SsiError::end` (`crates/geom-brep/src/ssi.rs`, about 1632 to 1685) against the foot's contrary comment (about 1711).
- `STEP_BUDGET_FLOOR_RECOURSE` (`ssi.rs:2350`): the inferred cause.
- The slab bisection reading every failed settle as "outside" (`ssi/march.rs`, about 1795).
- The refinement loop and tube ladder running to their caps while reporting "Stalled".
- `DOMAIN_SCALE` and `PARTNER_SCALE` (`ssi.rs:2801`, `2814`) and the comment at `ssi.rs:1681`: they go with `SettlingUnresolvable`.
- `SSI_SETTLE_MAX`'s doc ("the headroom below it is the fixture's, not a bound").
- The open row `work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`: close it by the projector's own stop, not by a count of spacings.
- Tests that will change: four `m5_pr7_ssi` pins of `SettlingUnresolvable`, and `plane_nurbs_readings::the_plane_reads_the_kilometre_foot_frontier_on_both_sides`.
- `recourse_roster::every_decided_name_is_read` was red on main at `4e91ffa08a`; not rechecked since.

**Not checked.**
- Whether any door past a build runs a march. If none does, text 2's only effect today is on the arm label and the slab bisection.
- Whether the three non-settle endings are ever rightly definite.
- Another report's claim that limb 2's kernel-limit story came from a fork Ev approved (PR 5728). If so, dropping "shorter edges" needs a line in the PR body.
- The door's re-posing as a whole, and item 5, were never run.

**Ran nothing this round.** I read the two reports only. No worktree exists and nothing is running.
