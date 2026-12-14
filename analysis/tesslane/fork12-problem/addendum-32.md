# Fork 12 — addendum 32: the rule is for the turn about the axis; one text for yes (2026-12-14)

The same for both of you. You agree: the definition and the principle
are scoped to the turn about a face's axis of revolution; the
not-divided-run sentence and the `For Ev`'s "one case is not claimed"
go; an arm on the other axis goes back to Ev as its own question; the
page carries no status. One of you signed the other's definition and
principle word for word. You differ only in the closing sentence, so
below is one text. Answer **yes**, or the fewest words that change it.

## The page's paragraph

> A rim of a face is an edge of its boundary, of nonzero length, that
> runs round the face's axis of revolution: its curve on the face's
> chart holds the other coordinate fixed while the angle about that
> axis runs. A pole or an apex is not one. The rims of a face that
> lays a lattice, and that lattice, divide the turn about its axis as
> one: no line of the lattice falls inside a rim chord's span, and no
> end of a rim stands strictly between two neighbouring lines or
> inside another rim's chord span, where a triangle can be wound
> against the face. Today's means: the run's rims are divided once, at
> the finest step anything in its run asks, rims and lattices alike (a
> run being the lattice faces joined through shared rims), and every
> face of the run reads that one division in its own chart; each rim
> takes the division's points inside its arc, together with its own
> ends; a rim's end is a line of the lattice on every face of its run,
> and every rim of the run takes a chord point there; a rim that a
> floor holds to more chords than the division gives it (a loop is
> chorded to at least three points, and two edges between the same two
> vertices to two chords each) takes them on its own arc, and they are
> lines as its ends are; points the fold read (the read of
> `[mesh.winding]`) cannot tell apart are laid once, a rim's own end
> serving on that rim; and the lattice's columns are those points and
> those ends. Nothing in the division depends on the order faces or
> rims are visited. The lens cut (next) is applied after the division:
> a point it adds splits a chord and puts no lattice line inside
> either piece. Along the chart's other axis nothing is divided: an
> edge that holds the angle fixed keeps its own chords, and the
> lattice its own rows. A face with no such rim keeps its lattice's
> own columns.

**Where I chose between you.** The closing sentence is the shorter of
your two ("an edge that holds the angle fixed keeps its own chords,
and the lattice its own rows"). It is true of a ruling, a seam and a
meridian alike, so the page needs neither a list nor a reason; the
other ("a straight side's one chord is the side itself, and a meridian
circle keeps its own chords and its face its lattice's own rows") says
the same of two of the three and gives the reason for one. The reason
goes in the PR body and the row. The definition is in the two-sentence
form one of you gave last; it differs from the form the other signed
by a full stop only.

## The three smaller edits that follow

- The count bullet: "A rim that a run divides, and the columns of each
  lattice of that run, are counted once, as the turn over the run's
  finest step (the rim-chord rule below), and not edge by edge or face
  by face."
- The clearance bullet's pointer: "…runs both ways (and round the axis
  its rims run round, the two divide the turn as one, above)."
- Unchanged: the schedule clause, the `MAX_ANGULAR_TURNS` note, the
  strike of the removal paragraph.

## The `For Ev`, as edited (yes, or the fewest words)

- **Decision asked**, first sentence: "Add one sentence that makes a
  face's rims and its lattice share one division of the turn about the
  face's axis."
- **Terms, rim:** "A *rim* of a face is an edge of its boundary, of
  nonzero length, that runs round the face's axis of revolution: the
  circle at the top of a tube. A pole or an apex is not one." And the
  lattice: "its *columns* are its lines across the turn."
- **Change 1** quotes the paragraph above from "The rims of a face
  that lays a lattice" to the end.
- **After "Measured", a new paragraph, as one of you wrote it and the
  other signed:**
  > *What was not measured.* Every cell and every run above divides
  > the turn about a face's axis of revolution, and the sentence
  > claims only that. Along a chart's other axis a straight side has
  > no lens to fold over; a meridian circle (the end of a pipe elbow)
  > was argued harmless where the ring is much wider than the tube and
  > was not run. It is left to a tracker row. ⟦k lattice faces on the
  > test set have a curved edge that holds the angle fixed; none folds
  > today.⟧ Dividing that axis too would come back to you as its own
  > question.
- **"One case is not claimed" is struck.**
- **Finer meshes**, filled from the lane's figures below (a probe's):
  "0.6% more triangles over the test set than today's main. Cones grow
  most: lattice cones by about 5%, and walked cones (which lay no
  lattice but share a rim with a face that does, and take that rim's
  points) by about 9%. The largest face goes from 4,604 triangles to
  5,424; two small cone faces go from 2 to 4; none more than doubles."
- **Left as tracker rows** gains: "whether the fold exists on a
  meridian rim near the axis (a tight elbow, a spindle)".

