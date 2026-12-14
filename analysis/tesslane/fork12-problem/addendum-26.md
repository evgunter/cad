# Fork 12 — addendum 26: the split-equator cell is read (2026-12-14)

The same for both of you. The lane's report is at the foot, word for
word; I have checked none of it. It is on a new build of the arm with
the count from every lattice and every rim edge's carrier, floors per
rim, the laid-once read in space and the walk from the face of least
key.

## What it says, in three lines

- **Plain (no end lines):** all 8 runs fold, on the cut inner quarter,
  boundary points only: two consecutive chord points of the uncut
  circle rim with the END of the other rim between them.
- **Own-face end lines:** that face meshes; all 8 runs fold instead on
  the OUTER quarter ACROSS the shared rim, on two chord points the
  rule imported onto that rim from the cut faces' ends, where the
  neighbour has no line.
- **Run-wide end lines:** all 8 runs mesh (222 and 218 triangles), one
  fold round on one face, no correction.

By the rule both of you wrote (own-face end lines stand unless they
fold a face across a shared rim where run-wide ones do not), the
bracket is **run-wide**. The notched pipe is green under all three by
the laid-once read.

## For yes, or the fewest words changed

1. **The clause.** "a rim's end is a line of the lattice on every face
   of its run, and every rim of the run takes a chord point there". Is
   the cell enough to fill it, or is a further cell owed first (the
   other two neighbour cells are not run yet)?
2. **Floor points under it.** The sentence says a floor's points "are
   lines as its ends are". With ends now lines on every face of the
   run, a floor's points are too, and the lane built them so ("extra
   lines on every face holding it"). Is that what you mean, or do a
   floor's points stay on the rim's own faces?
3. **The schedule clause, re-read as you both asked.** Under run-wide
   end lines a rim takes chord points at the division's points and at
   every end of every rim of its run. "is chorded by that division" no
   longer says that. Fewest words I can find: "A rim that a run
   divides is chorded as the next paragraph says, at a step no coarser
   than this schedule's, and not by this schedule."
4. **The `For Ev`.** The filled bracket under "Measured":
   "a torus split along its inner equator and cut on one side folds
   without end lines, folds across the shared rim with end lines on
   the rim's own face alone, and meshes with them on every face of the
   run (8 runs: two tubes, two cuts, two tolerances)". And the new
   cost item one of you wrote, which the other gave as a half-line:
   "*Some very short chords.* Where a rim ends just beside a division
   point the piece between them is laid, however short, as long as the
   fold read can resolve it: ⟦53 on the test set, the shortest about a
   hundred-billionth of a step⟧. Each adds a few thin triangles and no
   extra round. `[mesh.winding]` promises nothing about a triangle's
   shape ("a triangle may be thin")." (The page's sentence on shape is
   in `[mesh.winding]`, not `[mesh.sizing]`.)
5. **What run-wide costs** is now the figure that matters: every end
   in a run is a line on every face of it. The ci set and pole map
   under it are the lane's next report. Say now what would send it
   back, if anything beyond the bounds you already gave.

## The paragraph as the README draft now has it

> A rim of a face is an edge of its boundary, of nonzero length, whose
> curve on the face's chart holds one coordinate fixed while the other
> runs along an axis of the chart; a pole or an apex is not one. The
> rims a face's lattice reads along one of its chart's axes, and that
> lattice, divide that axis as one: no line of the lattice falls inside
> a rim chord's span, and no end of a rim stands strictly between two
> neighbouring lines, where a triangle can be wound against the face.
> Today's means: the run's rims are divided once, at the finest step
> anything in its run asks, rims and lattices alike (a run being the
> lattice faces joined through shared rims), and every face of the run
> reads that one division in its own chart; each rim takes the
> division's points inside its arc, together with its own ends; a rim's
> end is a line of the lattice on every face of its run, and every rim
> of the run takes a chord point there; a rim that a floor holds to more
> chords than the division gives it (a loop is chorded to at least three
> points, and two edges between the same two vertices to two chords
> each) takes them on its own arc, and they are lines as its ends are;
> points the fold read (the read of `[mesh.winding]`) cannot tell apart
> are laid once, a rim's own end serving on that rim; and the lattice's
> lines across that axis are those points and those ends. Nothing in the
> division depends on the order faces or rims are visited. A run whose
> faces cannot read one division alike (two routes to a face give
> offsets the fold read can tell apart) is not divided: its faces keep
> their lattices' own columns and its rims their own chords. The lens
> cut (next) is applied after the division: a point it adds splits a
> chord and puts no lattice line inside either piece. A face with no
> such rim keeps its lattice's own columns.

