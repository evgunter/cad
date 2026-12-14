# Fork 12 — addendum 23: the README's words, for yes or the fewest changed (2026-12-14)

The same for both of you.

## Closed by addendum 22 (no answer needed)

- **The one `For Ev` stands**, with two figures put in brackets by the
  designer who read it: "⟦7⟧ of two rims cut differently" (tube 0.1
  and 0.05 at c 0.8 and 0.85, tube 0.02 at c 0.617, two mid-step
  cells; the lane confirms the number), and "at tolerances ⟦from
  unbounded to 0.1⟧" (the runs at the corrected count were at δ 1e9
  and 1 only). Everything else yes as written.
- **`repeat_columns`**: the designer who wrote "the face does not lay
  that line" withdraws it for the other's (the face takes the further
  line, treated as an end): dropping the one line leaves none between
  the copies, which the `MAX_ANGULAR_TURNS` note rules out, and widens
  the gap toward two steps. The other holds that the unit chooses by
  the constructed cell, leaning to the further line. So: the unit's;
  it builds the further line; the cell (a face with a pole side and a
  coordinate-line rim whose arc crosses the pole side's span, exactly
  one division line in that span, thin enough to fold) is read with
  both means side by side, with #678's body under the division; the
  run's count is never raised for it; the text says nothing unless the
  unit asks for the widened floor clause.

## The README diff the `[ev]` PR would carry

Below is the draft diff of `crates/mesh/README.md` against PR 8761's
branch. The sentence and its means paragraph are yours, word for word.
These parts are **my assembly and nobody has signed them**:

1. the clause on the count bullet ("A rim that a run divides, and each
   lattice of that run, is counted once, on the run's division…");
2. the clause closing the schedule's paragraph ("A rim that a run
   divides (next) takes its chord points from that division and not
   from this schedule");
3. the rim definition's placing, ahead of the sentence;
4. the origin sentence ("The division is laid in one face's chart, the
   run's face of least key, and read into each other face through the
   offset its shared rim fixes; a run where two routes to a face give
   different offsets is not divided");
5. the lens-order sentence ("The lens cut (next) is applied after the
   division: a point it adds splits a chord and puts no lattice line
   inside either piece");
6. the clause on the `MAX_ANGULAR_TURNS` note ("A run's division reads
   the same width, once for the rims and lattices it divides").

`@@END-LINE-CLAUSE@@` stands where the bracketed clause goes once the
split-equator cell is read. PR 9312 re-words the lens paragraph that
follows, so this diff does not touch it.

**Answer: yes as written, or the fewest words changed, for 1–6; and
anything the README should say that this diff does not, or says that
it should not** (each detail in ratified text is read as today's
means; is any of 1–6 better left to the code?).

```diff
diff --git a/crates/mesh/README.md b/crates/mesh/README.md
index d68a3189f0..8b14f09a4b 100644
--- a/crates/mesh/README.md
+++ b/crates/mesh/README.md
@@ -127,7 +127,9 @@ more than the work of running it.
   with would meet one by construction if it were a round fraction of a
   turn, because a quarter, a half and a whole turn are the windows
   bodies have. So such a constant sits off the round fractions
-  (`MAX_ANGULAR_TURNS`, below).
+  (`MAX_ANGULAR_TURNS`, below). A rim that a run divides, and each
+  lattice of that run, is counted once, on the run's division (the
+  rim-chord rule below), and not edge by edge or face by face.
 - **Derived numbers are written as derived.** A constant that follows
   from a lane's theorem is computed from it, never typed in by hand.
   For example, the NURBS lane's `MAX_RESIDUAL_SQ` is its sliver theorem
@@ -145,7 +147,39 @@ more than the work of running it.
   crease joints, whose carrier share is `n/m` of the edge's `n`
   (`schedule.rs`), so a boundary is chorded finely only where its
   image is fast. The image is the face's stored row, whose speed is
-  `geom_brep::Pcurve::speed_bound`.
+  `geom_brep::Pcurve::speed_bound`. A rim that a run divides (next)
+  takes its chord points from that division and not from this
+  schedule.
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
+  than the division gives it takes them on its own arc, and they are
+  lines as its ends are; points the fold read cannot tell apart are
+  laid once, a rim's own end serving on that rim; and the lattice's
+  lines across that axis are those points and those ends. A face with
+  no such rim keeps its lattice's own columns. Which of several points
+  that cannot be told apart gives the one line: an end's coordinate on
+  a face is the one the face's edge through it along the other axis
+  holds, where there is one (a ruling, the seam), so two ends on one
+  ruling are one value; where none joins them, the least coordinate
+  among them (on a rim, in its edge's parameter). Both are comparisons
+  of the body's own values and do not depend on the order faces or
+  rims are visited. The division is laid in one face's chart, the
+  run's face of least key, and read into each other face through the
+  offset its shared rim fixes; a run where two routes to a face give
+  different offsets is not divided. The lens cut (next) is applied
+  after the division: a point it adds splits a chord and puts no
+  lattice line inside either piece.
   On a plane, cylinder or cone face no boundary point stands in the
   lens of a chord of the same face, between the chord and its arc.
   Where one does (read in space: the triangle of the chord and the
@@ -178,16 +212,6 @@ more than the work of running it.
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
 
@@ -236,7 +260,8 @@ defined:
   row answers it as the width on an angle's axis
   (`AnalyticRow::width`): the lattice counts its columns and rows over
   it (`AnalyticRow::axis_count`), a chord schedule's pieces take their
-  width from it, and a cone's rows are laid from it. A step function
+  width from it, and a cone's rows are laid from it. A run's division
+  reads the same width, once for the rims and lattices it divides. A step function
   returns its theorem's step and nothing else.
   `MAX_COUNT` caps allocation.
 - **quality:** `ASPECT_CAP` (A = 16, `docs/TESS-BUDGET.md`) is a
```

## The one `For Ev` as it now stands

## For Ev

**Decision asked: two changes to `[mesh.sizing]`.** Add one sentence that makes a face's rims and its lattice share one division of the axis they run along. Strike the lattice-node removal you signed on PR 8761 on 2026-12-14, because with the first in, no measured face needs it. Both designers recommend both (⟦likely | sure, by the run⟧).

**Terms.**
- A *rim* of a face is an edge of its boundary, of nonzero length, whose curve on the face's chart holds one coordinate fixed while the other runs along an axis of the chart: the circle at the top of a tube. A pole or an apex is not one.
- The mesh draws a rim as straight *chords* between *chord points*.
- A face's *lattice* is the grid of points the mesher lays inside it; its *lines* cross the axis a rim runs along.
- A *fold* is a triangle wound against its face.
- A *run* is the faces that lay a lattice and are joined through shared rims.
- The *fold read* is the test that decides a triangle's winding. It cannot tell two points apart when they are closer than the rounding of their coordinates.
- The *removal* is PR 8761's rule: a lattice node that a fold joins to two boundary points is taken out and the face meshed again.

**Why.** A thin torus less a box refuses to mesh. A face's rims and its lattice each divide the same axis on their own, and on a thin tube two things then go wrong, mirror images of each other. A lattice line falls inside a rim chord's span, and the node on it is past the chord. Or a rim ends strictly between two lattice lines, and the end is past the edge joining the nodes either side. Either way the triangle is a fold and no added point cures it. Built as signed, the removal meshes 2 of the 8 refusing cells it was written for, and it cures neither kind.

**Change 1.** Add to "Rim chords use the face's grid step", after its first paragraph:

> The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, and no end of a rim stands strictly between two neighbouring lines, where a triangle can be wound against the face. Today's means: the run's rims are divided once, at the finest step anything in its run asks, rims and lattices alike (a run being the lattice faces joined through shared rims), and every face of the run reads that one division in its own chart; each rim takes the division's points inside its arc, together with its own ends; ⟦on its own face a rim's end is a line of the lattice too, and that face's other rims along the axis take a chord point there | a rim's end is a line of the lattice on every face of its run, and every rim of the run takes a chord point there⟧; a rim that a floor holds to more chords than the division gives it takes them on its own arc, and they are lines as its ends are; points the fold read cannot tell apart are laid once, a rim's own end serving on that rim; and the lattice's lines across that axis are those points and those ends. A face with no such rim keeps its lattice's own columns.

Where several such points cannot be told apart, an end's coordinate is the one the face's edge through it holds, so two ends on one ruling are one; otherwise the least coordinate serves. ⟦Spindle sheets: in, or named out in today's means on a measurement.⟧

**Measured** (a probe, not the final code):
- every refusing cell meshes with no fold, removal or correction round: 10 cells of one rim; ⟦7⟧ of two rims cut differently, including the thinnest tube (a fiftieth of the ring) and rim ends placed mid-step so as to fold; at tolerances ⟦from unbounded to 0.1⟧ ⟦confirmed with the count and end rule as written above⟧;
- ⟦a torus split along its inner equator and cut on one side: which form of the bracketed clause it needs⟧;
- on the mesh crate's test set and the sphere pole map: ⟦no outcome changes | the list⟧.

**What it costs.**
- *Finer meshes.* A run is divided at its finest step; its rims' ends add lines, and a rim held to a minimum number of chords adds its own: ⟦p% more triangles over the test set; at most × on one face⟧.
- ⟦*Rounds:* k faces on the test set need one or two more correction rounds; the largest grows by half.⟧
- *It is wider than the need.* The fold happens only on a thin face where the normal leans along the axis at one of the triangle's corners. The rule binds every rim, because telling the cases apart is more code than one division, which `[mesh.sizing]` allows ("refines slightly past it").
- *No tolerance is read.* Points closer than the fold read can resolve are laid once (⟦k on the test set⟧). The mesh stays a function of the body and δ alone, as the design requires ⟦checked at two ε, bytes identical⟧.
- *One case is not claimed.* A ring of faces that closes on itself with a twist cannot share one division. ⟦None on the test set.⟧ It is counted and left to a tracker row.

**Change 2. Strike the removal paragraph** ("A lattice node that a triangle wound against its face joins to two boundary points is taken out for good…", through "…keeps the cure at its centre."), with its code. You approved it a few hours before this was written, so plainly:
- in every cell measured, folding or not, the outcome was the same with the removal off, as signed, and widened to every lattice node of a fold; the cells that fold, fold under all three;
- under Change 1 every cell meshes with it off, ⟦and no face of the test set or the pole map needs it⟧;
- where it still fires (sphere faces near a pole, 30 face meshings) the outcome is the same without it (39 cells mesh, 9 refuse, the same cells), and each of the 30 pays one more correction round for it.

After the strike every fold keeps the cure it had before PR 8761: a point added at its centre, and a typed refusal when the rounds run out.

**Checked against the chord cut also signed on PR 8761** (a point added where a boundary point stands in a chord's lens, on plane, cylinder and cone faces). It is untouched. The division is laid first and the cut after; a cut point splits a chord and puts no lattice line inside either piece. ⟦k cuts land on a divided rim over the test set.⟧

**Other ratified text edited in the same PR,** each to say that a rim in a run is counted on its run's division: "A count is the ceiling of a window over a step"; the first paragraph of "Rim chords use the face's grid step" (its per-edge pieces); the `MAX_ANGULAR_TURNS` note on what `turn_count` and `axis_count` count.

**What this revisits.** Fork 11 recorded "one chord count for both rims" as not chosen. This is that idea as one division for the run, reached because a lattice cannot stand at the chord ends of two rims that disagree.

**Left as tracker rows, not part of this decision:** the 9 pole-map cells that refuse today and still do; two box positions where the boolean panics; test rows that print a mesh's hash and pin nothing; the patch memo's key, which must hold a run's division.

**Confidence.** The cause, both kinds of fold: sure (each predicted from one inequality, then measured). Change 1 cures the row: sure on the cells ⟦as re-run⟧. Its cost elsewhere: ⟦measured⟧. The strike: ⟦sure | likely⟧. Both changes can be reversed. The text being changed is agent-written and was approved by you on PR 8761 ("this plan sounds good").
