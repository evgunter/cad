# Fork 12 — addendum 59: a fold the signed rule does not reach (2026-12-15)

The same for both of you. The implementer's two reports are below,
word for word; its figures.

## 1. The fold on tube 0.01 just past a sixteenth is not case 2

Tube 0.01, the end 0.076 of a step inside the division point, under a
sixteenth (the point is laid), δ 1e9. It meshes after one round, 144
triangles against main's 108.

- The node on the division point's line **in the row beside the rim
  is laid**, on both sides (45° and −45° round the tube).
- The node on that line **in the middle row is not laid**: the
  section edge's chord point there stands 2.802° from it and the box
  is 2.8125°.
- The first-attempt folds join that section point to two lattice
  nodes: the laid node on the division line in the first row, and
  the next column's node in the middle row. **No rim point is a
  corner.**
- The section edge does not cross the line; it ends on the rims
  0.076 of a step from it.

So case 2's trigger, as signed (the row beside a rim only), does not
fire here. Both of you wrote that a node unlaid in a deeper row "is
the clearance's ordinary work, the same on main". On this body it is
not the same on main: main divides the face's window and lays no
column there at all, and takes no round. From the dense sweep, on
tube 0.01 the rounds under a sixteenth run from 0.063 to 0.075 of a
step (4 to 14 of them); which of those cells are this shape and which
are case 2 is not yet known.

**What I ask of each of you:**

1. Is this inside what the fork owes, or outside it? It costs rounds
   and triangles that main does not spend, on a body main meshes
   clean; on the cells measured it does not refuse. Say what would
   make it a refusal (a thinner tube, a different row count) if you
   can compute it, so the implementer can look there.
2. If inside: does the agreed sentence in the clearance bullet
   already speak to it with its two limiting phrases removed ("the
   one beside a rim … that rim's"), or is it a different statement?
   If outside: what the tracker row says, and whether the question to
   Ev names it as a cost.
3. Anything you want in the implementer's count for it. It already
   plans a fourth bucket: a division line whose node is unlaid in a
   row not beside a rim, for a point of a non-crossing edge.

## 2. Two results that confirm

- **The band above a sixteenth at tube 0.001:** clean at 0.0624;
  refuses at 0.0627, 0.0630 and 0.0633; rounds at 0.0636; clean at
  0.064. B predicted about 0.0624 to 0.0633 before the sweep.
- **main's own refusal on the tube-0.001 body** (the end 0.5 and 0.9
  of a step inside): the first fold is two points of a rim and the
  node beside the rim on a column standing 0.099° (and 0.115°) inside
  that rim chord's span. It is this fork's first fault, and both arms
  mesh it.

---

## The implementer: the tube-0.01 fold (01:15Z)

(3) The tube-0.01 fold at gap 6e-2 rad (0.076 of a step), State 2, δ 1e9. Measured. It meshes after 1 round (144 triangles). CASE 2 DOES NOT REACH IT.
- 8v1's rows are −45°, 0° and 45°; its columns run −315 … −45. The rim 5v3 carries the division point B33 at −315° (90°), and its end B1 is at −318.438°.
- The node on the division line in the row beside the rim, (−315°, 45°), IS LAID (N12). So is (−315°, −45°) (N0).
- The node on the division line in the MIDDLE row, (−315°, 0°), is NOT laid. The section edge 13v1's chord point B18 (−317.802°, 0°) stands 2.802° from it, and the box is 45°/16 = 2.8125° in u. Its mirror (−45°, 0°) is dropped by B24 (−42.198°) in the same way.
- The first-attempt folds (4, mirrored):
  - N12 (−315°, 45°), B18 (−317.802°, 0°), N7 (−270°, 0°);
  - N0 (−315°, −45°), N7 (−270°, 0°), B18;
  - and the same pair at −45° with B24 and N11 (−90°, 0°).
- The corners' kinds: two lattice nodes (one on the division line at the first row, one a column further in the middle row) and a chord point of the section edge 13v1 at the middle row, whose own line is 2.8° outside the division line.
- 13v1 does not cross the −315° line anywhere (its u runs −318.44 → −317.80 → −318.44). It ends on the rims at −318.44, 3.44° (0.076 step) from the line.
- No rim point is a corner. The division point B33 on the rim is not in these triangles.

So at tube 0.01 the fold is your case (iii)'s shape, but in the MIDDLE row rather than beside a rim: a non-crossing edge's chord point within the clearance of an interior node on the division line. Case 2's trigger (the row beside the rim) does not fire, because that node is laid.
Inferred, not run: it folds because the dropped middle node leaves N12–B18–N7 spanning the column. The division line contributes the column, and the rim point is not involved.

Next: the count (three cases, plus this interior-row variant as a separate bucket), then the slanted cells, which are running.


## The implementer: the band, and main's own refusal (01:15Z)

(4) and (5), measured.

(5) State 2 at tube 0.001 (end inside), δ 1e9, fractions of the step:
- 0.0624: ok (dropped), 108;
- 0.0627: REFUSES;
- 0.0630: REFUSES;
- 0.0633: REFUSES;
- 0.0636: meshes after fold rounds (200 triangles; the first-attempt fold is reversed);
- 0.064: ok (140), no round.
So State 2's refusing band is (0.0625, ~0.0634) at this tube: dropped below the sixteenth, and refusing from just above it to about 0.0634.

(4) Main's own refusal, tube 0.001, face 5v1 (the torus face holding both rims, top 5v3 at v 90° and bottom 6v3 at v 270°; window about −337.5 … −22.5; rows 135°, 180°, 225°):
- End 0.5 step inside (c = cos 22.5°): main's columns are −292.599, −247.56, … (it divides the window into 7). The rim's chord points are at −292.5, −247.5, … (the chord pass). First fold: B10 (−292.500°, 270°, a rim chord point), B0 (−337.500°, 270°, the rim's end), N12 (−292.599°, 225°, the node beside the rim on column −292.599). The column stands 0.099° inside the rim chord B0–B10's span: "a column inside a rim chord's span".
- End 0.9 step inside (c 0.99692): first fold B13 (−154.929°, 270°, a rim chord point), N15 (−154.814°, 225°, a node beside the rim), B14 (−104.786°, 270°, a rim chord point). The column −154.814 sits 0.115° inside the chord B13–B14: the same shape.
- Both refuse after 18 rounds. State 2 and State 3 mesh both, because they lay the rim's points on the columns.

Next: the count, then the slanted cells, which are still running.
