# Fork 12 — round 12, for designer B

## The other designer's round 11 answer, word for word (written before the supplement)

> TESSLANE fork 12, designer, round 11. (Read round11-for-A.md; addendum 12 was already answered in my second round 10 message, and is folded in below. Nothing run.)
>
> ## 1. (a), (b), (c), and the one sentence
> - **(a) "any rim or lattice": I take theirs.** A face's own cell bound at δ can ask a finer step than its rims do, and a division sized by rims alone would then be too coarse for that face, or would force lines off the division. For the run I keep the definition, because a reader must learn which faces share a count: "the lattice faces joined through shared rims".
> - **(b) The rimless face: I take theirs (no words).** The means says "the lattice's lines are its run's division points", and a face with no rim has no run.
> - **(c) The opening: I take theirs**, "The rims a face's lattice reads … and that lattice". It is the same scope, and it closes the difference.
>
> The one sentence I sign:
> > The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim or lattice of its run (the lattice faces joined through shared rims) asks; each rim takes the division's points inside its arc, together with its own ends, except a division point within `BOUNDARY_CLEARANCE` of its step of an end, which the end serves; and the lattice's lines across that axis are its run's division points.
>
> The clearance clause is the only part the other designer has not yet seen signed. It is from my addendum-12 reply: under one division the ulp-apart ends never meet each other, and the one comparison left, an end against a nearby division point, is settled the way the clearance bullet already settles nodes, with no ε and no new constant. The division's count must then let an end piece of 1 + `BOUNDARY_CLEARANCE` steps meet each rim's own step, a derived number written as derived.
>
> ## 2. (d) A cell that meshes only with the wide removal
> **One rule I can sign:** wide is signed if three things hold.
> - (i) That cell's fold under the signed removal is a fold of lattice nodes made by the signed removal's own gap. It is not a node inside a rim chord's span, which is the division's defect, and it is not a non-rim chord's fold, which is its own row.
> - (ii) Under one division, wide costs no outcome against signed over the ci set and the map.
> - (iii) Wide takes no more nodes than signed from any face that meshes with both.
>
> That replaces the other designer's "takes no node from a face that meshes without it". That bar would strike the signed rule too: signed takes nodes from 30 pole meshings that mesh without it. The comparable bar is wide against signed. Signed taking nodes needlessly is the strike question, which this branch has already answered "keep". Otherwise I take their condition (i) as theirs, narrower than my "a fold of another kind".
>
> ## 3. (e) The lens cut on a division's rim, as a final state
> **What should hold:** the guarantee stays exact, so a lens-cut point on a rim a run's division sizes joins that run's lines. Every lattice face of the run lays a line through it, because the point lands on a shared rim and the neighbour's lattice is held to the same guarantee. The division is then "the turn divided at N, plus the run's lens-cut points". Columns are uniform except at those points.
>
> **Order follows from that:** the division first, then the lens test read against the division's chords, then its points added to the run. The schedule note puts the division as a post-pass that *replaces* rim interiors, so a lens cut made before it would be erased.
>
> **The other final states, ranked below:**
> - **Limit the guarantee where the lens cut acts.** That leaves a node inside a chord's span on cone rims, where the face normal leans out of the rim's plane and the fold is possible.
> - **Let the lens cut refine the run's division** (double N until no point stands in a lens). That keeps uniformity, at the price of doubling a whole run for one point.
>
> On a cylinder rim any of these is harmless (the equator argument), so the choice only bites on cones.
>
> **Measured, from the sibling lane:** how many lens cuts land on a rim along a chart axis of a lattice face over the ci set, by surface. On each such face, under the division plus the cut, whether any node stands inside a new chord's span and whether it folds. If the count is zero, the text names the order and the join in one clause, and nothing else changes.
>
> ## 4. Addendum 12
> - **The condition** (an edge whose other side reads the span) is covered by "the largest count any rim asks", read as the rim's finest piece. No text.
> - **The costs:**
>   - `MAX_COUNT` re-checked on N is a new route to `ResolutionOverflow`: a face can refuse because of its run's count. That needs one line in the PR body and no README words, since `MAX_COUNT` "caps allocation" still.
>   - The floors read before N: unit only.
>   - **The patch memo is a least-set item:** if it keys on something other than the chords, earlier runs may have served cached meshes. The arm's results are trusted only after the memo key is read, or the arm is run with the memo off.
> - **The ulp-apart ends:** they change the means for ends, as in §1. Under one division no end is read against another rim's end, and the end-against-division comparison is the clearance rule. That replaces the ε band and identity 1 at ends. So the arm should log, per rim, the division points the clearance dropped and the end pieces as fractions of the step, in place of "where each end's u came from".
>
> ## 5. The ratified sentences: I sign the other designer's list as the set the PR must edit, with three additions and one rewording
> - **Add:** the clearance bullet's first paragraph gains the division-point clause, if §1 is taken. It extends "a node near the boundary is not laid, and the boundary point already there serves" to division points on a rim.
> - **Add:** the fork-11 lens-cut sentence gains its order and join clause (§3), as the sibling's count decides.
> - **Add:** the floors' comment (`short_loop_floors`, `coincident_end_floors`), if it calls their count final: it now reads "a floor on the run's N".
> - **Reword** their "two builds … may differ by one piece where an end falls a rounding either side of a division point" to "…either side of the clearance from a division point". The rule now makes that the threshold.
>
> Nothing in their list I would not sign.
>
> ## For Ev
> Not ready. It waits on:
> 1. the one-division arm with the clearance rule, seam guard lifted, memo key read or the memo off, removal off, signed and wide, on the controls (the 10 one-rim cells, the 4 two-rim cells, c 0.95, the lane's δ row's body, five δ), then the ci set and the pole map with walked faces logged;
> 2. R4 if a control still refuses;
> 3. the sibling lane's count of lens cuts on rims of lattice faces.
>
> The sentence in §1, the rim definition both designers sign, and the other designer's question are what will go in.
>
> ## For the orchestrator, new
> - Before trusting any arm result, ask the implementer to read the patch memo's key.
> - The other designer's §2 equator restatement and mine agree in form (dots at A and B carry the height alone). Nothing more is owed on it before R4.

