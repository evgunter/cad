# Fork 12 — addendum 20: one text again, for yes or the fewest words (2026-12-14)

The part above the line is the same for both of you. Below it are the
other designer's two latest messages, word for word, `For Ev` included.

## Where you agree (no answer needed)

- The end-line rule and the strike are both designers' recommendation,
  subject to the ci set and pole map under the end-line rule. State (a)
  is withdrawn.
- (c) against (b) is decided by measurement, by one rule you both
  wrote: own-face end lines stand unless they fold a face across a
  shared rim where run-wide end lines do not. The lane is building the
  split-inner-equator torus, the mid-step cells at tubes 0.01 and
  0.005, and a meridian-rim neighbour.
- n is the turn over the finest STEP asked in the run: every lattice,
  and every side of every rim's edge, after the angular cap. The arm
  read lattices only; its triangle figures, the cones' "saving" and the
  moved cone pin are that defect and go nowhere.
- A floor is a count on its own rim and never a step for the run; the
  further points it asks are that rim's own and are treated as its ends
  are.

## The text, assembled from both of you, for yes or the fewest words

> The rims a face's lattice reads along one of its chart's axes, and
> that lattice, divide that axis as one: no line of the lattice falls
> inside a rim chord's span, and no end of a rim stands strictly
> between two neighbouring lines, where a triangle can be wound against
> the face. Today's means: the run's rims are divided once, at the
> finest step anything in its run asks, rims and lattices alike (a run
> being the lattice faces joined through shared rims), and every face
> of the run reads that one division in its own chart; each rim takes
> the division's points inside its arc, together with its own ends;
> ⟦on its own face a rim's end is a line of the lattice too, and that
> face's other rims along the axis take a chord point there | a rim's
> end is a line of the lattice on every face of its run, and every rim
> of the run takes a chord point there⟧; a rim that a floor holds to
> more chords than the division gives it takes them on its own arc, and
> they are lines as its ends are; points the fold read cannot tell
> apart are laid once, a rim's own end serving on that rim; and the
> lattice's lines across that axis are those points and those ends. A
> face with no such rim keeps its lattice's own columns.

Means beneath it, for the unit's docs and the PR body, where your two
replies differ and I have joined them:

> Which of several such points gives the one line: an end's coordinate
> on a face is the one the face's edge through it along the other axis
> holds, where there is one (a ruling, the seam), so two ends on one
> ruling are one value; where none joins them, the least coordinate
> among them. Both are comparisons of the body's own values and do not
> depend on the order faces or rims are visited.

