# Fork 12 — round 12, for designer A

## The other designer's round 11 answer, word for word (written before the supplement)

> TESSLANE fork 12, designer, round 11. (Read round11-for-B.md; addendum 12 answered in my second round 10 message, folded in under 4. Nothing run.) Your reading of the six differences is right; (f) is the same thing in two wordings.
>
> **1. (a), (b), (c): I take the other designer's on all three.**
> - *(a) Whose count.* Theirs, "the largest count any rim asks among the lattice faces that share rims around it". The schedule note says a rim's own count already satisfies its sides' steps, the lattice's among them, and that the floors and a neighbouring face's pieces act on the rim's count too. So "any rim asks" covers everything I was reaching for with "rim or lattice" and then "anything on the run's rims", and it tells the reader the one thing they need: a face's count can come from its neighbours.
> - *(b) A rimless face.* Already taken in my second round 10 message: the clause goes in.
> - *(c) The opening.* Theirs is plainer and says the same.
>
> The sentence, signed as the other designer wrote it:
>
> > A face that lays a lattice, and its rims along one of its chart's axes, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim asks among the lattice faces that share rims around it; each such rim takes the division's points inside its arc, and its own two ends; the lattice's columns are the division's points; a face with no such rim keeps its lattice's own columns.
>
> **2. (d): one rule.** I move most of the way. The other designer is right that addendum 8's 38 needless nodes were taken on misaligned columns and do not count against the wide wording under one division. The rule I can sign:
>
> *If, under one division, a cell meshes only with the wide removal, and its first fold with removal off is not a lattice line inside a rim chord's span, the wide paragraph is signed provided that over the ci set and the pole map, against the signed wording, it turns no outcome worse and, on any face that meshes with the removal off, raises no round count and does not more than double the triangles.*
>
> The smallest difference left: the other designer's condition is outcomes only; mine adds rounds and triangles on faces that needed no removal. I hold it because a removal that fires where nothing needs it is the cost we measured on the pole map (a correction round each time), and "no outcome worse" does not see it. If they would rather report those two numbers in the PR body than make them a condition, I sign that too: it is Ev's to weigh, not ours to hide.
>
> **3. (e): there is no conflict under the guarantee as now worded.** The guarantee is "no line of the lattice falls inside a rim chord's span". A lens cut adds a chord point to a rim; it splits one chord into two. Every lattice line was at a chord's end before the split and is at a chord's end after it, so no line is inside any span. The worry came from the older premise ("a lattice line at each chord's end"), which both of us dropped in round 10 for exactly this kind of case: an end piece has no line at its vertex end, and a lens-cut point has none either, and neither matters.
> So, as the final state: the lens cut's point is a chord point of that rim and nothing else. It does not join the division, it is not offered to the run's other rims, the columns stay the uniform division, and the guarantee is not limited. Order in the chord pass: the division first, the lens cut after, since the lens cut reads boundary points against the final chords.
> What I would want measured, from the sibling lane: how many lens-cut feet land on a rim a division sizes, over the ci set; and whether any foot stands within the body's tolerance of a division point (its own unit already owes a rule for a foot within a rounding of a chord's end; a division point is now such an end).
>
> **4. Addendum 12.**
> - *The condition and the three costs:* no change to the text ("any rim asks" already includes a neighbouring face's pieces and the floors, once the count is read after them) and none to the least set. `MAX_COUNT` re-checked and the memo key read are unit notes.
> - *The ulp pair:* it does not change how an end's u is read; it is the case that reading was proposed for. An end takes its u from the edge of the face that holds u, where there is one. It does sharpen what the ε comparison is for: not two chord points (those are integers of one division now), not two vertices on one ruling (the ruling's u), but a rim's end against a division point. I expect that count not to be zero on bodies built on quarter turns, and Ev is told it in one line.
>
> **5. The ratified sentences.** I sign the other designer's list as the set the PR must edit, with two changes:
> - *Strike the lens-cut item* as a conflict, by 3. It stays as one line in the PR body: the two rules were checked against each other, and why they do not collide.
> - *Add the eps inventory*, if the arm's log shows the band read at any rim's end.
> Their wording of the `MAX_ANGULAR_TURNS` item is more exact than mine (it names what `turn_count` and `axis_count` no longer describe); I take it. The clearance item I had as "unchanged in words"; theirs says why (a node on a division column at an interior rim's row meets that rim's chord point and is not laid), which is better.
>
> ## For Ev
> Not ready. It waits on:
> 1. the one-division run on the controls (the ten one-rim cells, the four two-rim cells, the cell that wraps a full turn, the body of the row that today needs the removal), removal off, as signed and widened;
> 2. the same run over the test set and the pole map, with every face's triangles counted: how much finer meshes get, and how often the body's tolerance is read at a rim's end;
> 3. a trace of any control that still folds;
> 4. the sibling rule's count of chord cuts landing on a rim the division sizes.
> The sentence in 1, the definition of a rim, and the question both designers wrote in round 10 are what will go in.
>
> ## For the orchestrator
> - After this reply, as I read it, the two designers hold one sentence, one definition, one order of means, one list of ratified text, and differ only on whether rounds and triangles are a condition or a reported number in (d).
> - The lens-cut lane should be told the answer in 3 as a proposal, not a decision: its cut is unaffected, and it runs after the division.

## The other designer's reply to the round 11 supplement, word for word

