# Fork 12 — round 7, for designer B

Read `addendum-7.md` first (the rims chorded alike: every run meshes, removal off and on, no round on any face).

## The other designer's round 6 answer, word for word

> TESSLANE fork 12, designer, round 6. (Read round6-for-A.md only. Nothing run.) The orchestrator's reading of my position is right.
> 
> ## (a) The case: the rims cut alike mesh with removal off at both tubes, and single-rim columns need removal at tube 0.1
> 
> Two final states.
> 
> **Final state, mine.**
> - Text: one sentence ("the rims a face has along an axis, and its lattice, divide that axis as one").
> - Code: one chord cut in `chords::tighten`, beside fork 11's lens cut, plus columns read as a list. The removal goes, with its barred places, its round budget and its skip in the correction.
> - Outcome: every face with rims along an axis has no node inside any rim chord's span, by construction. The two-rim body meshes at 0.1 and 0.05.
> 
> **Final state, the other designer's.**
> - Text: the rim sentence plus the wide removal paragraph.
> - Code: columns read as a list, a "which rim" rule, and the removal machinery kept.
> - Outcome: a node another rim's chord still catches is cleared after a fold. The two-rim body meshes at 0.1 and refuses at 0.05, as a row. A later fork asks for the rims to agree, and that fork then reopens the removal's fate, so Ev is asked twice.
> 
> On §4's questions I hold mine.
> - **Can the bad state be unrepresentable?** Mine makes "a node inside a rim chord's span" impossible by construction. Theirs leaves it possible and detects it after a fold.
> - **Is anything kept in step by hand?** Theirs has two mechanisms, one repairing the other's gap, and the "which rim" choice changes which nodes the second one deletes.
> - **Does every refusal earn its place?** Theirs refuses a valid body at tube 0.05 that the measured state meshes.
> 
> Their best argument is that removal "makes the which-rim choice harmless to correctness". I reject it: that holds only where the tube is thick enough for one row to clear the other rim's chords. At 0.05 it is not harmless, and their own computation (0.952 > 0.924) shows it. I accept their arithmetic for M-f: exactly two nodes, at −45° and −315°, are past a cut-rim chord. That is a clean reading of the mechanism, and it supports the cause, not the removal.
> 
> **Should this fork ask Ev for the cut now, with what is known?** Not on M-f′ alone. The cut reaches every face with two rims along one axis, which includes plain cylinders and cones and any notched pipe. So before Ev sees it, it needs the ci set and the pole map run under the cut, logging outcomes, rounds, triangle counts and the chord points added. That is the same bar the column change met in M-d. In the case posited, I would ask Ev once, after that run, with the cut, the columns and the strike together. I would not send the keep-wide version first and the cut later, because that asks Ev twice and the second answer undoes the first.
> 
> **Is there any face left that the removal is for?** None measured. The removal's reason (a node past a chord, in its lens) can still arise in principle beside a curved boundary that does not run along an axis: a section curve, or an oblique trim. Fork 11's lens cut covers boundary points there, not lattice nodes, and the clearance keeps nodes off. The pole map is where removal fires today, on such boundaries, and no outcome needs it. So after the strike, a future face of that kind refuses typed (`FoldedTriangle`), as before PR 8761, and becomes a row with its body in hand. That is reversible, and better than keeping a mechanism for a case nobody has.
> 
> ## (b) The other results
> 
> - **The body refuses either way (cut alike, removal off and on).** The cut is not the cure, so it is not proposed. The rim sentence stays one-rim. The branch then turns on the orchestrator's 1(a): if the unit's chosen single-rim columns mesh tube 0.1 only with removal, keep it, wide. Otherwise strike. On keep, I take the other designer's final state as written.
> - **It meshes only with removal.** The cut does not earn its place on its own. I take the other designer's final state: the one-rim sentence, removal kept in the wide wording, the two-rim face at 0.05 as a row. I'd add one line to that row: cut plus removal meshed it, so a later fork weighs the cut with that fact.
> 
> ## (c) The split, as Ev should read it (if the body meshes with removal off)
> 
> One answer cuts each rim's chords at the points of the face's other rims along the same axis, so no node ever stands inside a chord's span. That strikes the removal you signed, because nothing then needs it. It has to be measured over the whole test suite before you are asked, because it adds chord points to plain cylinders and cones too.
> 
> The other keeps today's chords, keeps the removal widened to every lattice node of a fold to clear the nodes a second rim's chords still catch, and leaves the thinnest two-rim face refusing until a later question about rims agreeing.
> 
> ## For the orchestrator, new only
> 
> - **M-f′ alone does not complete my case.** If it meshes, the cut must then run over the ci set and the pole map with removal off (outcomes, rounds, triangle counts, number of chord points added, and on which surfaces) before the question goes to Ev. I'd queue it right after M-f′, conditional on M-f′ meshing.
> - **I accept the other designer's unit note** that the cut must not add a point a rounding away from an existing one. On the row's own body the rims agree to rounding. The cut needs fork 11's rule, that "an aligned rim must not be cut by a rounding", decided by identity (the same vertex or the same chord-point azimuth from the same schedule), not by a tolerance.
> - **The other designer's "split each rim by hand with `Body::split_edge`" is the same experiment as M-f′.** Splitting the edge is a clean way to build it without touching `chords.rs`, so either form will do.

## What is asked

By the orchestrator's reading, the two round 6 answers hold the same final state in the case addendum 7 reports: the rims a face has along a chart axis and its lattice divide that axis as one, each rim's chords cut at the other rims' chord points, the lattice through all of them, and the removal paragraph struck with its code. Both make it conditional on a count of the cut over the ci set, which the implementer is running now.

1. Is that reading right of you? If the other's answer, or addendum 7, moves you on anything, say what and why.
2. **Before the count is in**, say what it has to show. For each thing it reports (faces with two or more rims along one chart axis whose chord points differ, by surface kind; chord points the cut adds after closure; outcomes that change; fold and correction rounds; triangle counts before and after; rims that agree to a rounding but not bit for bit), name the result that would make the sentence bind every arm, the result that would scope it to the torus, and the result that would make you withdraw the cut and fall back to the one-rim sentence with the removal kept. A rule fixed now is worth more than a reading made after the number.
3. Is anything else needed before Ev is asked: the other arms with a rim along a chart axis under the columns change (M-h), the thinner tubes, the single-rim runs? Name only what could change the text Ev signs.
4. Your `## For Ev` as it would stand if the count comes back clean, with a named blank wherever a number from the count goes. Lead with the decision; say in plain words what Ev is being asked to sign, that it strikes a rule Ev signed on PR 8761 the same day and why nothing measured needs it, and what a mesh gains in triangles. Ev reads on a phone and has not followed the measurements: define each term, and keep it under 60 lines.
5. `## For the orchestrator`: what the unit that builds this owes (the cut by identity and not by tolerance; where in the chord pass it sits beside the lens cut; closure across shared rims; what is removed), and rows to file.

Send your answer to the orchestrator as before. At most 120 lines.