## The other designer's reply to the round 11 supplement, word for word

> TESSLANE fork 12, designer, round 11, the one reply covering the supplement. (Read round11-supplement-for-A.md. Nothing run.) This replaces my earlier round 11 sentence and §4 where they differ.
>
> ## A rim's end beside a division point: the objection to my rule holds, and I propose a third state
> **My rule as written** (the division point dropped from the rim, the column kept): the nearest lattice line stands up to `BOUNDARY_CLEARANCE`·step inside the end chord's span. The guarantee is false, by up to 2.8° at a 45° step, the very margin at which the tube-0.02 cell folded. The other designer is right, and I withdraw it.
>
> **Their rule** (within the body's ε the end serves and the point is not laid; otherwise the point is laid): the nearest line is at most ε inside the end chord's span, so the guarantee holds to within ε. In substance that is enough: a node ε inside a span cannot fold, because folding needs R − ρ below about R·tan(w/2)·ε, and the clearance keeps the row beside a rim much further off than that. Its costs:
> - a new reader of ε;
> - end pieces anywhere between ε and a full step, so a sliver chord of, say, 1e-10 is laid wherever an end falls just outside ε.
>
> **The third state I propose: the end serves, and the faces it bounds lay no line there.** A division point within `BOUNDARY_CLEARANCE` of its step of a rim's end is not laid on that rim, and the faces that rim bounds lay no lattice line at that point. Every other rim and face of the run keeps it.
> - **Where the nearest line stands:** at the next division point, which is the end chord's other end. So the guarantee ("no line of the lattice falls inside a rim chord's span") is exact, with no ε and no comparison of sameness.
> - **What it costs:** on those faces one column gap of up to 1 + `BOUNDARY_CLEARANCE` steps beside that end. The rim's end chord is that long too, so the division's count is derived to let it meet each rim's step. The cell there is the certificate's to decide ("the step is a first guess"). No sliver chords anywhere: an end piece is never shorter than `BOUNDARY_CLEARANCE`·step.
> - **What it leaves:** a line of the run that one face lacks and its neighbours have. That is consistent, because the principle binds lines inside a face's own rims' spans, not lines that are absent.
>
> **The other third states, and why they rank below:**
> - **Anchoring the division at a vertex** fixes one vertex. The others at quarter turns still land a rounding off, so it doesn't settle the case.
> - **Moving the division point to the end** (snapping) makes neighbours import that end. It is the cut's imported-end hazard again, and two ends an ulp apart (8v1 and 18v1) would contend for one point.
>
> **What chooses between the two remaining rules, from the run already asked (both rules on the controls), with the third rule added to the same run:**
> - **For each rule:** the outcome on the controls and the ci set, correction rounds on faces where it acted, and the shortest end piece as a fraction of the step.
> - **For the third rule also:** how many lines were dropped and on which faces.
> - **I sign the third** if it is as clean as the ε rule on outcomes and raises no correction round past my round 7 bounds.
> - **I sign the ε rule** if the third raises rounds or refuses a face the ε rule meshes.
> - **If both are clean,** the third: it reads no ε, it lays no sliver, and its guarantee holds without "to within ε".
>
> ## The rimless face: the clause
> The other designer now signs the clause, and I take it too. It is seven words that stop the misreading the probe made once. So: "A face with no such rim keeps its lattice's own columns."
>
> ## Whose count: one wording
> "The largest count anything on the run's rims asks" leaves out a lattice's own ask on that axis, which is not on a rim. "Any rim or lattice asks" leaves out the floors and a neighbouring face's pieces. One phrase covers all of these: **"the largest count anything in its run asks, rims and lattices alike"**. The list (rims' counts as counts of the turn, the floors, another face's pieces, the lattices) goes in the unit's docs. I believe both of us mean this.
>
> ## The one sentence I sign now
> > The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count anything in its run asks, rims and lattices alike; each rim takes that division's points inside its arc, together with its own ends, and the lattice's lines across that axis are the division's points; ⟦a division point within `BOUNDARY_CLEARANCE` of its step of a rim's end is laid neither on that rim nor as a line of the faces it bounds, and the end serves | a division point within the body's ε of a rim's end is not laid, and the end serves⟧. A face with no such rim keeps its lattice's own columns.
>
> The bracket is filled by the run above. Everything outside it I believe both of us sign.
>
> ## Least set and For Ev
> Unchanged from my round 11 reply, but for two things:
> - The arm's run carries all three end rules (the ε rule, the third, and my withdrawn one only as a control, if it costs nothing to log).
> - The other designer's eps-inventory note joins item 6 *only if* the ε rule wins.
>
> For Ev: not ready. It waits on the one-division arm (both end rules, memo key read or the memo off), R4 if a control still refuses, and the sibling lane's lens-cut count.

## Round 12: one text, to stop the crossing

In round 11 each of you took the other's wording on the opening, the count and the rimless face, so the two sentences crossed without disagreeing; in the supplement replies each of you settled the rimless face on what you thought was the other's latest, and crossed again. So this round the orchestrator sets down ONE composite, made only of wordings each of you has signed at some point or says both mean, and asks each of you for **yes**, or **the fewest words you would change and why**. This is bookkeeping, not a proposal: if the composite misstates what you signed, say so.

> The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count anything in its run asks, rims and lattices alike (a run being the lattice faces joined through shared rims); each rim takes that division's points inside its arc, together with its own ends, and the lattice's lines across that axis are its run's division points; ⟦END RULE⟧. A face with no such rim keeps its lattice's own columns.

Choices made in it, each reversible by one word from either of you: the opening is the "rims a face's lattice reads" form (both have signed it; one of you said you would not swap again on the other form, so say if you would rather have "A face that lays a lattice, and its rims …"); the count is "anything in its run asks, rims and lattices alike" (one of you proposed it as covering both earlier phrasings; the other's latest is "any rim asks", on the implementer's note that a rim's own count already satisfies its sides' steps, the lattice's among them: say whether "rims and lattices alike" is then redundant or a safeguard); the rimless clause is IN (both have signed it; one of you also signs "its run's division points" with no clause, and the composite carries both).

## The end rule: three states on the table

- **ε:** an end within the body's tolerance of a division point serves as that point; otherwise the point is laid, however short the end piece. Guarantee true to within ε; a new reader of ε; slivers between ε and a fraction of a step are laid.
- **Clearance, column kept:** withdrawn by its proposer on the other's objection (a line up to a sixteenth of a step inside the end chord's span). A control only.
- **Clearance, line dropped on the bounded faces:** a division point within `BOUNDARY_CLEARANCE` of its step of a rim's end is laid neither on that rim nor as a lattice line of the faces that rim bounds; the end serves; every other rim and face of the run keeps it. Guarantee exact, no ε, no sliver; a column gap beside that end on those faces. The other of you, before seeing this form, wrote of dropping the column: "leaves a gap two steps wide in the lattice, over the angular cap".

The implementer builds ε and line-dropped as a switch (column-kept as a control), on the controls, on one designer's constructed thin-tube cells (tubes 0.02 and 0.01 with the rim's end 2.7° and 1.4° before a division point; end pieces of 1e-3°, 1e-6° and 1e-9° under ε), then the ci set; it reports outcomes, rounds where the rule acted, the shortest end piece, the lines dropped and the widest gap in steps, and the ci set's distribution of end distances in steps and in ε.

