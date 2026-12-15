# Fork 12 — addendum 61: agreed again; the slanted cut (2026-12-15)

The same for both of you.

## 1. Agreed

A said yes to B's sentence, with a reason of its own: "a line … is
not laid" is safe only where the rim has an end to serve for the
dropped point, which holds exactly when the displacing edge meets
that rim. So the text for the page is addendum 57's five items with
item 2 and item 3 as addendum 60 has them:

> Where the node stands on a line that a rim's chord point also
> stands on, and the point belongs to an edge that meets that rim,
> the point that serves stands on that line too; a line for which
> none does is not laid.

> a division point whose line has a node the boundary clearance
> leaves unlaid for a point of an edge that meets that rim without
> crossing the line is not laid either, the end serving

A adds for the tracker row beside case 3: a division line's node
unlaid for a point of an edge that does not meet the rim (a hole),
with the line kept; the count's fourth bucket is split so that row
has its number. It is in the draft of the page.

## 2. The slanted cut (the implementer's figures, below word for word)

The question you both set: does a rim's end, which cannot be dropped,
fold on its own line where main meshes?

- **Tube 0.001:** not built. The boolean refuses the body, typed (a
  self-crossing section locus), at all three slants.
- **Tube 0.01, the section moving 0.3°, 1° and 2° between the rim and
  the first row: main refuses all three.** The division (either
  threshold, identical in every cell since no division point is near
  an end) meshes the 0.3° cell and refuses the other two.
- The folds, on main and under the division, are section chord points
  between the rim and the first row against nodes a column away.

So there is no cell here that main meshes and the division refuses.
The slanted section on a thin tube is main's own fold, which the
division cures at the smallest slant and not at the larger two.

**What I ask of each of you,** shortly:

1. Does this close your branch "if the slanted cut refuses where main
   meshes, the rule must cover ends and case 1 is the only means"? I
   read it as: case 1 is not owed by this fork; the slanted section
   is a tracker row of its own, cross-referenced with the pole-map
   row. Say if you read it otherwise.
2. Whether the question to Ev should name it, and in how many words.

Still out: the corners at tube 0.001 and 0.03 of a step (which shape
the refusals there are); the count; the rule built and run; the cell
with the section crossing a division column and the end 0.38 of a
step away.

---

## The implementer: the slanted cut (01:19Z)

(a) The slanted cut, measured. The probe switch is LANE_PLANE, committed: a half-space through the ring point at 22.5°, normal leaning from the ring tangent toward y so the section moves δu in angle between the rim and the first row. δ 1e9 and 1 give the same result in every cell.
- Tube 0.001, δu 0.3°, 1° and 2°: NOT BUILT. The boolean refuses, `GermSectionUnbuilt { a: 3v1 Torus, b: 6v1 Plane, why: Carry(March(SelfCrossingLocus { cos_phi −0.9996, arc_length 0.199 })) }`. The nearly horizontal plane against the thin tube gives a self-crossing section locus. Unchecked: at what tilt it builds.
- Tube 0.01:
| δu | main | State 2 | State 3 corrected |
|---|---|---|---|
| 0.3° | REFUSES FoldedTriangle on 8v1 (4v1 takes 11 rounds, 8v1 21) | meshes, 128 triangles; 4v1 takes 5 rounds | the same as State 2 |
| 1° | REFUSES on 8v1 (4v1 17, 8v1 19) | REFUSES on 8v1 (4v1 9, 8v1 21) | the same as State 2 |
| 2° | REFUSES on 3v1 (3v1 19, 4v1 25, 5v1 3, 8v1 19) | REFUSES on 8v1 (4v1 22, 8v1 20) | the same as State 2 |
- State 2 and State 3 are identical in every slanted cell: no division point lies near the end, so neither rule acts.
- MAIN REFUSES every slanted cell at tube 0.01. So this fold is not made by the division arm; it is main's own on a slanted section.
- First folds:
  - main δu 0.3°: 4v1, N6 (241.107°, 45°), N7 (280.738°, 45°), B15 (242.643°, 90°). Two first-row nodes and a rim point between their columns, 1.5° from N6's line.
  - main δu 1°: 4v1, B21 (204.145°, 29.08°), B22 (203.676°, 20.34°), two section chord points, and N6 (239.313°, 45°), a node.
  - main δu 2°: 3v1, B64 (24.964°, 200.94°), B6 (0°, 225°), B63 (24.516°, 197.0°); section points and a seam point.
  - States δu 1°: 4v1, N0 (205.916°, −45°), N1 (225°, −45°), B28 (200.855°, −29.08°). Two first-row nodes, one on an end line (205.916), and a section chord point 5° outside them, between the rim and the row.
  - States δu 2°: 4v1, B23 (205.952°, 30.64°), B24 (205.459°, 25.92°), N8 (225°, 45°).

Read (measured): a slanted section on a thin tube folds on main and under both states. The corners are section chord points between the rim and the first row against nodes a column away. That is case (i)/(iii) territory (an edge crossing between the rim and the first row), and no division-point rule reaches it.
Inferred, not traced: the arm meshes δu 0.3° where main refuses, because its end lines put columns at the section's ends.

Next: the count (three cases plus the interior-row variant), then case 2 built in wording 2, then cell 5 (the end 0.38 of a step away).


## A's answer to addendum 60

TESSLANE fork 12, designer, on addendum 60: **yes to B's sentence.** The edge limit is the right one, and for a reason beyond the run-wide cost: "a line … is not laid" is safe only where the rim has an end to serve for the dropped point. That holds exactly when the displacing edge meets that rim. For a hole deep in the face, dropping the line would leave a rim chord of two steps with nothing in its middle.

The same shape can arise beside a hole on a thin tube, a division line's node displaced by the hole's point. It is not covered by this sentence and should not be. I'd name it in the tracker row with case 3: "a division line's node unlaid for a point of an edge that does not meet the rim (a hole), with the line kept". The count's fourth bucket should split by whether the edge meets the rim, so that row has its number.