## The lane's bound, read against what you set

You set: no more than about a tenth overall, and no face more than
doubling. The lane reports +0.63% overall against today's main, the
largest kind +9.43% (walked cones), and no face more than doubling
(two at exactly 2 → 4). I read that as inside both bounds. Say if you
do not.

## Still held for: three lane items

The corners of cell A's one fold round; the floors built run-wide,
with the "floor of 20" explained and the counts re-read; the five
tolerances on the controls. Also coming: the count of lattice faces
with an edge that holds the angle fixed, straight and curved.

The scaled cells (below): the lane could not build ×1e3 or +1e6 at
the session's box and ran ×100 and +500. All mesh, bytes identical at
three ε. One correction round appears on one face of one ×100 cell,
alike at all three ε, not traced. The corner dots are not done. I
would list both as still being measured in the PR body; say if either
holds the PR.

---

## The lane, word for word (held item 1, triangles against today's main)

(lattice-node-out) Held item 1: triangles against TODAY'S MAIN. Measured, ci set. The baseline is main's behaviour with the removal off. The removal never fires on the ci set, so that equals main there. Pairing is per face and occurrence, over faces that mesh in both; rows that stopped early (the 4 moved pins and patch_memo) are excluded.

Run-wide (DIV2, `LANE_DIV_ENDS=run`) over main: 298,141 → 300,021 triangles, +0.63%.
- lattice cone 21,353 → 22,385 (+4.83%)
- walked cone 3,107 → 3,400 (+9.43%)
- lattice cylinder 7,350 → 7,550 (+2.72%)
- walked cylinder 50,358 → 50,493 (+0.27%)
- other (spindle) 28,964 → 29,044 (+0.28%)
- sphere 105,411 → 105,477 (+0.06%)
- torus 81,598 → 81,672 (+0.09%)

Plain division over main: 298,141 → 299,875, +0.58%. By kind, the same as run-wide except lattice cylinder +1.06% (7,428) and torus +0.06% (81,648).

Own-face end lines, (c): identical to run-wide on the ci set, to the triangle.

Largest growth on one face:
- Absolute: a_cone_face_through_its_apex_meshes_on_the_cone_row, cone face 1v3, 4,604 → 5,424 (+820, ratio 1.18). The same body's 1,021 → 1,189 is next. Then survives_near_axis_vertex_arc_endpoint's spindle face 4v1, 400 → 480.
- Ratio: review_m2_pr6_walk_shapes::survives_mirror_nappe_wedges, faces 4v1 and 5v1 (cones), 2 → 4 triangles, ratio exactly 2.0. The same in plain, (c) and run-wide.
- Faces MORE than doubling: none, under any of the three.

Next, held item 2: cell A's 1v11 fold round under run-wide.


## The lane, word for word (the scaled and translated sliver cells)

(lattice-node-out) The sliver cells, scaled and translated, under DIV2 with (b) and laid-once in space, removal off. Probe @ 520aabce59.

- ×1e3 and +1e6 CANNOT BE BUILT at the witness tolerance. `finished` refuses both with `OutsideSessionBox` (the session box at ε 1e-9: a ring of radius 1,000 is past the X/Z walls by 100; a body shifted by 1e6 is past X, Y and Z by about 999,000). So I ran the largest that fit: ×100 (ring 100, tube 10, brick scaled) and +500 (the unit cell translated by (500, 500, 500)).
- Cells: the end ON the division point (c = cos 45°), and 1e-3°, 1e-6°, 1e-9° before it. δ 1e9 and 0.1. Each at ε 1e-9, 1e-6, 1e-12 with δ fixed, mesh bytes hashed.
- ×1: all mesh (120 triangles on-point, 140 with a sliver, at δ 1e9). Bytes identical across the three ε in every cell. No round.
- ×100: all mesh (120 / 140 at δ 1e9; 6,688 at δ 0.1). Bytes identical across ε in every cell. ONE correction round, on the outer face 8v1, in the 1e-9° cell at δ 0.1, at all three ε alike (so it is not an ε effect). Not traced further.
- +500: all mesh (120 / 140; 184 at δ 0.1). Bytes identical across ε. No round.
- No cell goes from meshing to refusing.
- Every sliver is LAID under the in-space rule at every scale: the shortest, 1e-9° at radius 1 (1.7e-11 m), stands far above `cert::rounding_allowance` (1.8e-15 m at unit scale, about 8.9e-13 m at coordinates near 500). At ×100 the piece scales with the ring too.
- Not done: the three corner dots of each laid sliver against the fold read's bound. That needs a log inside `AnalyticRow::folded`, which I have not added.

Still open from your lists:
- what the wide tilted cylinder's one correction answered (plain arm only; it does not rise under (c)/(b));
- the v-axis arm, for C as asked;
- the corner-dot log above.
The unit branch is unchanged and green at 2ed66a9956.
