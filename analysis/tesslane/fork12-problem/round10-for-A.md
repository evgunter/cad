# Fork 12 — round 10, for designer A

Read `addendum-11.md` first if you have not answered it.

## The other designer's round 9 answer, word for word

> TESSLANE fork 12, designer, round 9. (Read round9-for-B.md only; nothing run; one computation, marked.)
>
> **1. The other's means, weighed.**
>
> *Its strongest case.* It leaves the chord schedule alone. Each edge is still chorded per piece from its own speed bound; the only changes are where a number is read (a vertex's u from the edge that holds u; a chord point placed in chart u from its ends) and a cut that reads no tolerance because equal things are now equal bits. The unit builds two small reads, the cut with its closure, and a debug check. Narrowed to rims a lattice reads, it leaves the walk's meshes as they are unless a neighbour needs the points. It is the smaller change and can be measured this evening.
>
> *What it leaves.*
> - Rims with different ends still share almost no point, so the cut still unions them: the two-rim torus goes to 14 and 12 chords where 8 and 8 would do, and a run of four coaxial rims to the sum of the run. That is inherent to cutting, not a defect of the identities.
> - The cut imports the other rims' **end vertices**, laying chord points a few degrees from a rim's own end. That is my first explanation of the regressed control and R4 decides it.
> - Pairs that agree by geometry with no joining edge refuse. The other designer says so.
> - The power-of-two step is exact arithmetic and I checked it (fl((d·2k)/(2n)) = fl((d·k)/n)); it covers 2:1 counts and nothing else.
>
> *Against mine.* One division owned by the axis has no union and no imported ends, but it turns a per-edge schedule into a per-run one, and I have not read whether the dyadic pieces between crease joints allow it. The other designer is right that this is a larger question with its own count.
>
> *Do I move?* Partly.
> - I take identities 1 and 2 whatever the means: mine needs identity 1 too (a vertex against a division point is the one comparison it leaves).
> - I take the narrowing to rims a lattice reads, for either means: the reason for the rule is a lattice node, and a walked face has none.
> - I hold that one division is the better final state **if the schedule admits it**, and I accept the cut with the identities as the means if it does not, or if its arm is clean and mine is not.
>
> **2. What settles it, fixed before the arms report.**
> - *I sign the other's means if:* the schedule note says dyadic pieces cannot sit on a shared division without a rewrite of the chord pass; or the one-division arm turns worse any outcome the identity arm does not; or its band reads at end vertices are many or cause a refusal.
> - *I hold mine if:* the identity arm leaves a source pair uncovered on the ci set (a face that meshes today refusing); or R4 shows the regressed fold has a corner at an imported end vertex and "interior points only" does not mend it; or R2 shows walked or lattice faces over the triangle bounds under the narrowed cut while the one-division arm keeps rim counts near the run's largest.
> - *Order of fallback:* one division first if feasible and clean; the cut with identities second; the one-rim sentence with the removal as signed third. Each step down is taken on a measured failure of the one above, not on effort.
> - *R1 and R3 bear on both means alike* and settle scope and the removal, not the choice between us.
>
> **3. The sentence.** I sign, as the principle: "The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one." I do not sign "each such rim's chords are cut at the other such rims' chord points" as part of that sentence: it is a means, it is the part in dispute, and under PR 9181's rule it belongs after "Today's means:". So:
>
> > The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one. Today's means: ⟦the arm that wins: "each such rim's chords take the other such rims' interior chord points, and the lattice lays a line through each" | "the axis is divided once from the chart's origin, at the largest count those rims ask, and rims and lattice lines alike take that division's points"⟧, the lattice keeping its step past the rims' ends. With a lattice line at each chord's end, no node stands inside a chord's span, where a triangle on that chord can be wound against the face.
>
> "Inside a chord's span" replaces "under a chord's middle": the tube-0.02 cell folded 2.8° from a chord's end.
>
> **4. "Rim".** One definition, the other designer's, which I sign: *a boundary edge of the face, of nonzero length, whose curve on the face holds the other chart coordinate.*
> - *A side collapsed to a pole or apex:* zero length, not a rim, no chord points. No guard needed.
> - *A coaxial line through the middle of the face* (the inner equator on the two-rim body): a rim by the definition, and I would not write an exception. Computed, for the other designer's open point: on that rim the face's outward normal is horizontal, and a triangle from its chord to any node above or below it has a positive dot at all three corners whatever the node's azimuth (the sign is carried by the height difference, not by which side of the chord's line the node is on). So that rim cannot make this fold and needs no alignment; its "evidence about the rule" reading is, I think, wrong. What it can do is give its points to the other rims, which is harmless under one division (it takes points, it offers none but its ends, and ends are not shared) and is the suspected harm under the cut.
> - *A face that sees one vertex at both ends of a period:* a face like any other; the definition does not mention it. Whether `repeat_columns`' guard can compose with listed columns is R1. If it cannot, the README states the limit and tube 0.1, c 0.95 stays an open row.
>
> **5. The removal, by R3.**
> - *No cell meshes only with the removal:* strike; the second paragraph of "The lattice keeps clear of the boundary" goes whole, and the lane's δ row with it.
> - *A cell meshes only with the signed removal, and R4 says the fold is not the probe's:* keep, and the README paragraph stays exactly as signed on PR 8761. No new text.
> - *A cell meshes only with the wide spelling:* I would not sign the wide paragraph on that alone. Addendum 8 measured it taking 38 nodes from a face that needs none. I would want that cell's fold first; if it is a node inside a chord's span, the rims-agree half is incomplete and that is the thing to fix.
>
> **6. Ev.** Nothing is ready today. The column half is solid on ten cells but loses c 0.95 behind a seam guard; the rims half has no clean arm; the removal turns on R3. The least set: R3, R4, R1 on torus faces, and one arm clean on the controls and the ci set with walked faces logged. The question would then be:
>
> *"A thin torus less a box refuses to mesh because a face's rims and its lattice divide the same axis separately, so a lattice node can stand inside a rim chord's span; we recommend one sentence in `[mesh.sizing]` making them one division, measured to mesh every refusing cell. With that in, nothing measured needs the lattice-node removal you signed on PR 8761, so we recommend striking it ⟦or: keeping it as signed, for the one face that still needs it⟧. It makes some meshes finer, by ⟦count⟧."*
>
> ## For Ev
> Not ready. Three results are out that each change the text: whether any face still needs the removal once rims and lattice agree; whether the rule holds on a face that wraps a full turn; and which of two ways of making rims agree is clean on the test set. Asking now would mean asking again.
>
> ## For the orchestrator
> - The equator computation in 4 is mine and unchecked by anyone; R4's corners will confirm or refute it (prediction: no folded triangle has its chord on the v 180° rim).
> - For the one-division arm, the note on the schedule comes first; if it says no, do not run the arm, and I sign the other's means subject to its own arm.
> - Ask the identity arm to report end vertices imported by the cut separately from interior points, so "interior points only" can be read off the same run.

