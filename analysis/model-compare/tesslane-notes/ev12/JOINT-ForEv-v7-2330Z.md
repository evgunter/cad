## For Ev

**Decision asked: two changes to `[mesh.sizing]`.** Add one sentence that makes a face's rims and its lattice share one division of the turn about the face's axis. Strike the lattice-node removal you signed on PR 8761 on 2026-12-14, because with the first in, no measured face needs it. Both designers recommend both (⟦likely | sure⟧).

**Terms.**
- A *rim* of a face is an edge of its boundary, of nonzero length, that runs round the face's axis of revolution: the circle at the top of a tube. A pole or an apex is not one.
- The mesh draws a rim as straight *chords* between *chord points*.
- A face's *lattice* is the grid of points the mesher lays inside it; its *columns* are its lines across the turn.
- A *fold* is a triangle wound against its face.
- A *run* is the faces that lay a lattice and are joined through shared rims.
- The *fold read* is the test that decides a triangle's winding. It cannot tell two points apart when they are closer than the rounding of their coordinates.
- The *removal* is PR 8761's rule: a lattice node that a fold joins to two boundary points is taken out and the face meshed again.

**Why.** A thin torus less a box refuses to mesh. A face's rims and its lattice each divide the same axis on their own, and on a thin tube three things then go wrong. A lattice line falls inside a rim chord's span, and the node on it is past the chord. Or a rim ends strictly between two lattice lines, and the end is past the edge joining the nodes either side. Or a rim ends inside another rim's chord, and the end is past that chord. In each case the triangle is a fold and no added point cures it. Built as signed, the removal meshes 2 of the 8 refusing cells it was written for, and it cures none of the three (the third has no lattice node to take out).

**Change 1.** Add to "Rim chords use the face's grid step", after its first paragraph:

> The rims of a face that lays a lattice, and that lattice, divide the turn about its axis as one: no line of the lattice falls inside a rim chord's span, and no end of a rim stands strictly between two neighbouring lines or inside another rim's chord span, where a triangle can be wound against the face. Today's means: the run's rims are divided once, at the finest step anything in its run asks, rims and lattices alike (a run being the lattice faces joined through shared rims), and every face of the run reads that one division in its own chart; each rim takes the division's points inside its arc, together with its own ends; a rim's end is a line of the lattice on every face of its run, and every rim of the run takes a chord point there; a rim that a floor holds to more chords than the division gives it (a loop is chorded to at least three points, and two edges between the same two vertices to two chords each) takes them on its own arc, and they are lines as its ends are; points the fold read (the read of `[mesh.winding]`) cannot tell apart are laid once, a rim's own end serving on that rim; and the lattice's columns are those points and those ends. Nothing in the division depends on the order faces or rims are visited. The lens cut (next) is applied after the division: a point it adds splits a chord and puts no lattice line inside either piece. Along the chart's other axis nothing is divided: an edge that holds the angle fixed keeps its own chords, and the lattice its own rows. A face with no such rim keeps its lattice's own columns.

Where several such points cannot be told apart, an end's coordinate is the one the face's edge through it holds, so two ends on one ruling are one; otherwise the least coordinate serves.

