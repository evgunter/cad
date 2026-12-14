TESSLANE fork 12, designer, round 11. (Read round11-for-B.md; addendum 12 answered in my second round 10 message, folded in under 4. Nothing run.) Your reading of the six differences is right; (f) is the same thing in two wordings.

**1. (a), (b), (c): I take the other designer's on all three.**
- *(a) Whose count.* Theirs, "the largest count any rim asks among the lattice faces that share rims around it". The schedule note says a rim's own count already satisfies its sides' steps, the lattice's among them, and that the floors and a neighbouring face's pieces act on the rim's count too. So "any rim asks" covers everything I was reaching for with "rim or lattice" and then "anything on the run's rims", and it tells the reader the one thing they need: a face's count can come from its neighbours.
- *(b) A rimless face.* Already taken in my second round 10 message: the clause goes in.
- *(c) The opening.* Theirs is plainer and says the same.

The sentence, signed as the other designer wrote it:

> A face that lays a lattice, and its rims along one of its chart's axes, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count any rim asks among the lattice faces that share rims around it; each such rim takes the division's points inside its arc, and its own two ends; the lattice's columns are the division's points; a face with no such rim keeps its lattice's own columns.

**2. (d): one rule.** I move most of the way. The other designer is right that addendum 8's 38 needless nodes were taken on misaligned columns and do not count against the wide wording under one division. The rule I can sign:

*If, under one division, a cell meshes only with the wide removal, and its first fold with removal off is not a lattice line inside a rim chord's span, the wide paragraph is signed provided that over the ci set and the pole map, against the signed wording, it turns no outcome worse and, on any face that meshes with the removal off, raises no round count and does not more than double the triangles.*

The smallest difference left: the other designer's condition is outcomes only; mine adds rounds and triangles on faces that needed no removal. I hold it because a removal that fires where nothing needs it is the cost we measured on the pole map (a correction round each time), and "no outcome worse" does not see it. If they would rather report those two numbers in the PR body than make them a condition, I sign that too: it is Ev's to weigh, not ours to hide.

**3. (e): there is no conflict under the guarantee as now worded.** The guarantee is "no line of the lattice falls inside a rim chord's span". A lens cut adds a chord point to a rim; it splits one chord into two. Every lattice line was at a chord's end before the split and is at a chord's end after it, so no line is inside any span. The worry came from the older premise ("a lattice line at each chord's end"), which both of us dropped in round 10 for exactly this kind of case: an end piece has no line at its vertex end, and a lens-cut point has none either, and neither matters.
So, as the final state: the lens cut's point is a chord point of that rim and nothing else. It does not join the division, it is not offered to the run's other rims, the columns stay the uniform division, and the guarantee is not limited. Order in the chord pass: the division first, the lens cut after, since the lens cut reads boundary points against the final chords.
What I would want measured, from the sibling lane: how many lens-cut feet land on a rim a division sizes, over the ci set; and whether any foot stands within the body's tolerance of a division point (its own unit already owes a rule for a foot within a rounding of a chord's end; a division point is now such an end).

**4. Addendum 12.**
- *The condition and the three costs:* no change to the text ("any rim asks" already includes a neighbouring face's pieces and the floors, once the count is read after them) and none to the least set. `MAX_COUNT` re-checked and the memo key read are unit notes.
- *The ulp pair:* it does not change how an end's u is read; it is the case that reading was proposed for. An end takes its u from the edge of the face that holds u, where there is one. It does sharpen what the ε comparison is for: not two chord points (those are integers of one division now), not two vertices on one ruling (the ruling's u), but a rim's end against a division point. I expect that count not to be zero on bodies built on quarter turns, and Ev is told it in one line.

**5. The ratified sentences.** I sign the other designer's list as the set the PR must edit, with two changes:
- *Strike the lens-cut item* as a conflict, by 3. It stays as one line in the PR body: the two rules were checked against each other, and why they do not collide.
- *Add the eps inventory*, if the arm's log shows the band read at any rim's end.
Their wording of the `MAX_ANGULAR_TURNS` item is more exact than mine (it names what `turn_count` and `axis_count` no longer describe); I take it. The clearance item I had as "unchanged in words"; theirs says why (a node on a division column at an interior rim's row meets that rim's chord point and is not laid), which is better.

## For Ev
Not ready. It waits on:
1. the one-division run on the controls (the ten one-rim cells, the four two-rim cells, the cell that wraps a full turn, the body of the row that today needs the removal), removal off, as signed and widened;
2. the same run over the test set and the pole map, with every face's triangles counted: how much finer meshes get, and how often the body's tolerance is read at a rim's end;
3. a trace of any control that still folds;
4. the sibling rule's count of chord cuts landing on a rim the division sizes.
The sentence in 1, the definition of a rim, and the question both designers wrote in round 10 are what will go in.

## For the orchestrator
- After this reply, as I read it, the two designers hold one sentence, one definition, one order of means, one list of ratified text, and differ only on whether rounds and triangles are a condition or a reported number in (d).
- The lens-cut lane should be told the answer in 3 as a proposal, not a decision: its cut is unaffected, and it runs after the division.
