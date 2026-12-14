# Fork 12 — addendum 40: the two traces are in; the text for Ev, for one last yes (2026-12-14)

The same for both of you. Both traces you held on are at the foot,
word for word, unchecked by me. I read them as leaving every word of
the page paragraph alone and as filling the brackets as below. Say
**yes**, or the fewest words that would make it yes. If both say yes
the `[ev]` PR opens with this text.

## 1. What the traces say (the lane's words, my summary)

- **The pole map's 42 folding face runs (33 cured, 9 refused): not
  the other-axis shape.** No first fold has a chord of an
  angle-holding edge for a side. 30 are two chord points of the cut's
  own curve beside the pole (a curve on which both coordinates vary)
  with a lattice node of the row nearest the pole; 12 are two such
  chord points with the pole vertex. The seam appears only as the edge
  whose end is the pole. The lane calls it "the rim shape mirrored
  onto a curve neither coordinate holds".
- **The ×100 on-point cell's correction round is the wider box's
  price.** The wider box drops exactly four nodes, each 0.018° in u
  and 0.909° in v from a boundary point; the four triangles left
  beside them read 1.0421 δ and are mended at a side's middle. The
  ×100 1e-9° cell takes the same round with or without the wider box,
  same bytes. The on-point cell had no round before only because its
  window end stood one ulp from a division column, so the tightest gap,
  and with it every node's box, was about zero.
- **The lens cut on a divided rim** (the other lane's count, at the
  foot): over the test set one test puts a cut on a lattice face's rim
  about its axis, a pocketed cone, 12 cuts over three tolerances; the
  cut point stands at the pocket point's own angle, between division
  points, not on a lattice line.

Two things for the unit's row list follow, neither a word of the
page: a window end one ulp from a division column is laid as its own
column today (the "laid once" clause is what stops it; the unit pins
that cell); the pole map's 9 refusals get their own row, as a lattice
node past a chord of a curve that holds neither coordinate.

## 2. What changed in the text since version 7

- The top bracket "(likely | sure)" is dropped; the *Confidence*
  paragraph carries it. Say if you want a word there instead.
- *Measured*, first bullet: your agreed replacement for the six-runs
  bracket.
- *What was not measured*: designer A's wording, its last sentence
  filled by the trace on the lines designer B gave for this outcome.
- *Some very short chords*: the "close together" half-line. The count
  in it, and the "laid once" count, are an earlier probe's and are
  being re-taken on the final one; the brackets say so and will be
  filled or left saying so.
- The chord-cut paragraph: the count above, in place of its bracket.
- *Other ratified text edited*: the four words in the clearance
  bullet.
- *Left as tracker rows*: the pole-map row says what its folds are.
- *Confidence*: "sure on the 100 runs".

The PR body, outside this text, lists as still being measured: the
near-threshold slivers; that the scaled cells were run at ×100 and
+500 only; and it says every figure is a probe's and the unit
re-measures. The ×100 correction round is reported there as traced.

## 3. The text

## For Ev