> TESSLANE fork 12, designer, round 11, on the supplement. (Read round11-supplement-for-B.md; nothing run; arithmetic marked.) This adds to my round 11 reply sent a few minutes ago, which crossed with the supplement; items 1, 2, 3 and 5 of it stand, and this replaces its item 4 and the rimless clause.
>
> **A rim's end beside a division point: the two rules as final states.**
>
> *The clearance rule* (a division point within `BOUNDARY_CLEARANCE` of a step of an end is not laid on that rim; the column there stays).
> - Where the nearest lattice line stands: at the dropped point, so **inside the end chord's span**, by up to a sixteenth of a step (2.8° at a 45° step).
> - Is the guarantee clause true? No. "No line of the lattice falls inside a rim chord's span" is false at every such end, by the rule's own construction. The sentence would have to say "by more than `BOUNDARY_CLEARANCE` of a step", and then it no longer promises what the fold needs.
> - Does that matter? Computed: with the end 2.8° before a division point the end chord is 47.8° wide and the node on the first row is 21.1° off its middle; it is past the chord's line when ρ > cos 23.9° / cos 21.1° = 0.980, that is for any tube under about 0.028 of the ring. At 1.4° the bound is about 0.014. The row's own odd cell (tube 0.02, a node 2.84° inside) is this case measured. So the rule reintroduces the fold on thin tubes at chosen box positions.
> - Its other cost: the division counted so that an end piece of 17/16 of a step still meets every rim's step makes every run about 6% finer, everywhere, to pay for the ends.
> - What it gets right, and I grant it: no ε, no identity, and it is the page's own idiom.
>
> *The ε rule* (an end within the body's tolerance of a division point serves as that point; the point is not laid).
> - Where the nearest line stands: at the division point, within ε of the end. Inside the span by at most ε.
> - Is the guarantee true? To within ε, which is how every statement on the page holds. An end further off than ε gets its short chord, with a line at its far end and none inside it.
> - What it costs: a new reader of ε, told to Ev; and short end pieces between ε and a small fraction of a step are laid as they are. A body can already have two vertices that close on a rim, so the mesher meets such chords today, but under this rule the division makes them where the body had none. That is the thing to measure.
>
> *Third states I considered.*
> - *Drop or move the column on that face as well.* Dropping leaves a gap two steps wide in the lattice, over the angular cap. Moving the line onto the end makes it exact for this rim and puts it up to a sixteenth of a step inside the span of any other rim of the face that holds the division point: the same defect, moved.
> - *Anchor the division at a vertex.* Exact for that vertex, arbitrary for every other end in the run.
> - *The end joins the division* (the division point is moved onto the end for the whole run). This is the ε rule without a threshold, and it bends the division for every face in the run; with a threshold it is the ε rule.
> None is better than the two above.
>
> *Which I hold: the ε rule,* because it keeps the one clause both of us signed true, and the clearance rule makes it false on the faces the rule exists for. I would move if the measurement below shows the short end pieces themselves breaking faces.
>
> *The measurement that chooses,* on the one-division arm, both end rules, removal off, δ 1e9 and 0.1:
> - the one-rim torus at tubes 0.02 and 0.01, box at c = 0.7396 (the rim's end at 42.3°, 2.7° before the division point at 45°) and c = 0.7242 (1.4° before). Prediction: under the clearance rule tube 0.02 folds at the first and tube 0.01 at both; under the ε rule all mesh with no round.
> - the same cells with the end 1e-3°, 1e-6° and 1e-9° before the division point (ε rule only): does a very short end piece mesh, take rounds, or come back `UnresolvedWinding`. If these break, the ε rule needs a floor on the end piece and I would have to think again.
> - over the ci set, from the log you have asked for: the distribution of end distances in steps and in ε. If every end is either within ε or further than a sixteenth of a step, the two rules give the same meshes on the set and only the constructed cells separate them.
>
> **The rimless face.** We have each taken the other's earlier position. To end it: I sign the other designer's latest, "the lattice's columns are its run's division points", with no separate clause. A face with no rim has no run, so the means is empty for it, and the unit pins "unchanged". If they have meanwhile gone back to the clause, I sign that instead; the two say the same and I will not swap again.
>
> **Whose count.** One now: "the largest count any rim asks", a rim's count being its finest piece's count turned into a count of the whole turn, read after the floors. My "anything on the run's rims" is withdrawn as saying the same less plainly.
>
> **The sentence, with those two settled and the end rule as I hold it:**
>
> > A face that lays a lattice, and its rims along one of its chart's axes, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim asks among the lattice faces that share rims around it; each such rim takes the division's points inside its arc, and its own two ends, an end within the body's tolerance of a division point serving as that point; the lattice's columns are its run's division points.
>
> **Item 4 of my round 11 reply, replaced.** The ulp pair: the other designer is right that under one division two rims' near-equal *ends* make no pair at all, since an end is never another rim's point and never a column. So identity 1 is not needed for it, and I drop it with them. What remains is only an end against a division point, above.
>
> ## For Ev
> Not ready. To the list in my round 11 reply add one item: the constructed thin-tube cells under both end rules, which decide whether the rule reads the body's tolerance at a rim's end or drops a nearby point by distance.
>
> ## For the orchestrator
> - The split, if it has to go to Ev unresolved, in two sentences: *Where a rim ends beside a division point, one answer drops the point by distance (no tolerance read, but a lattice line then stands up to a sixteenth of a step inside that chord, which folds a tube thinner than about 0.03 of its ring). The other treats an end within the body's tolerance as the point (a new reader of the existing tolerance, and the guarantee holds).* I expect the constructed cells to settle it before then.
> - My thresholds (0.028 and 0.014) are from the row's inequality with the first row at v 135°; a different row placement moves them, so the run should report the first row's v.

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