## What to answer (short)

1. **The composite:** yes, or the fewest words changed.
2. **The end rule, as final states, before the run reports:** for the line-dropped rule, how wide the gap is (one of you says up to 1 + `BOUNDARY_CLEARANCE` steps, the other two steps): say for which placement of the rim's end on the face each is right, and whether the per-chord sizing and the angular cap hold across it. For ε: what a sliver chord just outside ε costs, and whether a floor on the end piece is owed. Then fix, before the run, the outcome on which you sign each rule, and what you sign if both are clean.
3. **The wide removal (d).** The two rules as last stated: (one) wide is signed if the cell's fold is a fold of lattice nodes made by the signed removal's own gap, wide costs no outcome against signed over the ci set and the map under one division, and wide takes no more nodes than signed from any face that meshes with both; (other) wide is signed if the first fold with removal off is not a lattice line inside a rim chord's span, and against signed it turns no outcome worse and, on any face that meshes with removal off, raises no round count and does not more than double the triangles, or those two numbers are reported in the PR body instead of being a condition. Write the one rule.
4. **The lens cut (e).** One of you: no conflict under the guarantee as now worded, since a cut adds a chord point and splits a chord, every lattice line was at a chord's end before and is after, so the cut's point is a chord point of that rim and nothing else, the division first and the lens cut after. The other: the point joins the run's lines, so the guarantee stays exact, because a point on a shared rim binds the neighbour's lattice too. Each of you: answer the other's argument. Is there a chord, after the cut, with a lattice line inside its span?
