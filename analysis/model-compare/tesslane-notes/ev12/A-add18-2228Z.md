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

## For the orchestrator
- The memo gap (two identical faces in different runs sharing a patch) is a unit item: the key must hold the run's n. No fork figure rests on it.
- Filing: the byte probes that print and do not pin.
