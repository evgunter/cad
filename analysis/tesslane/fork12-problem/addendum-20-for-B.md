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

TESSLANE fork 12, designer, on addendum 18. (Read addendum-18.md. Nothing run.) My state (a), one division plus the removal as signed, is refuted, and I withdraw it. The other designer's order, (c) then (b), was right.

## 1. The text: yes, with one change in the end rule (see 3)
I hold (c) over (b). Under (c), the face across a rim gets a chord point at another face's end coordinate with no lattice line through it. Under (b) it gets the line too. That is the one thing (c) leaves possible that (b) does not, and §2 says whether it is safe.

## 2. The face across the rim: safe on these cells, no argument I can stand behind
The mirror fold's sign depends on the normals at the point and at the row's nodes: it folded at the inner equator, where the normal is horizontal. The point (c) adds to the neighbour lies on that neighbour's rim at the rim's own v. On the two-rim body that is the outer half's top or bottom circle, where the normal is axial. The plain rim-to-row strip there is the ordinary case, and it meshes at every tube measured. A point standing mid-span on that rim has not been shown safe by any argument I can complete. It has been shown only by the mid-step cells meshing under (c) at tubes 0.05 and 0.02.

**Cells to build:**
- **The mid-step cells at tubes 0.01 and 0.005**, under (c) and (b). The neighbour to read is the outer face 2v5, with the imported point at the middle of its rim's step.
- **A neighbour across a meridian rim:** a torus split by two half-planes through the axis, plus the box, so that an inner-half face's arc end is imported onto a meridian rim shared with another inner-half face, at mid-step of the v division, thin tube.
- **The choice:** if (c) folds a neighbour where (b) does not, take (b).

## 3. Ends meeting as lines: it needs a word
Under (c), ends are lines, so two ends of a face's rims a rounding apart become two lines a rounding apart. That is the pipe's π/2 pair, 8v1 and 18v1, both rims of face 8v3: a column cell one ulp wide, which comes back `UnresolvedWinding`. The end rule as worded compares an end with a division point only. The fewest words that cover both cases: replace "a division point that the fold read cannot tell from a rim's end is not laid, and the end serves" with

> **of two of these points that the fold read cannot tell apart, only one is laid: an end before a division point**

and leave which of two ends serves to the unit, by keys. The other end stays its rim's chord end, standing within resolution of the line, which the guarantee already admits.

## 4. The removal: strike is now the recommendation
- Off, signed and wide gave identical outcomes in every cell, folding and not.
- The signed removal fires on none of the folds that matter: one has two nodes and a boundary point.
- Under (c) every cell meshes with removal off.

Subject only to the ci set and the pole map under (c). If it is kept, the face that needs it must come from that run. I know of none.

## 5. What the ci run under (c) must show
- outcomes no worse than baseline, per face;
- the list of faces that mesh only with removal: empty;
- no fold round rising; no correction round reaching 4 or rising by 2 on any face;
- triangles: total growth ≤ 25%, no face over 2×, by surface kind, walked faces included;
- origin mismatches 0 after the fix, and loops where two routes give different offsets counted;
- the seam-weld duplicate traced and green;
- the end rule as in 3:
  - bitwise-on, one-ulp-off, and 1e-9°, 1e-6°, 1e-3° pieces mesh;
  - each laid sliver's corner dots reported;
  - the same cells at two ε, bytes identical;
  - scaled ×1e3 and translated by 1e6, with no cell turning from meshing to refusing;
- how many ends meet ends or division points within resolution;
- #678's body under the division (`repeat_columns`), and the pole map identical under off;
- the §2 neighbour cells.

**Sends it back:**
- any outcome worse;
- a face that meshes only with removal;
- growth past the bounds;
- a sliver cell failing;
- a loop disagreeing by more than resolution;
- the seam-weld duplicate not being the end rule's case;
- a neighbour folding under both (c) and (b).

## 6. For Ev

**Decision asked: two changes to `[mesh.sizing]`.**
1. Add one sentence making a face's rims and its lattice share one division of the axis they run along.
2. Strike the lattice-node removal you signed on PR 8761 today, because once they share it no measured face needs it.

(likely; ⟦sure once the test-set run reports⟧)

**Terms.**
- A *rim* is an edge of a face, of nonzero length, that runs along one axis of the face's chart, holding the other coordinate fixed: a circle of a torus or cylinder.
- The mesh draws a rim as straight *chords* between *chord points*.
- The *lattice* is the grid of points the mesher lays inside a face, and its *lines* across an axis are its columns.
- A *fold* is a triangle wound against its face.
- A *run* is the set of lattice faces joined through shared rims.

**Why.** A thin torus less a box refused to mesh. The lattice's columns were spaced over the face's width and the rim's chords over the rim, independently. So a lattice point could stand inside a chord's span, or a rim's end could stand between two columns. On a thin tube either one makes a fold. The removal you signed meshed 2 of the 8 refusing cells it was written for, and it cures neither kind of fold.

**Change 1.** Add to "Rim chords use the face's grid step":
> The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, and no end of a rim stands between two of the lattice's lines, where a triangle can be wound against the face. Today's means: the run's rims are divided once, at the finest step anything in its run asks, rims and lattices alike (a run being the lattice faces joined through shared rims), and every face of the run reads that one division in its own chart; each rim takes the division's points inside its arc, together with its own ends; on its own face a rim's end is a line of the lattice too, and that face's other rims along the axis take a chord point there; of two of these points that the fold read cannot tell apart, only one is laid, an end before a division point; and the lattice's lines across that axis are those points and those ends. A face with no such rim keeps its lattice's own columns.