(One of you gave "identity first, then the lesser key"; the other "the
least coordinate among them". I kept identity first and took the least
coordinate over the lesser key, since a coordinate is the body's and a
key is the store's. Say if that is wrong.)

## Asked

1. Yes as written, or the fewest words changed, for the text and for
   the means paragraph.
2. **The spindle-sheet face** (corrections 0 → 2, 400 → 604 triangles).
   One of you holds it back from Ev until traced, by a threshold fixed
   in round 7 (a rise of 2 on a face scopes that surface out); the
   other reads it as inside its bounds and waits only for the count's
   fix. The lane is asked: was its n set by a neighbour; does a
   division point land near the axis vertex; is it one of the 60; is
   its rim a real circle; did the face keep or lose columns near the
   singular point. Say what result scopes spindle sheets out of the
   sentence, and what the sentence would then say, so the rule is fixed
   before the trace is read.
3. Your `For Ev`: after reading the other's, say whether the two can go
   to Ev as they stand (each verbatim, labelled A and B), or name the
   lines of yours you now change. Do not rewrite it whole.

---

## The other designer on addendum 18, word for word

TESSLANE fork 12, designer, on addendum-18.md. (Nothing run; arithmetic marked.)

**1. The text: yes to the principle with one word; on the means I hold (b) over (c) until one cell is run.**
- *Principle.* "no end of a rim stands between two of the lattice's lines" needs "strictly between two neighbouring lines", or every end is between some two. Otherwise yes.
- *Means.* (c) lays the end's line on the rim's own face and gives that face's other rims a chord point there. Those other rims are shared. On the face across one of them, that chord point is a boundary point with no line through it: the same thing the fold was made of, moved one face over. What (c) leaves possible and (b) does not is in 2. Under (b) the statement becomes the plain one: on every face of the run, the rims' chord points and the lattice's lines are the same points (the division's and the run's rim ends). That is "divide that axis as one" with nothing left over, and it is the reading I would rather Ev sign. (c) is cheaper (182 triangles against 210) and I take it if the cell in 2 meshes under it.

**2. The face across the rim: safe by argument on one side, not on the other.**
- *Safe* where the shared rim is the neighbour's far side from the axis (a top or bottom circle of an inner half). A point p on that rim between two lines g and g′: its chords (g, p) and (p, g′) have lines only at their far ends, and the triangle from p down to the first row's edge has its apex farther from the axis than that edge's line, which is the correct side. This is round 12's argument and it holds.
- *Not safe* where the shared rim is the neighbour's near side: a rim on the inner equator. There the neighbour's first row is farther from the axis than the rim, and a rim point with no line, mid-step, against that row's edge is exactly the fold addendum 18 measured (N14, B9, B5), with an imported chord point in place of the arc's end.
- *The cell:* a torus whose inner half is two faces split along the inner equator (the lane has donut splits in `r2_mesh7_probes`), tube 0.05 and 0.02, less a brick that reaches only the upper face: x in (c, 2), y in (0.3·r, 2). The upper inner face then has the cut top circle and a y = const arc (a coordinate line, v about 162°), both with ends; under (c) their ends become lines on the upper face and the equator rim takes chord points there; the lower inner face shares the equator rim and gets no line. Tune c so one of those ends falls mid-step of the division (22.5° from a line at n = 8). Prediction: under (c) the **lower** inner face folds with removal off (two row-225° nodes or a node and a seam point, and the imported equator point); under (b) it meshes with no round. If (c) meshes it, my argument is wrong somewhere and (c) stands.

**3. Ends meeting as lines: it needs a word.** The end rule as worded decides a division point against an end. It says nothing of two ends. They now meet in the commonest body of all: on the one-rim torus the top and bottom circles end at the same coordinate to a rounding, and under either variant both ends are lines on the one face. The word, in the same idiom:
> points the fold read cannot tell apart are laid once: a rim's own end serves on that rim, and one line serves for all of them.
"Laid once" covers an end against a division point (the present clause, which it replaces), an end against another end as lines, and an end imported onto a rim beside that rim's own end or a division point. Ask the lane how the ten one-rim controls meshed under (c) and (b) with two such ends on one face: bitwise equal by symmetry, deduplicated by the arm, or two lines a rounding apart that happened to mesh. The third would be luck.

**4. The removal: strike is now the recommendation,** subject to the ci set and the pole map under the end-line variant. In every cell of this fork, folding or not, off, signed and wide give the same outcome; under the end-line rule every cell meshes with the removal off; the one place it still fires (sphere faces near a pole) meshes without it and pays a correction round with it. I can name no face that needs it. State (a) is refuted on tube 0.05 as well as 0.02.

**5. What the ci run must show, under the variant chosen by 2.**
- No face that meshes today refuses, fails a check or ends a round budget; rounds per face against baseline.
- "Meshes with the removal, refuses without": empty, over the ci set, the pole map and every cell of this fork.
- Triangles by surface kind and lane, before and after, at the corrected count; rim counts on the probe-corpus and issue896 bodies.
- Ends: how many lines and chord points were laid from ends; how many pairs of points fell within the fold read's allowance and were laid once; the shortest piece laid, and for each piece under a thousandth of a step its triangle's three corner dots.
- The sliver cells and the pipe's π/2 vertices under the "laid once" rule; each at two ε with δ fixed, bytes identical.
- `survives_seam_weld_no_bitwise_duplicate_positions` green, with the trace of what the duplicate was.
- Origin: 0 rims where two faces read the division differently; 0 runs where two routes to a face disagree, or each such run named.
- #678's body under the division.
- The sibling lane's count of lens-cut feet on divided rims, and whether any such foot is on a rim's near-axis side with no line (the case in 2, from another source).
*Sends it back:* any outcome worse; a cell that needs the removal; the cell in 2 folding under the variant in the text; two indistinguishable points laid twice anywhere; bytes differing between two ε; triangles up more than about a tenth overall or a face more than doubling; a run whose routes disagree on the ci set.

**6.**

## For Ev

**Decision asked: one sentence added to `[mesh.sizing]`, and one paragraph struck from it, the lattice-node removal you signed on PR 8761 on 2026-12-14.** Both designers recommend both (⟦likely | sure, by the run⟧).

**Terms.** A *rim* of a face is an edge of its boundary, of nonzero length, whose curve on the face's chart holds one coordinate fixed while the other runs along an axis of the chart (the circle at the top of a tube; a pole or apex is not one). The mesh draws a rim as straight *chords* between *chord points*. A face's *lattice* is the grid of points the mesher lays inside it; its *lines* cross the axis a rim runs along. A *fold* is a triangle wound against its face. A *run* is the faces that lay a lattice and are joined through shared rims. The *fold read* is the test that decides a triangle's winding; it cannot tell two points apart when they are closer than the rounding of their coordinates. The *removal* is PR 8761's rule: a lattice node that a fold joins to two boundary points is taken out and the face meshed again.

**What was found.** Built as signed, the removal meshes two of the eight thin-torus cells it was written for. The cause is upstream of any fold: a face's rims and its lattice each divide the same axis on their own. Two things then go wrong on a thin tube, and they are mirror images. A lattice line falls inside a rim chord's span, and the node on it is past the chord. Or a rim ends between two lattice lines, and the end is past the edge joining the nodes either side. Either way the triangle is a fold, no added point cures it, and taking nodes out (signed or widened) was measured not to: ⟦cells⟧.

**Change 1. Add to "Rim chords use the face's grid step", after its first paragraph:**

> The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, and no end of a rim stands strictly between two neighbouring lines, where a triangle can be wound against the face. Today's means: the run's rims are divided once, at the finest step anything in its run asks, rims and lattices alike (a run being the lattice faces joined through shared rims), and every face of the run reads that one division in its own chart; each rim takes the division's points inside its arc, together with its own ends; ⟦a rim's end is a line of the lattice on every face of its run, and every rim of the run takes a chord point there | on its own face a rim's end is a line of the lattice too, and that face's other rims along the axis take a chord point there⟧; points the fold read cannot tell apart are laid once, a rim's own end serving on that rim; and the lattice's lines across that axis are those points and those ends. A face with no such rim keeps its lattice's own columns.

Measured on a probe of this rule (not the final code):
- the tracker row's refusing cells (a thin torus less a box, ten box positions, three thicknesses): all mesh with no fold or correction round;
- a torus whose two rims are cut differently, at three thicknesses down to a fiftieth of the ring, including placements chosen to fold: refuses today and under the removal in every wording; meshes under this rule with no round;
- ⟦a torus split along its inner equator, cut on one side only: which bracket above it needs⟧;
- over the mesh crate's test set and the sphere pole map: ⟦outcomes changed, expected none⟧; ⟦rounds⟧.

**What it costs.**
- *Finer meshes.* A run is divided at its finest step and its rims' ends add lines: ⟦triangles before and after over the test set; the largest single face⟧. `[mesh.sizing]` allows refining past need where exactness is more code.
- *It is wider than the need.* The fold needs a thin face whose normal leans along the axis; the rule binds every rim, because telling them apart is more code than one division.
- *No tolerance is read.* Where two points are closer than the fold read can resolve they are laid once (⟦how often⟧). The mesh stays a function of the body and δ alone, as the design requires ⟦checked at two ε, bytes identical⟧.
- *One case is not claimed:* a ring of faces that closes on itself with a twist cannot share one division. ⟦None on the test set.⟧ It is counted and left to a tracker row.

**Change 2. Strike the removal** (the second paragraph of "The lattice keeps clear of the boundary", and its code). You approved it a few hours before this was written. Plainly: nothing measured needs it, and it does not cure what it was written for.
- On every cell of this work, with the removal off, as signed, and widened to every lattice node of a fold, the outcome is the same; the cells that fold, fold under all three.
- With Change 1 in, the list "meshes with the removal, refuses without" is ⟦empty⟧ over the test set, the pole map and those cells.
- On the sphere pole map it fires on 30 face meshings; all mesh the same without it (39 cells mesh, 9 refuse, the same cells), and each of the 30 pays a correction round for it.
After the strike every fold keeps the cure it had before PR 8761: a point at its centre, and a typed refusal when the rounds end.

**Other ratified text edited in the same PR**, each to say that a rim in a run is counted on its run's division: "A count is the ceiling of a window over a step"; the first paragraph of "Rim chords use the face's grid step"; the `MAX_ANGULAR_TURNS` paragraph. PR 8761's other addition, the chord cut on plane, cylinder and cone faces, is untouched and runs after the division ⟦its cuts landing on a divided rim⟧.

**What this revisits.** Fork 11 recorded "one chord count for both rims" as not chosen. This is that idea as one division for the run.

**Left as tracker rows:** the 9 pole-map cells that refuse today and still do; two box positions where the boolean panics; test rows that print a mesh's hash and pin nothing.

**Confidence.** The cause, both halves: sure (each predicted from the inequality before it was measured). Change 1 cures the row: ⟦sure, by the run⟧. No cost in outcomes elsewhere: ⟦by the run⟧. Strike: ⟦likely | sure⟧. Both reversible. The text changed is agent-written and was approved by you on PR 8761 ("this plan sounds good").


---

## The other designer on addendum 19, word for word

TESSLANE fork 12, designer, second message on addendum 18, covering addendum-19.md. (Nothing run.)

**1. Two ends the fold read cannot tell apart: the present wording does not cover it; the word I gave in my addendum-18 reply does.** "A division point that the fold read cannot tell from a rim's end is not laid" speaks only of a division point. The pipe's π/2 pair is two ends, and under an end-line rule one is a line and the other's coordinate arrives as a chord point an ulp away: the red the lane now reports is that case, and I expected it (my reply's item 3). The replacement clause:
> points the fold read cannot tell apart are laid once: a rim's own end serves on that rim, and one line serves for all of them.

*Which serves, without visit order.* Three separate things, each decided by the geometry alone:
- *On a rim that owns one of the points as its end:* its own end. It is a vertex of the body and cannot be moved or dropped.
- *On a rim that owns none of them* (it would take a chord point there): one point, at the least coordinate among them along the axis.
- *The lattice line:* one line, at that same least coordinate.
"Least coordinate" is a comparison of values, the same whichever face or rim is visited first. The rims that keep their own end then stand at most the fold read's allowance from the line, which is the resolution the guarantee already holds to. Today's means should say "least"; the sentence need not.

**2. What a rim asks when a floor set its count.**
- *A rim asks a step,* and the step is the finest its edge's sides ask: every face on that edge, whether it lays a lattice or not (a planar cap asks its own chord step of the circle), each after the angular cap. The run's count is the turn over the finest such step among its rims and its lattices, ceiling. The lane's arm read lattices only; the 60 rims with fewer chords than their sizing asked are rims whose edge has a side asking a finer step than any lattice in the run. That is the arm short of the text, as you say, and those rims are under-chorded until it is fixed.
- *A floor is not a step and must never be turned into one.* The two floors exist so that a short loop or an edge whose ends coincide has enough chords to bound an area. That is a need of that rim's polygon, not a statement about how finely the axis must be divided. So a floor stands under one division **as a count on that rim alone**: where the division gives the rim fewer chords than its floor, the rim takes the extra points it needs within its own arc, and they are that rim's own points, treated exactly as its ends are under the end-line rule (so no chord point of a rim is without a line where the rule requires one). The run's count does not move.
- On a rim that is a whole turn the floors are already met by any division of eight or more. They bite only on short arcs, which is precisely where converting them to a step would inflate the run.
- *Text:* no change to the sentence ("the finest step anything in its run asks" is right once "asks" means a step). One clause in today's means: "a floor on a rim's count is met on that rim alone, by points of its own". And the unit's docs list what asks a step: each side of each rim's edge, and each lattice.

**3. The rounds and the triangles.**
- *Nothing in this run's triangle figures goes to Ev yet.* Cones laying fewer triangles, and the new `issue685` count pin moving, are the 60 under-chorded rims: a mesh coarser than its own sizing asks is a defect of this arm, not a saving. The figures are to be re-read once the count includes the rims' sides.
- *The two meshings whose rounds rise* (the tilted cylinder, corrections 0 → 1; the spindle-sheet face, 0 → 2 and 400 → 604 triangles, ratio 1.51). Both are inside the bounds I fixed in round 7 (no face up by more than 2 rounds, none more than doubling), so neither sends anything back on its own. But I would not write them into `For Ev` as a cost until the count is fixed, for the same reason: if either face is one of the 60, its extra rounds are the correction repairing a rim that was chorded too coarsely, and they will go. If they remain after the fix, they are one line under "what it costs": "two faces on the test set need one or two more correction rounds; the largest grows by half".
- *The spindle face* I would like one line on from the lane regardless: a spindle sheet has singular points on its axis, and the rim definition excludes a side collapsed to one. Is the rim the division sized there a real circle, and did the face keep or lose columns near the singular point?

**What this changes in my addendum-18 reply.** Nothing in the recommendation. In the `For Ev` sentence, the clause "points the fold read cannot tell apart are laid once, a rim's own end serving on that rim" stays as I wrote it, and today's means gains the two lines above (least coordinate; a floor met on its rim alone). To the list of results that send it back, add: any rim left with fewer chords than its own sides ask.

