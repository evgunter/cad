# Fork 12 — addendum 24: the README diff with both of your edits (2026-12-14)

The part above the line is the same for both of you. Below it is the
other designer's reply to addendum 23, word for word.

Your two replies agree on 3 and 5 and differ in words elsewhere. I
merged them as below; the second draft of the diff follows. **Answer:
yes as written, or the fewest words changed.** Where I chose between
your texts I say so, so you can refuse it.

1. **Count bullet** (one of you: yes as written; the other added two
   phrases, which I took, since a lattice still counts its other axis
   itself): "A rim that a run divides, and each lattice of that run
   across the axis it divides, is counted once, as the turn over the
   run's finest step (the rim-chord rule below), and not edge by edge
   or face by face."
2. **Schedule clause.** One of you added "at a step no coarser than
   this schedule's"; the other wanted "its interior chord points",
   since ends and a floor's points are the rim's own, and warned that
   under either end-line clause a rim also takes points at other rims'
   ends. One wording for both: "A rim that a run divides (next) is
   chorded by that division, at a step no coarser than this
   schedule's, and not by this schedule." Which points it takes is
   then said once, in the next paragraph.
3. **The tie-break detail (ruling, seam, least coordinate) is out of
   the README.** One of you: it was agreed for the unit's docs and the
   PR body, and the sentence already carries the rule ("laid once, a
   rim's own end serving on that rim"). The other kept it but called
   its closing argument cuttable. What stays is the property, once,
   covering the origin too: "Nothing in the division depends on the
   order faces or rims are visited." The `For Ev` keeps its one line
   on it.
4. **Origin.** Both of you: least key is the code's. One would keep "a
   face chosen from the body and never from the order faces are
   visited"; the other would leave the origin to the code and state
   only the case not claimed and what follows. Taken: the property
   sentence of 3 carries the first; and "A run whose faces cannot read
   one division alike (two routes to a face give offsets the fold read
   can tell apart) is not divided: its faces keep their lattices' own
   columns and its rims their own chords." The `For Ev`'s "One case is
   not claimed" line gains "…: its faces keep their own columns and
   chords, as today."
5. **Lens order:** as written (both yes).
6. **`MAX_ANGULAR_TURNS` note** (one yes as written; the other's one
   word taken): "A run's division is capped by the same width, once
   for all the rims and lattices it divides."
7. **"A face with no such rim keeps its lattice's own columns."**
   moves to the end of the paragraph, so everything between "Today's
   means:" and it is means. The sentence's words are unchanged.
8. **Two parentheses inside the signed sentence**, both asked for by
   one of you because the page uses the words without defining them:
   - "a rim that a floor holds to more chords than the division gives
     it (a loop is chorded to at least three points, and two edges
     between the same two vertices to two chords each)". Read from
     `chords.rs`: the short-loop floor raises a loop's edges until its
     chords sum to three; the coincident-end floor raises to two
     chords each edge that shares both vertices with another one-chord
     edge.
   - "points the fold read (the read of `[mesh.winding]`) cannot tell
     apart".
9. **A pointer in the clearance bullet** (optional, from one of you):
   "…runs both ways (and along an axis its rims run along, the two
   divide it as one, above)."

Not in the diff, noted for the merge: PR 9312 re-words the lens
paragraph; whichever of the two merges second checks the page still
defines a chord's lens once.

