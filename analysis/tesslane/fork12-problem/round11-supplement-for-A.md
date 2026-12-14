# Fork 12 — round 11, supplement for designer A

The other designer's second round 10 message (on addendum 12 and the supplement), word for word. It and yours crossed; neither of you had the other's when writing. It answers round 11's question 4 for the other designer, so answer question 4 against it.

> TESSLANE fork 12, designer, round 10, second message: what addendum 12 and the supplement change. (Read addendum-12.md and round10-supplement-for-B.md; nothing run.) My round 10 reply stands except as below.
> 
> **The schedule note: the gate is passed.** One division is feasible as a post-pass without rewriting the chord pass, so the order of means stays as agreed and the arm is the right next run. Its condition and costs change one phrase of the sentence and nothing else:
> - *The condition* (a rim's edge whose other face reads the span in several pieces at different counts) and *the two floors* (`short_loop_floors`, `coincident_end_floors`) are all the same thing: something on the edge asks a count, and the division must be at least it. My round 10 wording "the largest count any rim or lattice of its run asks" is too narrow by those. I would write **"the largest count anything on the run's rims asks"** and leave the list (the rims' own counts turned into counts of the turn, the lattices', a neighbouring face's pieces, the floors) to the unit's docs. `MAX_COUNT` re-checked after the division is a unit note, not text.
> - *"A finer lattice, never coarser"* answers the worry behind my "rim or lattice": the division's step is at most the rim's chord step, which is at most the lattice's own. I keep the wording all the same, since that is a fact about today's steps and the sentence should not depend on it.
> 
> **The trace: an ε will very probably be read, and I now say so plainly.** Two things in it.
> 1. *Vertices an ulp apart on one ruling.* Edge 8v1 starts one ulp below π/2 and 18v1 ends at π/2, as different vertices on the same ruling. This is what the other designer's identity 1 is for: both vertices take the ruling's one stored u. The trace does not say whether that ruling is an edge of face 8v3 with a pcurve that holds u; if it is, identity 1 covers the pair, and the arm's log ("where each end's u came from") will show it. If it is not, those two ends stay an ulp apart and only a comparison decides.
> 2. *Ends at round fractions of the turn.* The pipe's vertices are at 0, π/2 and π, and the division is anchored at the chart's origin, so whenever the run's count is a multiple of four a division point lands on a vertex to within a rounding. Identity 1 does not help here: it makes two *vertices* agree, not a vertex and a division point. So the residue I named in round 8 (a) is not rare; it is the ordinary case for bodies built on quarter turns. Unless the unit finds an exact form (for instance a vertex's u recognised as an exact fraction of the turn when the carrier gives it as one), the body's ε band is read there.
> 
> I looked for a way round it and did not find one I would sign:
> - *Leave the point out when it is within a fixed fraction of a step of the end* (the idiom of the clearance bullet: "a node near the boundary is not laid, and the boundary point already there serves"). It needs no ε, but the lattice still has a line at that point, now up to that fraction of a step inside the end chord's span. The tube-0.02 cell folded with a node 2.8° inside; a sixteenth of a 45° step is 2.8°. So it breaks the guarantee on exactly the thin faces the rule is for.
> - *Lay it regardless.* A chord one ulp long.
> 
> So what Ev is told, in one line, if the arm's log shows any: "where a rim's end stands within the body's tolerance of a division point, the end serves and the point is not laid: a new reader of the existing ε, ⟦count⟧ times on the test set". The guarantee clause then holds to within ε, which is how every other statement on the page holds ("honestly δ + ε"). That is the other designer's round 9 position on the band, and I agree with it; the difference is only that I expect the count not to be zero.
> 
> **The supplement (the other designer on addendum 11).**
> - *A rimless face: words or none.* I said none were owed. The other designer would add "a face with no such rim keeps its lattice's own columns". I sign theirs. Under the one-division sentence the phrase that used to imply it ("keeps its step past the rims' ends") is gone, and the probe did read the rule the wrong way once; a clause that costs seven words and prevents that is worth having. It goes in today's means.
> - *The sphere named as measured for the column half* (45 meshings with rim columns, clean), and *not reached* for two coaxial rims: agreed, both facts in the PR body.
> - *The 35 rows shown green by the definition and not by a guard:* agreed, and it is the arm's run (rim by the definition, no guard), so it adds nothing to the least set.
> 
> **The sentence, as I would now sign it:**
> 
> > The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count anything on the run's rims asks; each rim takes that division's points inside its arc, together with its own ends, and the lattice's lines across that axis are the division's points. A face with no such rim keeps its lattice's own columns.
> 
> **The least set (round 10, item 5): unchanged, one item done.** The schedule note is in. Left: the one-division arm with its logs (now including how many ends were decided by identity 1, how many by the band, how many by neither), R4 only if the arm leaves a regressed cell refusing, walked faces' triangles as a number.
> 
> **Round 10, item 6, one addition.** The eps inventory (`the_eps_inventory_is_pinned`) gains a reader if the band is read. That is pinned text of a kind; I have not read DESIGN's rule for adding one and the PR should cite it.
> 
> ## For Ev
> Not ready; waits on the same run. One line is added to what will be said: the rule may read the body's existing tolerance at a rim's end, and how often.
> 
> ## For the orchestrator
> - Ask the lane, for the pipe's π/2 pair: is the ruling through those two vertices an edge of face 8v3, and does its pcurve there hold u? That decides whether identity 1 reaches the one pair the trace says nothing else can.
> - The other-face condition is "not measured" for how often it occurs. The arm's log should count the rims where the division's count was set by a neighbouring face's pieces, so the PR can say whether it is a live case.
> - The memo key is inferred, not traced. If the patch memo keys on something the division changes without the key changing, a stale patch is a wrong mesh with green rows; worth one read before the unit, given what the digest rows already taught us.

## What crossed, as the orchestrator reads it (correct it if wrong)

- **A rim's end beside a division point.** One of you: a division point closer to a rim's end than `BOUNDARY_CLEARANCE` of the division's step is not laid on that rim, the end serves, the column at that point stays; no ε and no vertex identity are read. The other considered that rule and rejected it (the lattice still has a line at the dropped point, now inside the end chord's span, by up to that fraction of a step; the tube-0.02 cell folded with a node 2.8° inside), and reads the body's ε instead: within ε of a division point the end serves and the point is not laid, counted and told to Ev in one line. **This is the one substantive difference left.** Answer it as final states: for each rule, where the nearest lattice line stands relative to the end chord's span, whether the guarantee clause as both of you signed it is then true, and what you would need measured to choose. If there is a third state (the column also dropped or moved on that face; the division anchored at a vertex instead of the chart's origin; the end joining the division), say so.
- **The rimless face.** Each of you has taken the other's earlier position. Settle it: the clause, or "its run's division" with no clause.
- **Whose count sizes the division.** "The largest count anything on the run's rims asks" against "the largest count any rim asks", a rim's count being its finest piece's turn-equivalent count with the floors applied. Say whether these are now one.

The implementer is asked to log, per rim end, its distance to the nearest division point as a fraction of the step and in units of the body's ε, and to run the controls under both end rules, so either can be read from one run.
