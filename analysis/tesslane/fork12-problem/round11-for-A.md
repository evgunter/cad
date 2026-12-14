# Fork 12 — round 11, for designer A

## The other designer's round 10 answer, word for word

> TESSLANE fork 12, designer, round 10. (Read round10-for-B.md and addendum-11.md; nothing run. My reading of addendum 11 went to you a few minutes ago and is folded in under 4.) Your reading of where we stand is right.
>
> **1. One sentence.** I sign the other designer's, with two changes:
>
> > The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim or lattice of its run of coaxial faces asks; each rim takes that division's points inside its arc, together with its own ends, and the lattice's lines across that axis are the division's points.
>
> - *Taken from theirs, as they stand:* the guarantee as "no line of the lattice falls inside a rim chord's span" (it is exact, end pieces included, where my "a column at each chord's end" was false at a vertex end); "together with its own ends"; the run named. Their last clause also replaces my "keeps its step past the rims' ends", and better: past a rim's end the lines are still the division's.
> - *Change 1, "a face's lattice reads" for "a face has".* This is the narrowing the other designer proposed in round 8 and I took. It matters to a reader because it says who the rule is for: a walked face lays no lattice, so its rims join a run only through a neighbour that does.
> - *Change 2, "any rim **or lattice**".* A face's lattice can ask a finer step on that axis than any of its rims does (the face's own cell bound at δ). If the division were sized by rims alone, that face's lines would be too coarse for its bound, or it would add lines off the division and break the guarantee. The count is the largest anything on the axis asks.
>
> **2. The guarantee clause, and the inner equator.** I stand by the computation, and restate it so it can be checked. Take a chord AB of a rim on the inner equator (v 180°), and a node C at any azimuth inside the chord's span, above or below. The triangle's normal is the chord's direction crossed with (Δρ outward, Δy up), where Δy is C's height off the equator and Δρ ≥ 0 because every point of the face is at least as far from the axis as the equator. At A and B the face's outward normal is horizontal, toward the axis, and its dot with the triangle's normal is |Δy|·cos(w/2) in one winding: it does not contain Δρ at all. At C the dot is a positive multiple of |Δy|·cos φ + Δρ. All three have one sign for every such C, so no azimuth folds. Contrast the top and bottom circles, where the outward normal is along the axis and the dot at A and B is the plan-view side of the chord's line, which is what a node inside the span gets wrong. Not run; R4's corners will show whether any fold has its chord on the v 180° rim (I predict none).
>
> What the clause may claim: exactly what it says, "can be wound against the face". It names a possibility, not every rim. Where alignment is *needed* is narrower than where the rule applies: a rim along which the face's normal lies near the axis direction, with the face on the axis side of it (the top and bottom circles of an inner half torus; in principle a latitude circle near a sphere's pole with the face on the pole side). Where the normal along the rim is radial (an equator, a cylinder's or cone's circle) a node inside the span does not fold. I would not write that list into the README: the rule is applied on every rim because telling the cases apart is more code than one division, which is `[mesh.sizing]`'s own test ("without extra work"). It belongs in the PR body, so Ev sees the rule is wider than the need.
>
> **3. A cell that meshes only with the wide removal.** I sign nothing on that alone. First I ask for that cell under the signed removal: the first triangle that stays folded, its corners by kind, and each lattice corner's line against the nearest chord point of every rim.
> - A line inside a rim chord's span: the division was not applied there. A defect of the arm or of the means; fix that, removal not at issue.
> - A fold of lattice nodes that the signed removal's own gap made (the round 1 argument): then the wide wording is right for that face, and I sign the text both of us signed, provided the same run shows it taking no node from a face that meshes without it. Addendum 8 measured it taking 38 from one.
> - Neither: a fold outside this rule (a section curve's chord), its own row.
>
> **4. Addendum 11.**
> - *Seam guard lifted, clean on the ci set:* no change to the text; it removes a limit I thought the text might owe. It changes the least set only by folding in: the one-division arm runs with the guard lifted and c 0.95 among its controls.
> - *The pole and apex rows:* the definition of a rim excludes them; no words owed.
> - *A rimless face under one division:* its lattice reads no rim, so it belongs to no run and its lines are laid as today, its window divided by its own count. The sentence does not reach it and should not: putting every lattice on an origin-anchored division would be a second, larger change that nothing measured asks for. The probe's "no columns" there was the hack's reading; the unit pins "unchanged".
>
> **5. The least set before Ev, one list.**
> 1. The schedule note (dyadic pieces; the count-is-a-window path).
> 2. The one-division arm, seam guard lifted, removal off, signed and wide: the 10 one-rim cells, the 4 two-rim cells, c 0.95, the lane's δ row's body, five δ; then the ci set and the pole map; per rim the run's n, the count before, the shortest end piece, and where each end's u came from. This run *is* R3 and the pair trace under the final means.
> 3. R4 only if that arm leaves either regressed cell refusing. If the arm meshes both, R4 explains a probe that no longer exists and goes in the PR body.
> 4. Walked faces' triangles, as a number for the PR body.
> I take the other designer's point that R2 cannot change the text under one division; they may take mine that the pair trace and R3 are the arm's own logs and not separate runs.
>
> The question: *"A thin torus less a box refuses to mesh because the lattice inside a face and the chords along its rims are laid out separately, so a lattice point can sit inside a chord's span, where its triangle turns inside out. We propose that a face's rims and its lattice share one division of the axis they run along, the axis divided once at the finest count anything on it needs, which meshes every refusing case measured and makes some meshes finer by ⟦count⟧. With that in, no measured face needs the lattice-node removal you signed on PR 8761, so we also propose striking it: do you sign both?"*
>
> **6. Ratified text the means touches** (`[mesh.sizing]`, from my reading of it for the first report; exact words to be checked against the page when the text is drafted):
> - *"A count is the ceiling of a window over a step, with nothing added."* A rim along an axis is no longer counted on its own window. Owed: "a rim a lattice reads, and that lattice, are counted on the turn: the axis's division is the ceiling of the turn over the finest step asked, and a rim's pieces are those of that division inside its arc." Its remark that two builds differing by a rounding may differ by one piece now applies where an end falls a rounding either side of a division point.
> - *The same bullet's reason for `MAX_ANGULAR_TURNS` sitting off the round fractions* (a quarter, half and whole turn are the windows bodies have). For these rims the window is always the whole turn, so the reason no longer has them as a reader. It still holds for every other angular window. One clause, or nothing; the unit should say which windows still read it.
> - *"Rim chords use the face's grid step"*, first paragraph: "each boundary chord's image … spans at most one lattice step", certified per dyadic piece, "never more chords in all than its roots at one count each". For a coordinate-line rim the pieces are the division's, and the count can exceed what that edge alone would take (the run's largest). Owed: a clause that such a rim takes its axis's division, which still spans at most one lattice step by construction.
> - *"The lattice keeps clear of the boundary"*, first paragraph: "per chart axis … of its own step each way". Unchanged in words; "its own step" is now the division's on that axis. Second paragraph: struck or kept by item 5 of round 9.
> - *"No safety factor"* and *"Make the mesh as coarse as possible without extra work"*: no words change, but a face in a run is refined to the run's finest count, past its own need. That is the case the opening paragraph allows ("refines slightly past it"); the PR body should cite it and give the number.
> - Outside the bullet list: the paragraph on `sizing::PIECES_PER_TURN` ("a whole turn is at least N pieces however its edges divide it") becomes exact for these rims: a whole turn is the division's count.
>
> ## For Ev
> Not ready. It waits on: (1) a note on whether the chord schedule can take one division per axis; (2) the run of that division with the removal off, as signed and widened, over the controls, the test set and the pole map; (3) from that run, whether any face still needs the removal, and how much finer meshes get. The text in 1 above, the definition of a rim both designers signed, and the question in 5 are what will go in.
>
> ## For the orchestrator
> - If the other designer signs the two changes in 1, there is one sentence.
> - Open between us after this, as I read it: nothing on the means or the order; possibly the list in 2 (PR body or README), and whether R4 blocks when the arm meshes the regressed cells.
> - For the arm: "largest count any rim or lattice asks" needs the lattice's own count on that axis logged beside each rim's, so a face whose lattice asked more than its rims is visible.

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