```diff
diff --git a/crates/mesh/README.md b/crates/mesh/README.md
index d68a3189f0..ab1d2902fd 100644
--- a/crates/mesh/README.md
+++ b/crates/mesh/README.md
@@ -127,7 +127,10 @@ more than the work of running it.
   with would meet one by construction if it were a round fraction of a
   turn, because a quarter, a half and a whole turn are the windows
   bodies have. So such a constant sits off the round fractions
-  (`MAX_ANGULAR_TURNS`, below).
+  (`MAX_ANGULAR_TURNS`, below). A rim that a run divides, and each
+  lattice of that run across the axis it divides, is counted once, as
+  the turn over the run's finest step (the rim-chord rule below), and
+  not edge by edge or face by face.
 - **Derived numbers are written as derived.** A constant that follows
   from a lane's theorem is computed from it, never typed in by hand.
   For example, the NURBS lane's `MAX_RESIDUAL_SQ` is its sliver theorem
@@ -145,7 +148,36 @@ more than the work of running it.
   crease joints, whose carrier share is `n/m` of the edge's `n`
   (`schedule.rs`), so a boundary is chorded finely only where its
   image is fast. The image is the face's stored row, whose speed is
-  `geom_brep::Pcurve::speed_bound`.
+  `geom_brep::Pcurve::speed_bound`. A rim that a run divides (next)
+  is chorded by that division, at a step no coarser than this
+  schedule's, and not by this schedule.
+  A rim of a face is an edge of its boundary, of nonzero length, whose
+  curve on the face's chart holds one coordinate fixed while the other
+  runs along an axis of the chart; a pole or an apex is not one. The
+  rims a face's lattice reads along one of its chart's axes, and that
+  lattice, divide that axis as one: no line of the lattice falls
+  inside a rim chord's span, and no end of a rim stands strictly
+  between two neighbouring lines, where a triangle can be wound
+  against the face. Today's means: the run's rims are divided once, at
+  the finest step anything in its run asks, rims and lattices alike (a
+  run being the lattice faces joined through shared rims), and every
+  face of the run reads that one division in its own chart; each rim
+  takes the division's points inside its arc, together with its own
+  ends; @@END-LINE-CLAUSE@@; a rim that a floor holds to more chords
+  than the division gives it (a loop is chorded to at least three
+  points, and two edges between the same two vertices to two chords
+  each) takes them on its own arc, and they are lines as its ends are;
+  points the fold read (the read of `[mesh.winding]`) cannot tell
+  apart are laid once, a rim's own end serving on that rim; and the
+  lattice's lines across that axis are those points and those ends.
+  Nothing in the division depends on the order faces or rims are
+  visited. A run whose faces cannot read one division alike (two
+  routes to a face give offsets the fold read can tell apart) is not
+  divided: its faces keep their lattices' own columns and its rims
+  their own chords. The lens cut (next) is applied after the division:
+  a point it adds splits a chord and puts no lattice line inside
+  either piece. A face with no such rim keeps its lattice's own
+  columns.
   On a plane, cylinder or cone face no boundary point stands in the
   lens of a chord of the same face, between the chord and its arc.
   Where one does (read in space: the triangle of the chord and the
@@ -168,7 +200,8 @@ more than the work of running it.
   chords and the cuts of a round are applied together, so no order of
   edges is read.
 - **The lattice keeps clear of the boundary.** The relation between a
-  face's boundary and its lattice runs both ways. A boundary chord
+  face's boundary and its lattice runs both ways (and along an axis
+  its rims run along, the two divide it as one, above). A boundary chord
   spans at most one lattice step (the rim-chord rule above). A lattice
   node is laid only where the box `BOUNDARY_CLEARANCE` of its own step
   each way, per chart axis, meets no side or point of the trim polygon
@@ -178,16 +211,6 @@ more than the work of running it.
   point already there serves. A triangle that joins the boundary to a
   node then reaches `1 + BOUNDARY_CLEARANCE` steps, and the bound for a
   boundary run is a function of that reach.
-  A lattice node that a triangle wound against its face joins to two
-  boundary points is taken out for good, and the face is triangulated
-  again; no point is added for such a fold. The two boundary points
-  are fixed by the chords both faces share, and a point the fold's
-  cure or the δ correction added comes back when it is taken out, so
-  the lattice node is the one corner the lane can give up. The surface
-  between a chord and its arc, the chord's lens, is inside the chart's
-  polygon and outside the mesh's, so a triangle from the chord to a
-  node there is the plainest such fold. Every other fold, one of
-  boundary points alone included, keeps the cure at its centre.
 
 ## Where a body touches itself
 
@@ -236,7 +259,9 @@ defined:
   row answers it as the width on an angle's axis
   (`AnalyticRow::width`): the lattice counts its columns and rows over
   it (`AnalyticRow::axis_count`), a chord schedule's pieces take their
-  width from it, and a cone's rows are laid from it. A step function
+  width from it, and a cone's rows are laid from it. A run's division
+  is capped by the same width, once for all the rims and lattices it
+  divides. A step function
   returns its theorem's step and nothing else.
   `MAX_COUNT` caps allocation.
 - **quality:** `ASPECT_CAP` (A = 16, `docs/TESS-BUDGET.md`) is a
```

---

## The other designer's reply to addendum 23, word for word

TESSLANE fork 12, designer, on addendum-23.md. (Read the draft diff; grepped the README on my checkout for "floor", "least key" and "visit": none occurs today. Nothing run.) The two bracketed figures in the `For Ev` are right to bracket; yes.

**The six unsigned clauses.**

