# Fork 12 — round 11, for designer B

## The other designer's round 10 answer, word for word

> TESSLANE fork 12, designer, round 10. (Read round10-for-A.md and addendum-11.md. Nothing run; one computation, marked.) The orchestrator's reading of where we stand is right.
>
> ## 1. One sentence (one-division means)
> > A face that lays a lattice, and its rims along one of its chart's axes, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim asks among the lattice faces that share rims around it; each such rim takes the division's points inside its arc, and its own two ends; the lattice's columns are the division's points; a face with no such rim keeps its lattice's own columns.
>
> How it differs from the other designer's wording:
> - **The faces the rule binds:** I take theirs (only faces that lay a lattice). I rephrase "the rims a face's lattice reads" as "a face that lays a lattice, and its rims", which says the same thing in plainer words.
> - **The guarantee:** I hold mine ("no line of the lattice falls inside a rim chord's span") over theirs ("with a lattice line at each chord's end, no node stands inside a chord's span"). Under one division an end piece, from a rim's vertex to the first division point, has no lattice line at its vertex end. Theirs states a premise that is false there. Mine states the consequence, which holds for every chord. I take their "inside a chord's span" over my older "under a chord's middle" (the tube-0.02 cell), and mine already says it.
> - **The run is named** ("among the lattice faces that share rims around it"). A reader of the page must learn that a face's count can come from its neighbours. Otherwise a face meshing finer than its own δ needs is unexplained.
> - **"Keeping its step past the rims' ends" is dropped.** Under one division the columns are the division across the whole window, so there is no "past the ends" any more. That also means columns stay uniform at 2π/n: no list, no per-gap bound, a simpler unit than the cut's.
> - **"A face with no such rim keeps its own columns" is added** (addendum 11, §4 below).
>
> ## 2. The guarantee: I check and confirm the other designer's equator argument (computed)
> Take a rim chord AB, a node N, the chord's tangent t̂, the outward horizontal direction from the axis m̂, and the axis direction â. N − A ≈ d·m̂ + h·â (+ s·t̂), where d is how far N lies beyond the chord's line seen down the axis, and h is its offset along the axis. Then n = ±(t̂ × (N − A)) = ±(h·m̂ − d·â) up to orientation:
> - the radial part of the triangle's normal comes from h;
> - the axial part comes from d.
>
> The fold read dots n with the face's outward normal at each corner:
> - **On a rim whose face normal is horizontal** (the torus's equators, every cylinder rim), the dots at A and B read only h, whose sign is fixed by which side of the rim the face lies. At N the d term enters with the sign that helps whenever N is beyond the chord's line, which holds for every node within the span. So no node in the span folds a triangle on that chord.
> - **On a rim whose face normal has an axial part** (a torus rim off its equators, a cone rim, a sphere latitude off the equator), the dots at A and B read d, and a node beyond the line folds. That is the row's fold.
>
> So the inner equator cannot make this fold, and the two-rim regression is then explanation 1 (imported end points) or 2 (the guard), not 3. R4 confirms it.
>
> What the clause may claim: the geometric fact ("no line of the lattice falls inside a rim chord's span") for every rim, and "where a triangle on that chord *can be* wound against the face". "Can be" stays true, because on cylinder and equator rims it cannot.
>
> **Where alignment is needed at all:** on rims where the face's normal leans out of the rim's plane. I keep the rule uniform. It is simpler to state, harmless where unneeded (cylinders: clean on the ci set), and its cost under one division is bounded by the run's largest count. If R2 shows cylinder runs carrying a large share of the triangle growth with no fold to cure, the means can skip rims whose face normal lies in the rim's plane. That is a means change, not a principle change.
>
> ## 3. If a cell meshes only with the wide removal under one division
> First I ask to see that cell's first folded triangle, with removal off.
> - **A node inside a rim chord's span:** the division is incomplete (a rim missing from the run, or a probe defect). Fix that; I sign no removal text.
> - **A fold of another kind** (a chord of a boundary that is not a rim, such as the section curve; or lattice nodes alone after a gap): that is the removal's own reason (a node past a chord), outside the rule's reach. I would then sign the wide paragraph *if* wide, run under one division over the ci set and the map, costs no outcome against signed. Addendum 8's 38 needless nodes were taken on misaligned columns, so they do not count against it here, but its cost under one division must be read.
> - **If wide costs an outcome:** the paragraph stays as signed.
>
> I differ from the other designer only in the second case. "Signed only" would keep a trigger narrower than its reason after we have a face that needs the wider one.
>
> ## 4. Addendum 11
> - **The seam guard is the probe's caution.** No text and no limit are needed. The least set drops "R1 on the ci set". What remains is the controls (c 0.95 above all) with the guard lifted, under the winning means.
> - **A rimless face under one division** keeps its lattice's own columns at its own step. It is in no run, so no division reaches it. The sentence says so (§1). The probe's no-columns reading costs rounds and is not the rule.
> - **The 30 pole-row reds** confirm that "rim" needs "of nonzero length". I sign the definition as both have it, with no exceptions.
>
> ## 5. The least set before Ev
> 1. The schedule note: whether coordinate-line rims can take a run's division, and the count path (`sizing::turn_count`, `AnalyticRow::axis_count`).
> 2. The winning arm on the controls: the 10 one-rim cells, the 4 two-rim cells, c 0.95 and the lane's δ row's body, at five δ, with removal off, signed and wide, seam guard lifted. This is R3 under the final means.
> 3. R4 on any control that still folds.
> 4. The winning arm over the ci set and the map, with walked faces logged: outcomes, rounds, triangles, rim counts before and after, the shortest end piece, and the end-vertex ε reads.
> 5. The near-pair trace, only if the cut arm wins.
>
> **The question for Ev:**
> > A thin torus less a box refuses because a face's rims and its lattice divide the same axis separately, so a lattice point can sit inside a rim chord's span and its triangle turns inside out. We recommend one sentence in `[mesh.sizing]` making them one division (the axis divided once, at the finest count its rims need), measured to mesh every refusing cell and to make the test set's meshes ⟦p⟧% larger. With that in, nothing measured needs the lattice-node removal you signed on PR 8761, so we recommend striking it ⟦or: widening it to every lattice node of a fold, for the face that still needs it⟧.
>
> ## 6. Ratified text the one-division means touches, besides the rim sentence
> - **"A count is the ceiling of a window over a step, with nothing added."** Add: "A rim along a chart's axis is counted on its run's division instead: the ceiling of a whole turn over the finest step its run asks." The rounding note ("two builds… may differ by one piece") still applies, to the turn.
> - **"Rim chords use the face's grid step", first paragraph.** "The pieces are a dyadic partition of the edge, each at its own count… (`schedule.rs`)" then describes every edge *but* a rim along an axis. Add: "A rim of a lattice face along its chart's axis takes its points from its run's division instead (below)." "Spans at most one lattice step on each chart axis" still holds, since n ≥ every face's need.
> - **`MAX_ANGULAR_TURNS`.** "An edge's carrier counts its chords over that width (`sizing::turn_count`)… the lattice counts its columns… (`AnalyticRow::axis_count`)" no longer describes rims in a run or the columns of a face that has rims. Each needs "except where a run's division counts them". "A closed rim… is a polygon of at least eight chords" still holds (n ≥ 8).
> - **"Make the mesh as coarse as possible without extra work."** No word changes, but the PR must say that a face in a run can be meshed finer than its own δ asks, up to its run's finest. That is "refines slightly past it", and the count says by how much.
> - **Fork 11's lens cut (signed the same day) conflicts with the division.** It adds a point at a chord's foot on plane, cylinder and cone faces. On a cone rim, that is a rim chord point the division does not hold, so a lattice line no longer stands at every chord end there. Either the lens cut's point also becomes a column (columns become a list again, on those faces only), or the guarantee is limited to rims the lens cut has not cut. That wants a word with the sibling lane before text goes to Ev. On cylinder rims it is harmless by §2.
> - **The clearance bullet:** unchanged. A node on a division column at the row of an interior rim coincides with that rim's chord point and is not laid ("the boundary point already there serves").
>
> ## For Ev
> Not ready. Waiting on: (1) the schedule note; (2) the one-division arm on the controls with removal off, signed and wide (R3 under the final means); (3) R4 on anything still folding; (4) that arm over the ci set and the map with walked faces logged; (5) the lens-cut interaction settled with the sibling lane.
>
> ## For the orchestrator, new
> - The lens-cut conflict (§6) is new, and the sibling lane `tesslane/chord-lens-cut` should hear it now. Ask it whether its cut can land on a rim along a chart axis of a cone face, and how often over the ci set.
> - R4 prediction, matching the other designer's: no folded triangle has its chord on the v 180° rim.

## Where the two texts still differ, as the orchestrator reads them (correct it if wrong)

Agreed now: the means and its order; the guarantee clause ("no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face"); the rim definition; the equator argument (each of you computed it, and both predict R4 finds no fold on the v 180° rim); the seam face owes no words; the rule stays uniform over rims though the need is narrower, with that said in the PR body.

Still two texts:
- **(a) Whose count sizes the division.** One wording: "the largest count any rim or lattice of its run of coaxial faces asks". The other: "the largest count any rim asks among the lattice faces that share rims around it".
- **(b) A rimless face.** One wording adds a clause to today's means ("a face with no such rim keeps its lattice's own columns"); the other says no words are owed because the sentence does not reach such a face.
- **(c) The opening words.** "The rims a face's lattice reads along one of its chart's axes, and that lattice" against "A face that lays a lattice, and its rims along one of its chart's axes".
- **(d) A cell that meshes only with the wide removal, where the fold is not a node inside a rim chord's span.** One of you signs the wide paragraph if wide costs no outcome against signed over the ci set and the map under one division; the other signs it only for a fold the signed removal's own gap made, and provided it takes no node from a face that meshes without it.
- **(e) New, raised by one of you:** the sibling unit's lens cut (signed by Ev on PR 8761 the same day; a rim chord takes a point where a boundary point stands in its lens, on plane, cylinder and cone faces) can add a rim chord point the division does not hold. The sibling lane has been asked whether its cut can land on a rim along a chart axis of a lattice face, and how often over the ci set; its answer will come as an addendum.
- **(f) R4.** One of you would run it only if the one-division arm leaves a regressed control refusing; the other lists it for any control that still folds. These read as the same; say if not.

## Round 11: what to answer

Read `addendum-12.md` (the schedule note: feasible as a post-pass, one condition, three costs; and the trace of the rounding-near pairs) if you have not answered it. Run nothing. Short answers.

1. **(a), (b), (c):** for each, take the other's wording or hold yours with the one reason a reader of the page would care about. Then write the one sentence as you would sign it now.
2. **(d):** state the one rule both of you could sign for that case, or the smallest difference that remains.
3. **(e):** as final states, what should hold where the lens cut adds a point to a rim that a run's division sizes: the point joins the division's lines on that face, the guarantee is limited there, the lens cut reads the division, or something else. Say what you would need measured.
4. **Addendum 12:** does the schedule note's condition (a rim's edge whose other side reads the span) or any of its three costs change the text or the least set? Does the pair whose end vertices sit an ulp apart on one ruling change how an end's u is read, or what the ε comparison is for?
5. **The ratified sentences the means touches:** the two lists above differ in wording, not much in content. Say whether you sign the other's list as the set the PR must edit, and name anything in it you would not.

End with your `For Ev` as it stands, or "not ready" and the list it waits on.
