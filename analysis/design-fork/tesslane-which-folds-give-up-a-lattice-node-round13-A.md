TESSLANE fork 12, designer, round 13. (Read round13-for-A.md; addendum 13 answered already. Nothing run.)

## 1. The end rule, by outcome
No, I do not put line-dropped first. Its gap past a rim's end can reach 2 steps, which breaks the angular cap, and the cap is structural (for winding) rather than something a few clean cells can vouch for. The other designer's own figures (60° to 73° on the row's cells, against a cap of 50.6°) make that concrete. ε reads a tolerance but breaks no structural rule. So, the one rule I sign:
- **Slivers mesh, line-dropped clean:** ε. A clean wide-gap cell does not repair a cap breach in principle.
- **Slivers mesh, line-dropped fails where the window runs past the end:** ε.
- **Slivers fail:** ε with a floor derived from the fold read's own resolution at that triangle (`normal_bound`). That is a crate quantity, not a fraction of a step, so it is not the clearance rule renamed. This holds if the floor makes the sliver cells mesh.
  - If no such floor does: line-dropped, if it is clean, with the cap breach stated in the PR body. Otherwise another round.
- **Both fail:** another round.

## 2. The wide removal
I sign the other designer's latest: condition (iii) is in (wide takes no more nodes than signed and raises no round count, on every face that meshes under both), with (i) and (ii) as before. Either version would do; this one closes it.

## For Ev

**Decision asked: two changes to `[mesh.sizing]`.**
1. **Add one sentence:** a face's rims and its lattice share one division of the axis they run along.
2. **Strike the lattice-node removal you signed on PR 8761 today.** Once they share it, no measured face needs the removal. (likely; ⟦sure once the run below reports⟧)

**Terms.**
- A *rim* is an edge of a face, of nonzero length, that runs along one axis of the face's chart, holding the other coordinate fixed: a circle of a torus or cylinder, along its angle. The mesh draws a rim as straight *chords* between *chord points*.
- The *lattice* is the grid of points the mesher lays inside a face; its *lines* across a rim's axis are its columns.
- A *fold* is a triangle wound against its face.
- A *run* is the set of lattice faces joined through shared rims around one axis.

**Why.** A thin torus less a box refused to mesh. On the inner half of a thin tube, a lattice point inside a rim chord's span, away from its ends, lies past the chord's straight line, and the triangle joining them folds. Today the columns are spaced over the face's width and the chords over the rim's, independently, so a column can stand inside a chord. The removal you signed meshed 2 of the 8 refusing cells it was written for.

**Change 1.** Add to "Rim chords use the face's grid step":
> The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: no line of the lattice falls inside a rim chord's span, where a triangle on that chord can be wound against the face. Today's means: the axis is divided once, from the chart's origin, at the largest count anything in its run asks, rims and lattices alike (a run being the lattice faces joined through shared rims); each rim takes that division's points inside its arc, together with its own ends, and the lattice's lines across that axis are its run's division points; ⟦an end within the body's tolerance ⟦or: the fold read's resolution⟧ of a division point serves as that point, which is not laid⟧. A face with no such rim keeps its lattice's own columns.

**Measured with it** (a probe, not the final code):
- every refusing cell meshes ⟦10 one-rim cells, 4 two-rim cells, the full-turn cell; 5 tolerances; no fold, removal or correction round⟧;
- over the mesh crate's test set and the sphere pole map, ⟦no outcome changes / the list⟧, and meshes grow ⟦p⟧% in triangles (at most ⟦×⟧ on one face);
- ⟦k⟧ rim ends were within the body's tolerance of a division point. This rule is a new reader of that existing tolerance.

**Where alignment is needed.** It is needed only where the face's normal along the rim leans out of the rim's plane: a torus off its equators, a cone, a sphere latitude. On a cylinder or an equator a point inside the span cannot fold. The rule applies to every rim because telling these cases apart is more code than one division.

**Other text the change touches:**
- "A count is the ceiling of a window over a step": a rim in a run is counted on its run's division.
- The chord schedule's paragraph: such a rim takes its run's division, not its own pieces.
- `MAX_ANGULAR_TURNS`'s note on what `turn_count` and `axis_count` count.
- The removal paragraph, struck as below.

A face in a run can be meshed finer than its own tolerance needs, up to its run's finest: the opening paragraph's "refines slightly past it".

**Change 2: strike the removal paragraph** ("A lattice node that a triangle wound against its face joins to two boundary points is taken out for good…"), with its code. With the division in, ⟦no face meshes with the removal and refuses without it⟧, at every tolerance tried. Where it still fires (the sphere pole map, 30 face meshings), the outcome is the same with it off, and each time it fires it costs one extra δ correction round. After the strike every fold keeps the cure it had before PR 8761: a point added at its centre, and a typed refusal when the rounds run out. ⟦If one face does need it: the removal stays, widened to every lattice node of a fold, which its own reason covers.⟧

**Checked against the chord cut also signed on PR 8761** (a point added to a chord where a boundary point stands in its lens): the division is laid first and the cut after. The cut's point splits a chord without putting a lattice line inside either piece. ⟦k⟧ cuts land on such rims.

**Confidence:**
- The cause: sure (measured).
- Change 1 cures the row: ⟦sure⟧.
- Its cost elsewhere: ⟦measured⟧.
- The strike: ⟦sure / likely⟧.

Both changes can be reversed. The text being changed is agent-written and was approved by you on PR 8761 ("this plan sounds good").

**Brackets that would send it back for another round:**
- any control refusing under the division;
- any test-set outcome worse;
- triangle growth beyond 25% in total or 2× on a face;
- the slivers failing with no derived floor that mends them;
- any face meshing only with the removal;
- the patch memo shown able to have served cached meshes;
- many lens-cut feet within tolerance of a division point.

## For the orchestrator
- The For Ev above assumes ε. If line-dropped is signed by the table in §1, the bracket in Change 1 becomes the clearance form, and the PR body states the cap breach.
- Addenda 3, 4, 7, 10 and 13 are all memo-dependent (the other designer's point). The lane's one-sentence statement on the memo should name them.