**Decision asked: two changes to `[mesh.sizing]`.** Add one sentence that makes a face's rims and its lattice share one division of the turn about the face's axis. Strike the lattice-node removal you signed on PR 8761 on 2026-12-14, because with the first in, no measured face needs it. Both designers recommend both.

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
- every refusing cell meshes: 10 cells of one rim, 4 of two rims cut differently and 6 of a torus split along its inner equator and cut on one side, each at five tolerances from unbounded to 0.1 (100 runs, of which today's main meshes 28). With the division and no end lines 65 mesh; with end lines on every face of the run all 100 do. No run takes a fold or correction round. (The probe first read the lattice's boundary clearance from the tightest gap between crowded lines, and six split-equator runs then took one fold round each; read from the division's step, as the clearance bullet now says, none does.) The thinnest tube (a fiftieth of the ring) and rim ends placed mid-step so as to fold mesh too, run at two tolerances;
- the split-equator torus folds across the shared rim with end lines on the rim's own face alone, which is why the ends are lines on every face of the run;
- on the mesh crate's test set and the sphere pole map no outcome changes: every face that meshes today still does, and the same cells refuse.

*What was not measured.* Every cell and every run above divides the turn about a face's axis of revolution, and the sentence claims only that. Along a chart's other axis a straight side has no lens to fold over; a meridian circle (the end of a pipe elbow) was argued harmless where the ring is much wider than the tube and was not run. It is left to a tracker row. 114 lattice faces on the test set have a curved edge that holds the angle fixed, most of them a seam. Their rows are laid without reading that edge's chord points, and on 27 of the 155 such edges the two are out of step, no chord point standing on a row. All of them mesh today, 8 with rounds in tests built to take them. On the sphere pole map, 9 of 80 such face runs refuse today with a fold near the pole and 33 take fold rounds and mesh, all exactly as before this change. Traced, none of those 42 folds has a chord of the angle-holding edge for a side: each has a chord of the cut's own curve beside the pole, a curve that holds neither coordinate fixed, set against a node of the row below (30) or the pole itself (12). They are a tracker row of their own. Dividing that axis too would come back to you as its own question.

**What it costs.**
- *Finer meshes.* A run is divided at its finest step; its rims' ends add lines, and a rim held to a minimum number of chords adds its own: 0.6% more triangles over the test set than today's main. Cones grow most: lattice cones by about 5%, and walked cones (which lay no lattice but share a rim with a face that does, and take that rim's points) by about 9%. The largest face goes from 4,604 triangles to 5,424; two small cone faces go from 2 to 4; none more than doubles. On small cut bodies the growth is larger: a thin torus cut twice goes from 134 triangles to 210 at coarse tolerances, and the largest on any control is 188 to 290; none doubles. It is the end lines: every rim's end is a line on every face of its run, so a body with several rims ending at different places pays for each on all of them. With the division and no end lines 65 of the 100 runs mesh; on one-rim bodies the end lines cost a constant 12 triangles. No body of the test set exercises the floor clause (a rim held to a minimum number of chords); the unit builds one.
- *Some very short chords.* Where a rim ends just beside a division point the piece between them is laid, however short, as long as the fold read can resolve it: ⟦63 rims of 1,993 on the test set carry a piece under a sixteenth of a step, the shortest about a hundred-billionth of a step: an earlier probe's count, being re-taken on the final one⟧, and where several rims end close together their lines do too. Each adds a few thin triangles and no extra round. `[mesh.winding]` promises nothing about a triangle's shape ("a triangle may be thin").
- *It is wider than the need.* The fold happens only on a thin face where the normal leans along the axis at one of the triangle's corners. The rule binds every rim, because telling the cases apart is more code than one division, which `[mesh.sizing]` allows ("refines slightly past it"). The excess is largest on small cut bodies that already mesh today: up to half again on the ones above.
- *No tolerance is read.* Points closer than the fold read can resolve are laid once (⟦21 on the test set: an earlier probe's count, being re-taken⟧). The mesh stays a function of the body and δ alone, as the design requires (checked at three ε on the sliver cells, bytes identical).

**Change 2. Strike the removal paragraph** ("A lattice node that a triangle wound against its face joins to two boundary points is taken out for good…", through "…keeps the cure at its centre."), with its code. You approved it a few hours before this was written, so plainly:
- in every cell measured, folding or not, the outcome was the same with the removal off, as signed, and widened to every lattice node of a fold; the cells that fold, fold under all three;
- under Change 1 every cell meshes with it off, and no face of the test set or the pole map needs it;
- where it still fires (sphere faces near a pole, 30 face meshings) the outcome is the same without it (39 cells mesh, 9 refuse, the same cells), and each of the 30 pays one more correction round for it.

After the strike every fold keeps the cure it had before PR 8761: a point added at its centre, and a typed refusal when the rounds run out.

**Checked against the chord cut also signed on PR 8761** (a point added where a boundary point stands in a chord's lens, on plane, cylinder and cone faces). It is untouched. The division is laid first and the cut after; a cut point splits a chord and puts no lattice line inside either piece. Over the test set a cut lands on a divided rim in one test, a pocketed cone (12 cuts over three tolerances), at the pocket point's own angle, between two division points.

**Other ratified text edited in the same PR,** each to say that a rim in a run is counted on its run's division: "A count is the ceiling of a window over a step"; the first paragraph of "Rim chords use the face's grid step" (its per-edge pieces); the `MAX_ANGULAR_TURNS` note on what `turn_count` and `axis_count` count; and four words in "The lattice keeps clear of the boundary": a node's box is "of its own step (on a divided axis, the division's) each way".

**What this revisits.** Fork 11 recorded "one chord count for both rims" as not chosen. This is that idea as one division for the run, reached because a lattice cannot stand at the chord ends of two rims that disagree.

**Left as tracker rows, not part of this decision:** the 9 pole-map cells that refuse today and still do (a lattice node past a chord of a curve that holds neither coordinate, which this sentence does not reach); two box positions where the boolean panics; test rows that print a mesh's hash and pin nothing; the patch memo's key, which must hold a run's division; whether the fold exists on a meridian rim near the axis (a tight elbow, a spindle).

**Confidence.** The cause, all three shapes: sure (two predicted from one inequality and then measured; the third measured). Change 1 cures the row: sure on the 100 runs. Its cost elsewhere: measured on a probe, and the unit re-measures. The strike: sure. Both changes can be reversed. The text being changed is agent-written and was approved by you on PR 8761 ("this plan sounds good").


## The lane on the pole map and the x100 correction, word for word

Pole-map folds by kind, and the ×100 correction. Probe 8898fd5fe7. Main's sizing, removal off.

1. THE POLE MAP'S FOLDS: not the other-axis shape. None of the 42 first folds has a meridian chord for a side.
How I classified (measured): I read each face's trim polygon from the dump and split it into runs of one edge, with pole-row sides kept apart. A run is "holds the angle" if its u is constant off the pole, "holds v" if its v is constant, otherwise "general". A corner is a chord point of an edge when the polygon sides before and after it are both that edge.

Refusing cell, 1e-7 from the pole, a ∪ b, δ 0.02, face 5v1 (2304 FOLD lines). The first fold:
- N231 (187.826°, 75°): a lattice node on row 75, the row next to the pole;
- B138 (184.222°, 89.916°): a chord point of edge 10v1;
- B139 (183.520°, 89.930°): a chord point of edge 10v1;
- the chord side is B138–B139, a chord of 10v1.
10v1 is the section curve from b. Here it is "general": u and v both vary along it, and it runs into the pole.

Cured cell, 1e-3 from the pole, a ∪ b, δ 0.05 (12 folds, then it meshes). The first fold: B71 (206.735°, 89.609°) and B72 (205.077°, 89.684°), both chord points of 10v1 (general), and node N92 (216°, 67.5°); the chord side is B71–B72 of 10v1. At δ 0.02 it is the same shape: N240 (328.696°, 75°) with B35 and B36 on 10v1.

All 42 folding face runs (33 cured, 9 refused):
- 30: two chord points of the general section edge 10v1 (3v3's equivalent in b ∪ a), plus a lattice node on the row nearest the pole. The chord side is the 10v1 chord.
- 12: three boundary points: two 10v1 chord points and the pole vertex B0 (360°, 90°). B0 is where the seam meridian 1v1 meets the pole row. These are the 1e-7 cells at δ 0.2, 0.1 and 0.07, and some others. The chord side is again the 10v1 chord. The seam meridian appears only as the edge whose end is B0; it is never a chord side.
- With a meridian (angle-holding) chord as a side: 0. With a meridian's end between two rows as a corner: only as the pole vertex B0, in the 12 boundary-only folds.

Inferred, not measured: 10v1 runs at v ≥ 89.6° over a few degrees of u, so near the pole its chords are nearly v-holding. I have not measured that.

2. The ×100 on-point cell under LANE_CLEAR_DIV, face 8v1, δ 0.1:
- The one correction round reads 4 triangles over δ (a mirror quad), each at bound/δ = 1.0421. One is B207 (−311.5786°, 49.0909°), the interior node at (−308.5714°, 50°) and the interior node at (−311.5966°, 60°), corrected at its side's middle (−310.084°, 55°). The other three are its mirrors at ±v and at u −48.4214.
- The wider box drops exactly 4 nodes, (−311.5966°, ±50°) and (−48.4034°, ±50°). Each sits 0.018° in u and 0.909° in v from the boundary points B207/B219/B261/B249 on 13v1 and 18v1. The u box went from about 0 to 3.0252°/16 = 0.189°.
- Why today has no round (measured): 8v1's smallest column gap is about 0. The window end u0 = −315.00000000000006 sits one ulp from the division column −315, and the gaps count u0. So every node's u box is about 0, and those four nodes are laid.

The ×100 1e-9° cell (c 0.7071067811988888, δ 0.1):
- It still takes its one correction round, at the same four triangles (1.0421 δ) and the same four dropped nodes, with or without LANE_CLEAR_DIV. The bytes are identical (9ed2cf34b41ba6ee).
- There the end and the division point are laid once, so its smallest gap is already 3.0252°.
- So the on-point cell escaped the round today only because a one-ulp gap collapsed its clearance box. Under LANE_CLEAR_DIV it behaves like its 1e-9° neighbour.

3. Next: the near-threshold slivers.


## The chord-cut lane on cuts that land on a divided rim, word for word (its item 4)

4. Sibling fork's three questions (your 21:45 note; counter data, with (4)):
 (1) Yes, it can land on a coordinate-line rim. The counter logs the face kind and the carrier kind, not "coordinate line" as such. A circle carrier on a cone or cylinder face from a revolve is coaxial, so it is one. Telling them apart in general would need the face's chart row read at the edge (the stored pcurve being an iso/harmonic image at constant v), which the chord pass already holds; I did not wire that into the counter.
 (2) Genuine firings with (4), by face kind and carrier:
   - cone/circle (coordinate-line rims): 12 in a_ring_outside_its_face_refuses::a_pocket_in_a_cone_rim_chords_lens… (pocketed, so a lattice face); 13 on the shallow frustum probes (walked, no lattice).
   - cylinder/ellipse (not a coordinate line, and the cylinder arm lays no lattice): 8 in the oblique pocket row.
   - plane/circle (no lattice): 16, 48, 48 and 9 in the concave-arc hole, rim hole, disc probe and ring probe.
   - torus: none; it is not read.
   - ci set: the a_ring rows are the only ci-set firings.
   So exactly one test puts a cut on a lattice face's coordinate-line rim: the cone pocket, at δ 1e9, 1 and 0.1.
 (3) There the added point's axis coordinate is the foot's azimuth: the pocket point's own azimuth, anywhere between the two chord ends, not a lattice line. On the frustum the cut is at the small-rim point's azimuth, which is a chord end of the other rim. So on a walked face it lands where the other rim already has a point. On a lattice face it is arbitrary.
