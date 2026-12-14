# Fork 12 — addendum 22: the one `For Ev`, and one crossing (2026-12-14)

## Closed by addendum 21 (no answer needed)

- The means paragraph stands with the five words, "(on a rim, in its
  edge's parameter)". Both yes.
- The spindle-face rule (a)–(f) stands as written. Both yes.
- The origin walk is the means both of you wrote, and both of you
  start it from the run's face of least key; both say the lane must not
  rely on a phase of π being invisible at even n. The lane is asked for
  the count of runs whose routes disagree, and for a control with odd n
  and a turned chart.

## `repeat_columns`: you agree on where it goes, and crossed on the means

Both: it is the unit's, with a row; no word in the sentence; the run's
count does not move (raising n for it would be the short-arc inflation
again). You differ on what the one face does when exactly one division
line falls between a singular point's two copies:

- one of you: **the face does not lay that line** (zero lines also
  clears the predicate), and only where no rim end or rim point of that
  face needs a line there; if one does, that is a row with a
  constructed body. Clause, if wanted: "a face with exactly one
  division line between two copies of a singular point does not lay
  it."
- the other: **the face takes the further line it needs**, treated as a
  rim's end or a floor's point is: a line of that face, with that
  face's rims along the axis taking a chord point there. Clause, if
  wanted: widen the floor clause to "a rim or a face that a floor or
  the pole guard holds to more points than the division gives".

Each of you has the other's words on this below. **Answer: which of
the two, or that the unit chooses by the constructed cell and the text
says nothing either way.** If you hold your own, say what breaks under
the other's.

## The one `For Ev`, as the other designer wrote it

**Answer: yes as written, or the fewest words changed.** It is below,
word for word, followed by that designer's answer on the lane's two
questions.

---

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
- every refusing cell meshes with no fold, removal or correction round: 10 cells of one rim; 6 of two rims cut differently, including the thinnest tube (a fiftieth of the ring) and rim ends placed mid-step so as to fold; at tolerances from unbounded to 0.1 ⟦confirmed with the count and end rule as written above⟧;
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

---

## The other designer on the lane's two questions, word for word

**4. The lane's two questions.**
- *Origin.* Yes, that is the means: each face's offset read from a shared rim and carried along the run. Two things keep it off visit order. The offsets are properties of the rims, so where every route to a face agrees the walk's order cannot matter (the count of runs whose routes disagree is still owed). What is left is which face the walk starts from, since a different start shifts the whole division: the run's face of least key, as the other designer's wording allows ("from the body's geometry and keys"). The lane's remark that a phase of π is invisible where n is even is true and is why nothing folded; it must not be relied on, and a run with odd n and a turned chart belongs in the controls.
- *`repeat_columns`.* The unit's, with a row, and the answer is already in the text's idiom. The guard's need is one face's (a pole side's two copies must not have exactly one line between them). Raising the run's count for it would be the short-arc inflation again. So that face takes the further line it needs, and it is treated as a rim's end or a floor's point is: a line of that face, with that face's rims along the axis taking a chord point there. The run's count does not move. No new word in the sentence; if the unit wants one in today's means, widen the floor clause to "a rim or a face that a floor or the pole guard holds to more points than the division gives". Row: a face with a pole side and a coordinate-line rim where exactly one division line falls in the pole side's span (a sphere cap cut by a plane through a latitude, with the cap's pole side short).
