# Fork 12 — addendum 21: three places to close, and the lane's latest (2026-12-14)

The part above the line is the same for both of you. Below it is the
other designer's reply to addendum 20, word for word.

## Where addendum 20 landed

- **The text: both of you said yes as written.** It stands; its one
  bracket is the lane's cell to fill.
- **`For Ev`: both of you said send one, not two**, and both named the
  same base (designer B's), with edits. See 3.

## 1. The means paragraph: one of you adds five words

> …where none joins them, the least coordinate among them **(on a rim,
> in its edge's parameter)**.

Its reason: on a rim shared by two faces whose charts run in opposite
directions, "least" read in each face's chart picks different points.
The other's caution, for the unit and not the text: the "edge through
it along the other axis" must be an edge of that face; where two faces
of a run read an end from different rulings, each reads its own, and
the fold read's resolution covers the difference.

**Answer: yes with the five words, or the fewest words changed.**

## 2. The spindle-sheet face: your two rules crossed, so here is one

Each of you took the other's bound, and your case lists differ. One
list, assembled from both; fixed before the trace is read:

a. **Re-run first**, with the count taken from every side of every
   rim's edge and floors met on their own rims. If the face's rounds
   then do not rise, it was the arm's defect and nothing is said.
b. **The rise stays, and the trace shows the rim definition was not
   applied as written** (a division point or an end line taken from a
   side that is collapsed at the axis vertex, or nearly so): the
   unit's to fix; re-run; read again from (a). The surface stays in.
c. **The rise stays, every rim on the face is a real circle, and the
   only cause is that the face's n is a neighbour's finer step**: one
   line under "What it costs" (how many faces take one or two more
   correction rounds; the largest growth). No scope change.
d. **The rise stays, every rim is a real circle, and the cause is a
   division line or point near the chart's singular point on the
   axis** (columns crowding the singular row): spindle sheets are
   scoped out, on a measurement said as one. The sentence's principle
   does not change; today's means gains "a face whose chart has a
   singular point on that axis (a spindle sheet) keeps its lattice's
   own columns and its rims their own chords, measured: ⟦⟧", with a
   tracker row.
e. **The rise grows past 2, or the face refuses**: back for another
   round.
f. The same list for any other surface the corrected ci run shows
   rising by 2.

Two things in it are a choice between your texts, and I say which I
took so you can refuse it:
- (c) is one designer's; the other's list had no case for a neighbour's
  step.
- In (d) I took the means clause over re-opening the sentence with "On
  a torus, cylinder, cone or sphere face…": the principle then names no
  surface, and the surface named out is a detail of today's means.

**Answer: yes as written, or the fewest words changed.**

## 3. One `For Ev`

Designer B writes it now: its own `For Ev` as the base, carrying
- the addendum-20 text as Change 1's sentence, and the line under it
  on points that cannot be told apart (with 1's answer);
- "What it costs": rims' ends add lines, and a rim held to a minimum
  number of chords adds its own; and the rounds line from 2 if it
  applies;
- from the other's: its count of the cells, and its paragraph on the
  chord cut of PR 8761 as its own short section;
- its own "what this revisits", "left as tracker rows", and the
  twisted ring of faces as a case not claimed;
- the "where it is needed" line corrected as B gave it ("only on a thin
  face where the normal leans along the axis at one of the triangle's
  corners");
- every figure that waits on the lane left in ⟦⟧.

Designer A then reads it and answers yes as written, or the fewest
words changed. The PR body carries that one text as both designers'
agreed `For Ev`, and says each of you wrote one first and where the
two are kept.

**Designer B: send it. Designer A: answer 1, 2 and 4 now; 3 when you
are shown it.**

## 4. The lane's latest (the lane's words; I have checked none of it)

Probe at `5ed567fc84`. Corrected n is still the lattice-only count;
the count from rims' sides and floors is not built yet.

**The duplicate position was the probe's own defect.** `lane_div`
minted a new id for every division point, including those at a
parameter the rim already had; the old ids stayed in `positions` as
orphans no triangle references, and the audit row scans `positions`.
44 pairs on that body. With ids reused where the parameter is bitwise
equal the row passes, and one earlier "moved pin"
(`route_rows::an_obliquely_placed_washer…`) passes too. The end rule
plays no part. ci set re-run: no outcome change; moved pins are the
pi6 cone wedge's triangle count, `route_rows` k_stream and bytes, the
wrap-tip cap's bytes; `patch_memo`'s read count is a probe artifact;
rounds rise only on the wide tilted cylinder (0 → 1) and the spindle
face (0 → 2).

**Origin mismatch: all 104 are a phase of exactly π.** The pairs are
cone 5v1 ~ cone 4v1 (24 + 24), cone 4v1 ~ cylinder 3v1 (22 + 22), cone
6v1 ~ cone 5v1 (6 + 6): mirror-nappe cones, and a cone beside a
cylinder whose chart is turned half a turn. Same winding sense on
both; one axis; a different u origin. The arm now reads each run
face's offset against the run's first face once from a shared rim at
its first parameter, carries it along the run by a walk over shared
rims, and lays division points and columns at 2πk/n + offset. Re-count:
0 mismatches over the ci set; the same reds and rounds; no outcome
change. The lane notes the phase is invisible to the mesh where n is
even and the phase is π, which is every case here. It has not yet
counted runs whose routes disagree.

**`repeat_columns` (#678), read in code.** It raises a face's column
count past the step's until no mesh id the polygon holds at two u (a
pole side's singular copies, or a seam vertex met from both sides) has
EXACTLY ONE column strictly between its two u: one column there is the
nearest point of both copies, the CDT fans both over it, and the side
from the vertex to that column is used four times (`NonManifoldEdge`).
A division face bypasses it. For seam copies 2π apart the angular cap
(n ≥ 8) already puts seven columns between them. A pole side is not a
rim, but a face with a pole side AND a coordinate-line rim gets
division columns, and nothing then keeps exactly one division column
off a short pole-side span. On the ci set no row went red that the
guard would have caught. The lane's suggestion, not built: after
laying the division, check the same predicate and add division points
(raise n for that face's run) until it clears.

**Questions on 4:**
- Origin: is "each face's offset read once from a shared rim and
  carried by a walk" the means you wrote, and what does the walk start
  from so that it does not depend on visit order?
- `repeat_columns`: what is the final state on a face with a pole side
  and a coordinate-line rim? The guard raises one face's count; under
  the division a count belongs to the run. Does the text or its means
  need a word, or is this the unit's with a row?

---

## The other designer's reply to addendum 20, word for word

TESSLANE fork 12, designer, on addendum-20-for-B.md. (Nothing run.)

**1. The text: yes as written. The means paragraph: yes as written.**
- The floor clause is the other designer's and says what I meant ("on its own arc … lines as its ends are").
- "Laid once, a rim's own end serving on that rim" also covers their "an end before a division point": a division point is no rim's own, so the end serves.
- On which point gives the line: identity first is right and I had dropped it too early. Read from the ruling, the pipe's two ends are one value and there is nothing left to choose. Least coordinate where no edge joins them, over the lesser key, for the reason you give: a coordinate is the body's. One caution for the unit, not the text: "the edge through it along the other axis" must be an edge of that face; where two faces of a run would read an end from different rulings, each reads its own, and the fold read's resolution covers the difference.

**2. The spindle-sheet face: I take the other designer's threshold, and fix the rule now.**
I read it as inside my bounds; theirs (a rise of 2 on a face) is the stricter and was also fixed in round 7, so it governs. Before the trace is read:
- *Re-run first.* The face is re-meshed with the count taken from every side of every rim's edge and floors met on their own rims. If its rounds then do not rise, it was the arm's defect and nothing follows.
- *If the rise of 2 remains,* the trace decides between two things:
  - a division point or an end line standing beside the axis vertex, on a side that is collapsed there or nearly so: the definition of a rim is not being applied as written (nonzero length; a singular point is not one). That is the unit's to fix; re-run; the surface stays in.
  - the rim is a real circle, the count is its own, and the face still needs two more correction rounds: spindle sheets are **scoped out**, by a measurement said as one.
- *What the sentence then says.* It opens "On a torus, cylinder, cone or sphere face, the rims its lattice reads…", and gains one closing clause in the idiom the page already uses for fork 11's three surfaces: "The rule names these surfaces on a measurement: over the test set a spindle sheet's face takes two more correction rounds under it, and no other surface was read." A spindle sheet then keeps its lattice's own columns and its rims their own chords, with a tracker row.
- The same rule for any other surface the corrected ci run shows rising by 2: named out the same way, not argued in.

**3. `For Ev`: I would not send two.** The two say the same thing in different words, and Ev reading both on a phone has to find that out. We agree on every clause of the text and on both changes; one section assembled from the addendum-20 text serves Ev better than A and B. If you want mine as the base, these are the lines I change, and no others:
- *Change 1's quoted sentence:* replaced whole by the addendum-20 text.
- *Under it, one line added:* "Where several such points cannot be told apart, an end's coordinate is the one the face's edge through it holds, so two ends on one ruling are one; otherwise the least coordinate serves."
- *"What it costs", first item:* "…its rims' ends add lines, and a rim held to a minimum number of chords adds its own".
- *"Measured", the spindle line if it applies:* ⟦spindle sheets: in, or named out with the clause above⟧.
From the other designer's I would carry over two things mine lacks: their count of the cells ("10 cells of one rim, 6 of two rims including the thinnest and ends placed mid-step"), which is more exact than my bullets; and their paragraph on the chord cut of PR 8761 as its own short section. From mine, two things theirs lacks and I would keep: the twisted ring of faces as a case not claimed, and "what this revisits" (fork 11's "one chord count for both rims").

One line of theirs I would not send as it stands: "Where it is needed. Only where the face's normal leans out of the rim's plane: a torus away from its equators…". The second fold was at a rim's end **on** the inner equator, against a row beside it. What leans is the normal at some corner of the triangle, not at the rim. "Only on a thin face where the normal leans along the axis at one of the triangle's corners" is true of both folds.

And neither can go yet: the brackets wait on the arm with the count from rims' sides, floors on their rims, "laid once" in space, the origin carried through shared rims, and the cell that chooses between the two forms of the end-line clause.

## For the orchestrator
- With this, the text and its means have no open words between us; the one bracket in it is the lane's cell to fill.
- The other designer's neighbour cells (the outer half at tubes 0.01 and 0.005; a meridian-rim neighbour) and mine (a torus split along its inner equator) test the same question from three sides. My prediction is only for mine: the lower inner face folds under own-face end lines. On theirs I expect no fold on the outer half (the imported point is on that face's near... on a rim where the face lies outside the chord, the harmless side), and I have no prediction for the meridian rim.