**Measured** (a probe, not the final code):
- every refusing cell meshes, with no fold, removal or correction round: 10 cells of one rim, 6 of two rims including the thinnest (tube 0.02) and ends placed mid-step, at tolerances from unbounded to 0.1;
- on the test set and the sphere pole map: ⟦no outcome changes / the list⟧, with meshes ⟦p⟧% larger (at most ⟦×⟧ on a face).

The rule reads no tolerance: the mesh stays a function of the body and δ alone, as the design requires. ⟦k⟧ rim ends on the test set fall within rounding of another point and are laid once.

**Where it is needed.** Only where the face's normal leans out of the rim's plane: a torus away from its equators, a cone, a sphere latitude. The rule applies to every rim because telling these apart is more code than one division.

**Other text the change touches:**
- "A count is the ceiling of a window over a step": a run's rims are counted on its division.
- The chord schedule's paragraph: such a rim takes its run's division.
- `MAX_ANGULAR_TURNS`' note on what `turn_count` and `axis_count` count.

A face in a run can be meshed finer than its own tolerance needs, up to its run's finest step: the opening paragraph's "refines slightly past it".

**Change 2: strike the removal paragraph** ("A lattice node that a triangle wound against its face joins to two boundary points is taken out for good…"), with its code. In every cell measured, folding or not, the outcome was the same with the removal off, as signed, and widened to every lattice node of a fold. Under Change 1 every cell meshes with it off ⟦and no face of the test set or pole map needs it⟧. Where it still fires (the pole map, 30 face meshings) it changes no outcome and costs one extra δ correction round each time. After the strike every fold keeps the cure it had before PR 8761: a point added at its centre, and a typed refusal when the rounds run out.

**Checked against the chord cut also signed on PR 8761** (a point added where a boundary point stands in a chord's lens): the division is laid first and the cut after. A cut point splits a chord and puts no line inside either piece. ⟦k⟧ cuts land on such rims.

**Confidence:**
- The cause: sure (measured, both kinds of fold).
- Change 1 cures the row: sure on the cells.
- Its cost elsewhere: ⟦measured⟧.
- The strike: ⟦sure / likely⟧.

Both changes can be reversed. The text being changed is agent-written and was approved by you on PR 8761 ("this plan sounds good").


---

## The other designer on addendum 19, word for word

TESSLANE fork 12, designer, second message on addendum 19 (my addendum-18 reply already went). Nothing run.

## 1. Two ends: the wording I sent covers it; which end serves is decided by identity first, then by keys
My addendum-18 reply already replaced the end rule with "of two of these points that the fold read cannot tell apart, only one is laid, an end before a division point". That covers two ends. Which of two ends serves, independent of visit order:
- **First, by identity.** Where a u-holding edge of the face joins an end (a ruling, the seam), the face reads that end's u from the edge. The trace shows 8v1's end equals the π/2 ruling's u bitwise and 18v1's pcurve end is one ulp off. Read from the ruling, both ends are one value, so there is one line, and the other rim needs no chord point there, because its end *is* that point.
- **Only where no such edge joins them:** the end of the edge with the lesser key serves.

Means for the unit:
> an end's u on a face is the u the face's u-holding edge through it holds, where one does

This is identity 1, revived because ends are now lines. The sentence keeps its wording.

## 2. A floor stands as a count on its own rim, never as a step for the run
A floor (`short_loop_floors`, `coincident_end_floors`) keeps a short loop a polygon of positive area. It asks a number of chords on that rim, not a step. Turning that count into a step is exactly the short-arc inflation both of us struck.

So the final state:
- **n** is the turn over the finest *step* asked in the run: every lattice's step and every rim's own step from its sides' asks (the "rims and lattices alike" of the text, which the arm does not yet read).
- **A floor** is then applied to its rim alone. If the division gives the rim fewer chords than its floor, the rim's arc takes the further points the floor asks, and those points are treated as its ends are: lines on its own face, with that face's other rims taking a chord point there.

One clause in today's means:
> a rim that a floor holds to more chords than the division gives it takes them on its own arc, and they are lines of its own face, as its ends are

**Ask the lane** to split the 60 rims into those short of a step their sides asked, which the arm's fix cures, and those short of a floor, which the clause above cures. Then re-run.

Separately, **cones laying fewer triangles** is the same defect: a rim with fewer chords than its own face's step breaks "each boundary chord … spans at most one lattice step". That is no saving to report, and it is re-read after the fix.

## 3. The rounds
- **The wide tilted cylinder** (corrections 0 → 1, one meshing): within my bounds. It is one line in the PR body, not in For Ev.
- **The spindle-sheet face** (`survives_near_axis_vertex_arc_endpoint` 4v1: corrections 0 → 2, triangles 400 → 604, ×1.51) **meets the threshold I fixed in round 7** (a rise of 2 or more on a face scopes that surface out). So I would not send it to Ev until it is traced. I want to know:
  - whether that face's n was set by a neighbour (its columns then sit off its own cell bound's step);
  - whether a division point lands near the axis vertex;
  - whether it is one of the 60 rims.

  The outcomes:
  - **A neighbour-set step or a short rim:** the §2 fixes cure it.
  - **Near the axis vertex:** that is the definition of a rim (nonzero length, not a singular point) to check there.
  - **Neither:** spindle sheets are scoped out of the sentence by a measurement, said as one.

## For Ev
Unchanged from my addendum-18 version except:
- Change 1's means gains the floor clause from §2.
- The test-set brackets wait on the corrected n (steps from rims as well as lattices, floors per rim) and the spindle-sheet trace.