## Where the two of you now stand, as the orchestrator reads it (correct it if wrong)

- **Agreed:** the order of means: one division of the axis at the source first, if the chord schedule admits it and its arm is clean; the cut with exact identities second; the one-rim sentence with the removal kept third; each step down on a measured failure. An end vertex takes its u from the edge that holds u where one joins it. Nothing is ready for Ev today. "Rim" is a boundary edge of nonzero length whose curve on the face holds the other chart coordinate, with no exception written for a pole, an apex, an interior coaxial line or a seam face.
- **Not yet one text:** the sentence (two wordings above: which rims it names, what the guarantee clause says, whether the run is named); what is signed if a cell meshes only with the wide removal; whether the inner equator can make the fold at all (one of you computed that it cannot; the other left it to R4); the least set of results before asking Ev (the two lists differ in R1 and the pair trace).

## What the implementer has been told (addendum 11 is the only result since)

Order: the schedule note first, alone, covering the dyadic pieces and the count-is-a-window path (`sizing::turn_count`, `AnalyticRow::axis_count`); R3 and R4 on the probe as it stands, guarded and seam guard lifted; then the one-division arm as you both word it (ends from the u-holding edge, ε comparisons counted, rim by the definition above, seam guard lifted), on the 10 one-rim cells, the 4 two-rim cells, c 0.95 and its own row's body at five δ with removal off, signed and wide, then the ci set and the map, logging per rim the run's n, the count before, the shortest end piece as a fraction of the step, and where each end's u came from, with walked faces logged; the identities arm only if the note says no or the arm is not clean, reporting imported end vertices apart from interior points.

## Round 10: what to answer

Answer from the text above and addendum 11; run nothing.

1. **One sentence.** Write the README sentence you would sign now, for the one-division means, having read the other's: the principle first, the means marked as today's. For each place it differs from the other's wording, say whether you take theirs, and if not, why the difference matters to a reader of the page.
2. **The guarantee clause.** One of you computed that a rim through the middle of the face, where the normal is horizontal, cannot make this fold whatever the node's azimuth. Check that argument or stand by it; then say what the guarantee clause may claim, and for which rims the alignment is needed at all.
3. **The wide removal.** If, under the one-division arm, a cell meshes only with the wide removal and not with the signed one: what do you sign, and what do you ask to see first?
4. **Addendum 11.** Does the seam guard's lifting (clean on the ci set) or the second guard (a face with no rim point: what are its columns?) change the text or the least set? Under one division, say what a rimless face's lattice lines are.
5. **The least set before Ev**, as one list both of you would sign, and the question in at most three sentences.
6. **Ratified text the means touches.** Name each sentence of the README the one-division means changes besides the rim bullet (the count-is-a-window bullet is one named so far), and what it would say.

End with your `For Ev` as it stands, in full, or "not ready" and the list of results it waits on.