1. *The count bullet.* Yes as written.
2. *The schedule paragraph's close.* Yes, with three words: "takes its **interior** chord points from that division and not from this schedule". Its ends are its own, and a floor's points are its own too; "its chord points" says more than is true.
3. *The rim definition placed ahead of the sentence.* Yes. It has to be defined before it is used, and this is where.
4. *The origin sentence.* Two changes.
   - "the run's face of least key" is a detail better left to the code. What the page needs to promise is the property, so: "The division is laid in one face's chart, **a face chosen from the body and never from the order faces are visited**, and read into each other face through the offset its shared rim fixes". Which face is the unit's, pinned by a row (the same mesh whatever order the faces are met).
   - "a run where two routes to a face give different offsets is not divided" needs the resolution and what follows: "a run where two routes to a face give offsets **the fold read can tell apart** is not divided, **and its faces keep their own columns**". Without the first, a rounding between two routes undivides a run; without the second, the reader does not know what such a run gets.
5. *The lens-order sentence.* Yes as written.
6. *The `MAX_ANGULAR_TURNS` note.* Yes as written.

**What the diff says that it should not, or not there.**
- *The scope of "Today's means:".* It opens the means, then "A face with no such rim keeps its lattice's own columns." closes them, and three more sentences of means follow (which point gives the line; the origin; the lens order) that now read as principle. Fewest words: move "A face with no such rim keeps its lattice's own columns." to the end of the paragraph, after the lens sentence, so everything between "Today's means:" and it is means. The signed sentence is unchanged; one of its sentences moves.
- *"Both are comparisons of the body's own values and do not depend on the order faces or rims are visited."* True, and it is an argument, not a rule. The page states designs. I would cut it to "Neither depends on the order faces or rims are visited", or leave it to the unit's docs. Not a strong view.

**What the README should say that the diff does not.**
- *"A floor" is used and never defined on this page.* The clause "a rim that a floor holds to more chords than the division gives it" will be the page's first use of the word. One parenthesis: "a rim that a floor holds to more chords than the division gives it (**a short loop, or an edge whose ends coincide, is chorded to a least count**) takes them on its own arc". The wording of what the two floors are for should be checked against `chords.rs` by whoever drafts it; I am describing them from the lane's note in addendum 12, not from the code.
- *"The fold read"* is likewise used in the sentence ("points the fold read cannot tell apart"). The page has "the one fold read" in the lens paragraph and "Every triangle has a winding" below; if "fold read" is not already a term of the page by that name, point at that section in a parenthesis.
- *The strike removes the page's sentence defining a chord's lens for lattice nodes* ("The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's…"). The rim-chord bullet's lens paragraph defines "lens" on its own ("between the chord and its arc"), so nothing dangles; but PR 9312 re-words that paragraph, so whoever merges second should check the definition survives in one of the two.
- *The clearance bullet's opening* says the relation between boundary and lattice "runs both ways" and names two relations. With this change there is a third, stated one bullet up. No words needed; a pointer "(and they divide a shared axis as one, above)" would save a reader from thinking the list is complete. Optional.

**What is better left to the code,** since you ask of each: only the "least key" in 4. The rest of 1 to 6 each tell the reader which rule counts a rim, and without them the count bullet, the schedule paragraph and the constants note would each say something no longer true of a divided rim.

**The paragraph as I would have it,** changes only (sentence text untouched):
- "…takes its interior chord points from that division and not from this schedule."
- "…a rim that a floor holds to more chords than the division gives it (a short loop, or an edge whose ends coincide, is chorded to a least count) takes them on its own arc, and they are lines as its ends are; points the fold read cannot tell apart are laid once, a rim's own end serving on that rim; and the lattice's lines across that axis are those points and those ends. Which of several points that cannot be told apart gives the one line: … (on a rim, in its edge's parameter); neither depends on the order faces or rims are visited. The division is laid in one face's chart, a face chosen from the body and never from the order faces are visited, and read into each other face through the offset its shared rim fixes; a run where two routes to a face give offsets the fold read can tell apart is not divided, and its faces keep their own columns. The lens cut (next) is applied after the division: a point it adds splits a chord and puts no lattice line inside either piece. A face with no such rim keeps its lattice's own columns."

## For the orchestrator
- The floor parenthesis sits inside the sentence both designers signed. If you would rather not touch signed text, put the definition in the sentence before "Today's means:" ends, or as the paragraph's last line; the other designer should say yes to wherever it lands.
- `For Ev`'s "Other ratified text edited in the same PR" lists three places; the diff edits those three and nothing else outside the two changes. They match.
- When the end-line clause is filled, re-read clause 2 against it: under either form a rim also takes chord points at other rims' ends, which are neither "interior points from the division" nor its own ends. "Interior" may then want to be "its division points".
