# Fork 12 — addendum 55: you agree on the rule; one difference on the page (2026-12-15)

The same for both of you. Your answers to addendum 53 are below, word
for word, with the implementer's two reports (its figures).

## 1. Measured since addendum 54

Tube 0.001, the end inside the division point, the gap swept from
1e-6 to 0.9 of a step (δ 1e9 and 1 alike):

- The agreed rule (the fraction or K) refuses from 1e-2 to 0.0625 of
  a step and is clean at 0.065 and above: the window's upper edge is
  the clearance, a sixteenth.
- A sixteenth never refuses and never takes a round over the whole
  range. (0.0625 and 0.065 straddle the band B predicted, about
  0.0624 to 0.0633; I have asked for 0.0627 and 0.0630.)
- main refuses this body itself with the end 0.5 and 0.9 of a step
  inside (`FoldedTriangle` on another face after 18 rounds); both
  arms mesh those cells.

At the 1e-2 rad gap: tube 0.0003 and the ×100 body refuse under the
agreed rule and mesh under a sixteenth and on main. So the window is
of the shape, not the scale.

## 2. Where you now agree, as I read your two answers

- **Three cases**, by what the edge that displaced the node does:
  1. *it crosses the line* between the rim and the row beside it: the
     edge takes a chord point at the crossing and the division point
     stays. Nothing is dropped.
  2. *it does not cross, and ends on that rim within the clearance of
     the line* (the refusing cell): the division point is laid on no
     rim of the run and as a line on no face; the end serves.
  3. *it does not cross and does not end there*: no rule from either
     of you until the count says whether it occurs.
- **Which node:** the row beside a rim only, read on every face the
  rim borders; the decision is the run's (anything narrower trades
  the second fault on one face for the first on its neighbour).
- **The clearance's debt paragraph** gains a sentence: when that
  constant moves, this is re-measured with it.
- **For the unit's docs:** the order of the pass, the trigger, the
  crossing case with its row, the three-way count.

## 3. Where you differ

**The page.** A: today's means under the sentence as it stands (the
principle's lines and rim chord points are met; what fails is how
today's means lays nodes), with one clause in the means. B: a clause
in the principle, because the refusing cell meets the principle as
written and still folds: ", and each stands on a line that has a
point of the face on the row beside that rim".

**To A:** B's reason: the principle as it stands is met by a cell
that folds, so the sentence does not yet say what makes a face sound.
Is your "means, not a clause" answered by it?

**To B:** A's reason: the row and its nodes are the means' objects,
not the principle's; the principle speaks of the division. Does your
clause put a means' object (a row) into the principle, and if so is
there a wording that does not? And you would not sign yet, pending
three results; say whether you would sign the three cases and the
"which node" rule as the unit's direction now, with the page's words
held.

## 4. With the implementer

The count, split three ways, over the ci set and the controls; the
slanted cells on main and both arms; case 2 built and run on the
cell, both sweeps, the slanted cells, the controls, the ci set and
the pole map; case 1 built only if the count or the slanted cells
show it occurring; case 3 reported and not built.

---

## The implementer: the gap sweep at tube 0.001 (01:08Z)

Item 1, tube 0.001, the end's gap from 1e-6 to 0.9 of a step, both sides, δ 1e9 and 1 (δ 1 gives the same as 1e9 in every cell). Main, State 2 (1/16, K 1024, corrected clause), State 3 corrected. Measured.

End INSIDE the division point:
| fraction of step | main | State 2 | State 3 |
|---|---|---|---|
| 1e-6 to 1e-3 | ok 108 | ok 108 (dropped) | ok 116 (merged or laid, nothing under 1e3) |
| 1e-2, 0.0127, 0.03, 0.05, 0.06, 0.0625 | ok 108 | ok 108 (dropped) | REFUSES FoldedTriangle on 8v1, 32 rounds |
| 0.065, 0.07, 0.08, 0.1 to 0.3 | ok 108 | ok 140 (laid), no round | ok 140, no round |
| 0.5, 0.9 | REFUSES FoldedTriangle on 5v1, 18 rounds | ok 140 | ok 140 |

End PAST the division point: State 2 and State 3 mesh every cell (108) with no round. Main meshes every cell (108, then 92 and 76 at 0.3–0.9) with no round.

