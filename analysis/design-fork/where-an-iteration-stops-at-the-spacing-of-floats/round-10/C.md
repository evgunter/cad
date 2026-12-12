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