**Measured** (a probe, not the final code):
- every refusing cell meshes: 10 cells of one rim, 4 of two rims cut differently and 6 of a torus split along its inner equator and cut on one side, each at five tolerances from unbounded to 0.1 (100 runs, of which today's main meshes 28). With the division and no end lines 65 mesh; with end lines on every face of the run all 100 do. No one-rim or two-rim face takes a fold or correction round. ⟦Six of the thirty split-equator runs take one fold round on one face and then mesh: the sentence the clearance run decides.⟧ The thinnest tube (a fiftieth of the ring) and rim ends placed mid-step so as to fold mesh too, run at two tolerances;
- the split-equator torus folds across the shared rim with end lines on the rim's own face alone, which is why the ends are lines on every face of the run;
- on the mesh crate's test set and the sphere pole map no outcome changes: every face that meshes today still does, and the same cells refuse.

*What was not measured.* Every cell and every run above divides the turn about a face's axis of revolution, and the sentence claims only that. Along a chart's other axis a straight side has no lens to fold over; a meridian circle (the end of a pipe elbow) was argued harmless where the ring is much wider than the tube and was not run. It is left to a tracker row. ⟦k lattice faces on the test set have a curved edge that holds the angle fixed; none folds today.⟧ Dividing that axis too would come back to you as its own question.

**What it costs.**
- *Finer meshes.* A run is divided at its finest step; its rims' ends add lines, and a rim held to a minimum number of chords adds its own: 0.6% more triangles over the test set than today's main. Cones grow most: lattice cones by about 5%, and walked cones (which lay no lattice but share a rim with a face that does, and take that rim's points) by about 9%. The largest face goes from 4,604 triangles to 5,424; two small cone faces go from 2 to 4; none more than doubles. On small cut bodies the growth is larger: a thin torus cut twice goes from 134 triangles to 210 at coarse tolerances, and the largest on any control is 188 to 290; none doubles. It is the end lines: every rim's end is a line on every face of its run, so a body with several rims ending at different places pays for each on all of them. With the division and no end lines 65 of the 100 runs mesh; on one-rim bodies the end lines cost a constant 12 triangles. No body of the test set exercises the floor clause (a rim held to a minimum number of chords); the unit builds one.
- *Some very short chords.* Where a rim ends just beside a division point the piece between them is laid, however short, as long as the fold read can resolve it: ⟦63 rims of 1,993 on the test set carry a piece under a sixteenth of a step, the shortest about a hundred-billionth of a step⟧. Each adds a few thin triangles and no extra round. `[mesh.winding]` promises nothing about a triangle's shape ("a triangle may be thin").
- *It is wider than the need.* The fold happens only on a thin face where the normal leans along the axis at one of the triangle's corners. The rule binds every rim, because telling the cases apart is more code than one division, which `[mesh.sizing]` allows ("refines slightly past it"). The excess is largest on small cut bodies that already mesh today: up to half again on the ones above.
- *No tolerance is read.* Points closer than the fold read can resolve are laid once (⟦21 on the test set⟧). The mesh stays a function of the body and δ alone, as the design requires (checked at three ε on the sliver cells, bytes identical).

**Change 2. Strike the removal paragraph** ("A lattice node that a triangle wound against its face joins to two boundary points is taken out for good…", through "…keeps the cure at its centre."), with its code. You approved it a few hours before this was written, so plainly:
- in every cell measured, folding or not, the outcome was the same with the removal off, as signed, and widened to every lattice node of a fold; the cells that fold, fold under all three;
- under Change 1 every cell meshes with it off, and no face of the test set or the pole map needs it;
- where it still fires (sphere faces near a pole, 30 face meshings) the outcome is the same without it (39 cells mesh, 9 refuse, the same cells), and each of the 30 pays one more correction round for it.

After the strike every fold keeps the cure it had before PR 8761: a point added at its centre, and a typed refusal when the rounds run out.

**Checked against the chord cut also signed on PR 8761** (a point added where a boundary point stands in a chord's lens, on plane, cylinder and cone faces). It is untouched. The division is laid first and the cut after; a cut point splits a chord and puts no lattice line inside either piece. ⟦k cuts land on a divided rim over the test set.⟧

**Other ratified text edited in the same PR,** each to say that a rim in a run is counted on its run's division: "A count is the ceiling of a window over a step"; the first paragraph of "Rim chords use the face's grid step" (its per-edge pieces); the `MAX_ANGULAR_TURNS` note on what `turn_count` and `axis_count` count.

**What this revisits.** Fork 11 recorded "one chord count for both rims" as not chosen. This is that idea as one division for the run, reached because a lattice cannot stand at the chord ends of two rims that disagree.

**Left as tracker rows, not part of this decision:** the 9 pole-map cells that refuse today and still do; two box positions where the boolean panics; test rows that print a mesh's hash and pin nothing; the patch memo's key, which must hold a run's division; whether the fold exists on a meridian rim near the axis (a tight elbow, a spindle).

**Confidence.** The cause, all three shapes: sure (two predicted from one inequality and then measured; the third measured). Change 1 cures the row: sure on the cells ⟦as re-run⟧. Its cost elsewhere: measured on a probe, and the unit re-measures. The strike: sure. Both changes can be reversed. The text being changed is agent-written and was approved by you on PR 8761 ("this plan sounds good").