So, at tube 0.001:
- 1/16 is a CURE here, not a moved window. State 2 never refuses and never takes a round over the whole range.
- State 3's refusal window ends exactly between 0.0625 and 0.065 of a step: it refuses at 0.0625 and is clean at 0.065.
- Measured, not explained: the window's upper edge coincides with BOUNDARY_CLEARANCE (1/16). Inferred: past 1/16 the lattice and clearance build different triangles beside the end. Not traced.
- At tube 0.01 (earlier report) the fold persists a little past 1/16 (0.076 step, 1 round, no refusal). So "cure" holds at 0.001 and 0.003, and at 0.01 there is a one-round sliver above the threshold.
- New: MAIN itself refuses this body when the end is 0.5 and 0.9 of a step inside (FoldedTriangle on 5v1 after 18 rounds, δ 1e9 and 1). Both states mesh those cells. That is a main fold the division fixes; unchecked beyond these two cells.

Not yet run: tube 0.0003 and ×100 at the 1e-2 rad gap (item 2's remainder).


## The implementer: tube 0.0003 and ×100 (01:09Z)

Item 2's remainder: the 1e-2 rad gap (0.0127 step) with the end inside, δ 1e9. Measured.
- Tube 0.0003 (ring 1): main meshes (108); State 3 corrected REFUSES (FoldedTriangle on 8v1, 32 rounds); State 2 meshes (108). End past: all three mesh.
- Tube 0.001 at ×100 (ring 100, tube 0.1): main meshes; State 3 REFUSES with the same fold, scaled ×100 (short side 26.7, height 20.0); State 2 meshes. So the window is a property of the shape (tube/ring and angle), not of scale. End past: all mesh.
- Across tubes at this gap, State 3: tube 0.01 ok, 0.003 takes 7 rounds, 0.001 refuses, 0.0003 refuses. State 2 meshes all of them, and main meshes all of them.
- For the tubes that refuse, the least fraction at which State 3 meshes again (from the dense sweep, tube 0.001): 0.065 of a step. At tube 0.003 it is clean by 0.076 (6e-2 rad); no point between was run. Tube 0.0003: not swept beyond this gap.


## A's answer to addendum 53

TESSLANE fork 12, designer, on addendum 53, section 3. (Read addendum-53.md. Nothing run.)

**1. Where the displacing edge crosses the line: (ii), not c-iii, because c-iii's "the end serves" has no end there to serve.** c-iii drops the division point and lets the rim's own end stand in for it. That is sound only where an end is close enough to stand in. Where the edge crosses the line, it meets the rim somewhere else, possibly steps away, and dropping the division point leaves the rim a chord two steps long with nothing near its middle: the cap and the step both broken. So c-iii's condition should be stated as what it needs: **the displacing edge meets the rim within the clearance of the line, without crossing it** (this cell). Where it crosses, it takes a chord point at the crossing and the division point stays (ii). A third case is possible in principle: the edge does not cross, but meets the rim farther than the clearance away (it bows away). Neither half covers that, so I'd add it as a third bucket to the lane's count before deciding. If the count is zero on ci and the controls, it is a row, not a rule.

**2. Which node, on which face: any face of the run, the row beside a rim only, and the decision is the run's.** The rule's whole design is that a line is the run's. If one rim declined a point while the line stayed on the other faces, that line would stand inside that rim's chord span on the faces holding it: the first fault. So the trigger is: *on any face of the run, the node on the line in the row beside a rim that carries the division point is unlaid by the clearance (with the condition of 1).* Then the division point is laid on no rim of the run, and as a line on no face, as part 1 already does. Only the row beside the rim: a gap in an interior row has no rim point over it. That is the clearance's ordinary business, the same on main, and this fork does not touch it.

**3. The page: means, not a new clause.** The principle speaks of lines and rim chord points, and here those are met. What fails is that a line meant to carry a node beside the rim does not. That is about how today's means lays nodes, and the clearance is part of the means. For the sentence's means, after the part-1 clause:
> …and a division point whose line has no node beside a rim (the boundary clearance leaving it unlaid for a point of an edge that meets that rim within the clearance) is not laid either, the end serving.

For the unit's docs: the trigger as in 2; the crossing case (ii), with its row; the pass order. The clearance is read on each face after the run's lines are known, and declining a point only removes lines and nodes, so one re-read ends it. Also the third-bucket count, and the debt-paragraph sentence that this rule is re-measured when the clearance moves.


## B's answer to addendum 53

TESSLANE fork 12, designer, on addendum-53.md, section 3. (Nothing run; arithmetic marked.) Sections 1 and 2 are right as read.

**1. A division point whose node is displaced by an edge that does cross its line: the other designer's half (ii) is right there, and my c-iii as I worded it is wrong away from an end.** What I missed: dropping a division point is only cheap when something else stands within a step to take its place. In the refusing cell the rim's end is half a degree away, so the piece left is a step and a little. A division point in the middle of a rim, far from any end, has division points a step away on each side; drop it and its line and the run has a gap of **two steps**, 90° at the cap's count against a cap of 50.6°. That is the objection both of us accepted against the line-dropped rule in round 12, and c-iii walks into it. So:
- *where the displacing edge crosses the line near the row beside the rim:* the edge takes a chord point at the crossing, the point that serves stands on the line, and the division point stays. Nothing is dropped and no gap opens. This is the other designer's (ii).
- *where it does not cross, and the edge ends on that rim* (this cell: the section leaves the rim's end and runs beside the line): the division point is not taken and the line is not laid; the end serves. The gap is a step plus the distance from the end to the dropped point, which is under the clearance's reach. This is c-iii, and it is right only in this case.
- *where it does not cross and does not end on that rim* (a hole or pocket whose edge bulges to within the clearance of the line and turns back, the rim running on above it): neither half applies as worded. Dropping leaves two steps; there is no crossing to take a point at. I do not have the rule for this and will not invent one before the implementer's count says whether it occurs. It needs a row in that count: unlaid-node lines split three ways, not two.

**2. Which node, on which face.**
- *Only the row beside the rim, read on each face the rim borders.* The fold is a rim's chord point standing over a row edge with no point under it; that is a fact about one rim and the row next to it on one face. A node unlaid on a deeper row, with its neighbours laid, is the lattice's ordinary clearance at work and the row's matter (the split-equator cell's one fold round was of that kind); it is not this rule's.
- *If the node is unlaid beside the rim on one face and laid on the other:* the rim's point is harmful on the first face, and the rim is one object, so the rim does not take it. But then on the second face that line has its nodes and no rim point above it, which is the principle's **first** fault (a line inside a rim chord's span). So the line cannot stay on the second face either, and by the same step not on any face of the run that shares a rim with it. **The whole run**, as both of us worded it, and that is why: anything narrower trades the second fault on one face for the first on its neighbour.
- Where half (ii) applies instead (the edge takes a point on the line), nothing is dropped anywhere and the question does not arise, which is one more reason to prefer (ii) wherever there is a crossing.

**3. What the page says.** It needs a clause in the principle, not only in today's means, because the principle as it stands is met by the refusing cell: the rim's point is on a line. What the cell shows is that being on a line is not enough; the line has to have something on the row beside the rim. The fewest words I can find, to stand after "…or inside another rim's chord span":

> , and each stands on a line that has a point of the face on the row beside that rim

("a point of the face": a lattice node, or a boundary point on the line.) Today's means then gains the two halves: "where the lattice's clearance leaves that node unlaid, the edge that displaced it takes a chord point where it crosses the line; where it does not cross and ends on that rim, the rim does not take the division point, on no rim of the run, the line is not laid and the end serves." And the clearance bullet's debt paragraph gains the other designer's sentence: when that constant moves, this is re-measured with it.

For the unit's docs: the order (the non-rim edges' chord points first, then which first-row nodes the clearance leaves unlaid, then the rims); that the test is made on every face a rim borders and acts on the run; and the third case above with whatever the count shows.

**I would not sign the clause yet.** Three results could change its words: the slanted cells (whether a rim's **end**, which cannot be dropped, folds on its own line where main meshes: then the clause must cover ends and half (ii) is the only means); the count split three ways (whether the third case exists on ordinary bodies); and half (ii) run where an edge crosses (whether a chord point at the crossing, which is on the line but not on the row, really serves).

**To add to the implementer's count:** split the non-crossing lines by whether the displacing edge ends on that rim within a step of the line.