---

## The lane's report, word for word

(lattice-node-out) Consolidated items 1–3 built, with the pipe and cell A. Probe: new `lane_div2.rs` (`LANE_DIV2=1`, with `LANE_COLS=1 LANE_NOGUARD_SEAM=1`; ends variant `LANE_DIV_ENDS=face|run`), committed with this report. Removal off throughout.

As built (TRACED in my own code; nothing here is a reading of the kernel):
1. n = max over the run of every face's lattice count over a full turn on u (`AnalyticRow::axis_count(U, 2π, arm_steps(row, δ).0)`, after the angular cap) and every rim edge's carrier ask (`sizing::turn_count(2π, sagitta_step(δ, circle_radius))`). Every analytic face on a rim edge is in the run, so "every side" is covered by those two. A planar cap on the edge asks nothing of its own (`chords::rule_sides` reads only chart-lane faces); its circle's step is the carrier's.
2. Floors: a rim whose own count exceeds both its step ask over its span (carrier share, each face's lattice over the span) and what the division gives keeps its own interior points as extra lines on every face holding it (the end treatment). Logged as SHORT … floor, and the step-short ones as SHORT … step.
3. Laid once in space: each face's columns are the division (offset by the face's phase) ∪ its extras, clustered where |Δu| × the face's smallest rim radius ≤ `cert::rounding_allowance(face scale)`. A cluster's value is the u-holding edge's held u where an end there is joined by one, else the least u. Each rim edge takes every holding face's columns, mapped into its chart; a point within the same allowance IN SPACE of the rim's own end is not laid (the end serves); two laid points within it of each other are laid once.
   - Origin walk: from the run's face of least key, depth-first over shared rims, offsets read at each shared rim's first parameter. Every face reached twice is checked: a disagreement over the fold read's bound is counted (`route_disagree`).

THE NOTCHED PIPE: green under plain, (c) and (b), by the laid-once rule, the variant unchanged. In the body meshing that reaches the π/2 pair: one column cluster merged (8v1's start one ulp below π/2 and 18v1's end at π/2, one line), and one end served. route_disagree = 0 on the pipe.
The seam-weld row: green under all three.

CELL A (built, no existing split needed): a torus revolved from FOUR quarter-arcs, (1, −r) → (1 − r, 0) → (1, r) → (1 + r, 0), bulge tan(π/8). Its inner half is two faces, split along the inner equator (v 180° on this chart). Less the brick x ∈ (c, 2), y ∈ (0.3r, 2), z ∈ (−2, 2). Tubes 0.05 and 0.02. c = cos 22.5° (the cut circle's end mid-step), and c = ρ·cos 22.5° (the y = 0.3r arc's end mid-step). δ 1e9 and 1. n = 8 everywhere, set by the lattice.
- PLAIN arm: all 8 runs FOLD, on face 2v5, the inner quarter v 180°–270° the brick cuts (18–19 fold rounds).
  - First fold (r 0.05, c cos 22.5°): B2 (−360°, 270°) and B33 (−45°, 270°), consecutive chord points of the uncut circle rim 8v1 (one 45° chord), with B10 (−24.375°, 224.427°), the END VERTEX of the y = const arc 23v1 at the section x = c.
  - Boundary-only: no lattice node, and no line through −24.375°.
- (c) ends on own face: 2v5 now meshes. All 8 runs FOLD instead on face 3v1, the OUTER quarter v 0°–90°, ACROSS the shared rim 6v1 (20–31 fold rounds).
  - First fold: B45 (339.599°, 90°) and B44 (337.500°, 90°), two chord points on the shared rim 6v1 that (c) IMPORTED from the cut faces' ends (6v1 carries 20.401, 22.5, …, 337.5, 339.599), with B11 (0°, 45°), a point of the seam ruling 1v1.
  - 3v1 has no line at 337.5° or 339.6° (its columns are the 45° multiples), by construction of (c).
- (b) ends across the run: all 8 runs MESH (222 triangles at r 0.05, 218 at r 0.02). One fold round on 1v11 (outer lower quarter), no corrections.
- By the designers' decision rule ("(c) stands unless it folds a face ACROSS a shared rim where (b) does not"): (c) folds 3v1 across 6v1 and (b) does not. On this cell the rule selects (b).

Next: the ci set and pole map under plain / (c) / (b) on DIV2, with the 60 split (step-short / floor-short) from the SHORT log, route_disagree counts, the shortest pieces and the laid-once sites. Then the spindle face, the odd-n control, D (the one-rim ends), B and C, and `repeat_columns`' one cell.
