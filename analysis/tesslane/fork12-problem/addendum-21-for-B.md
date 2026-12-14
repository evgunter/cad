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

TESSLANE fork 12, designer, on addendum 20. (Read addendum-20-for-A.md. Nothing run.)

## 1. The text: yes as written. The means paragraph: yes, with five words
I take "least coordinate" over the lesser key: a coordinate is the body's own value, and a key belongs to the store. One gap: on a rim shared by two faces whose charts run in opposite directions, "least" read in each face's chart picks different points. So:
> …where none joins them, the least coordinate among them **(on a rim, in its edge's parameter)**.

On each face the line takes the least coordinate in that face's chart. The two choices can differ only by less than the fold read resolves, which the guarantee already admits. Both are comparisons of the body's values, so neither depends on visit order.

## 2. The spindle-sheet face: the rule, fixed before the trace
First, a note on the bound. The other designer reads "no face up by more than 2 rounds"; I wrote "a rise of 2 or more". I take theirs as the joint bound. The face (0 → 2) is then inside it, and on its own it sends nothing back. It is re-read after the count fix, and the trace decides:
- **It is one of the 60, and the rise goes after the fix:** nothing is said.
- **The rise stays, and its n is set by a neighbour's finer step:** one line under "What it costs" (two faces need one or two more correction rounds; the largest grows by half). No scope change.
- **The rise stays, and the cause is a division line or point near the spindle's singular point on the axis** (columns crowding the singular row, or a rim there that the rim definition should have excluded): spindle sheets are scoped out by measurement. Today's means gains: "a face whose chart has a singular point on that axis (a spindle sheet) keeps its lattice's own columns, measured: ⟦⟧". The sentence's principle does not change.
- **The rise grows past 2, or the face refuses:** back for another round.

## 3. For Ev: send one, not two
The two versions now say the same things. Two near-identical texts would make Ev compare wording rather than decide. I'd send the other designer's `For Ev` (B) as the joint text, with three edits:
- **Its Change 1 sentence** becomes the composite above, which carries the floor clause B's lacks.
- **Under "What it costs"**, after the count fix, the rounds line from §2 (or nothing, by the trace).
- **Its ⟦a torus split along its inner equator…⟧ bracket** stays; the split-equator cell decides (c) or (b).

I withdraw my own `For Ev` in its favour. Everything in mine is in B's, in better order, and B's "What this revisits" and "Left as tracker rows" are lines I should have had.

## For the orchestrator
- Add to "sends it back", from B's addendum-19 reply, which I take: "any rim left with fewer chords than its own sides ask".
- The re-run's order is unchanged: the count from every side of every rim's edge, and floors as per-rim counts; "laid once" in space, with ends' u read from u-holding edges; then the ci set and the pole map under (c), the split-equator cell, and the spindle trace.
