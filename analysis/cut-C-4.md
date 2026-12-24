Designer C, reconciliation on `a-spline-wall-cut-in-two`. I read A's, B's and the facts files.

**One recommendation throughout; Ev has no choice between two defensible answers.** I hold my answer on 1 and 2, now with a measurement, and correct one wording in 2. I agree with A and B on the rest.

**New measurement (point 1).** I put a temporary probe where the merge test now silently passes a pair it cannot read (`pair_continues`, `OutsideInventory => Ok(None)`). For each adjacent pair with a spline face, it asked whether each face has a boundary point farther than the band's escalate width from the other face's whole record. For a spline record the distance is a lower bound from the control net's hull.
- **Result: 7,506 readings (about 1,950 distinct) over 67 tests: 4,225 spline–spline, the rest spline–plane or spline–cone. All came out decided, none undecided.** In the weakest, both points were 480,000 escalate widths clear.
- The bodies include STEP imports, arc lofts, a swaying loft, a lens blade and the degree-1 slabs.
- Limits: I stopped all three test runs before they finished, so this is a subset of `sweep` and `step-import`, not the corpus. The probe read `f64` middles, so it is evidence and not a certificate. It read adjacent pairs only.

**1. A pair no bound settles: it refuses, typed, in the merge and in tier 3.**
- *Ordinary body, many neighbouring walls:* nothing changes. Each pair is decided "no one record holds both", because each patch ends at its rectangle. That was my open worry, and the measurement removes it for the bodies I ran.
- *Body that is not maximal:* halves of one wall read One and are reported as `MergeableFacesAtRest`. One sheet on two unrelated nets, where one net may hold both faces, is undecided and refuses.
- *Against A's "not reported":* the README already says "One that cannot be decided refuses too", and the `unmerged_pairs` doc, citing Ev's PR 7891 ruling, says "would glue or cannot read". Passing silently is the exception. B's "reported as unread" is the same as mine if the report is a tier 3 error; if it is only a note, I differ.
- The boolean's glue still leaves an undecided pair to the stage that meets it.

**2. "Two" is decided, by points: each face has a point certified past the band from the other's whole patch.** Never by a net difference; A and B are right on that, and I said the same.
- *Correction to my report:* this answers "no one record holds both faces", which is the merge's and tier 3's question. It does **not** say the surfaces nowhere coincide: two patches of one sheet can overlap in part. So the boolean's glue must not read it as `Apart`; it leaves the pair to the crossing stage. The code should give it a name of its own.

**3. Reversal and transposition now; knot insertion and degree elevation *Not yet*.** They fit the principle, so B's list is the right general form. But no case on file needs them, and inserted control points are rounded in `f64`, so the bound would have to be charged for that. **Knots and weights: structure, compared exactly**, as `one_basis` does for curves. Moving a body does not change them. If they differ by rounding, the pair is undecided; I would not widen equality (A's position).

**4. The principle covers every kind; today's means is planes.** The principle is `[surfaces]`: "Analytic kinds are stored as what they are", whichever verb built the wall. Planes are the only kind with a case on file; the others are a *Not yet* with a row. I take A's reading of the in-band case: this only chooses a form (`[verdicts.consumers]`), so in band the wall stays a net.

**5. Yes, at every later stage, and it changes no ratified text.** C4 already says "every later step reads it from there and measures nothing", and `on_declared_shared_carrier` states the edge rule in code. Two limits:
- The record puts the edge on the other face's **surface**. Where it lies in the **face** is still read from the boundary.
- The interior-loop guard already exempts the glued pair itself. B's stop 9 is, I think, a wall against its *neighbour's* other half, which is not glued. The record supplies the shared corner edge as a known piece of that section. The guard must still show there is no other piece. (Read only, unsure.)

I also agree with A and B that `side_read` should keep a departure's decided `On`, with the first-order tie beside it. That covers edges with no glue behind them.

**6. Sentences**

`crates/topo/README.md`, "What else tier 3 asks", replacing "Two splines are never decided equal from their values.":
> Two faces are mergeable where a record that one of them wears holds both ([coincidence.door]), whatever its kind. *Today's means for splines*: a record holds both where the two nets, on one basis, differ by less than ε at every control point; none does where each face has a point past the band from the other's whole patch. Any other pair is undecided. *Not yet*: nets brought to one basis by knot insertion or by raising the degree (row).

`[topo.one-record.token]`, replacing "Where no bound exists, as for a spline, it refuses.":
> Where no bound is found it refuses. *Today's means for a spline record*: its control points', for a face on a net of the same basis.

C4, after "measures nothing":
> So an edge that bounds a face glued to F as one surface lies on F's surface, at every later stage.

This only spells out the rule, so it can land with the code.

`crates/geom-brep/README.md`, C12.5, replacing "and never by comparing numbers":
> by the same ladder, on a margined verdict.

The present words are from the rewrite `a94b23380`. I have not traced the older wording; the checkout is shallow.

Same page, C11, after "approximates nothing, so it owes no residual":
> A wall that has a kind of its own is stored as that kind (DESIGN [surfaces]). *Today's means*: a flat wall is a plane. *Not yet*: the other kinds (row).

`docs/DESIGN.md`: no change. B's addition to `[surfaces]` is right in content, but the clause already says it.

**For Ev.** Nothing to choose, but one thing to sign off. "Never decided equal" was a caveat inside ruling 1 of PR 7891, which Ev approved in passing, so removing it goes to Ev as one recommendation. The flat-wall sentence can go in the same PR.

**Still unproven:** no designer or lane has built a union with every guard on, and B's 18 other refusals stand. The P0 should not be called closed by this ruling.

My tree is restored and nothing was pushed. Still available.
