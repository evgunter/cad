TESSLANE fork 12, designer: round 8, changes only after addendum 10 (my round 8 reply to items 1–5 was sent before it). Read addendum-10.md only. Nothing run.

## A second control went the other way, and the brief does not name it
M-b had r 0.1 c 0.95 (face 1v7) meshing at all five δ with one-rim columns. This run has it refusing at δ ≥ 0.2 with 18 fold rounds, "as on main". So this run lost a cell M-b meshed. M-c had that cell meshing under the signed removal at 1e9, 1, 0.5 and 0.2. Both this cell and the two-rim r 0.05 c 0.8 bear on the strike: if either meshes under columns + cut with removal on and refuses with it off, that is a face that needs removal in the final state, and the branch is KEEP. The same goes for the lane's "δ row, which needs the removal", which is red in this run with removal off.

**Blocking run R3:** columns + cut, removal signed and wide, on r 0.1 c 0.95, two-rim r 0.05 c 0.8, and the lane's δ row's body, at δ 1e9, 1, 0.3, 0.2 and 0.1. Outcome and rounds per face.
- If none meshes only with removal: STRIKE stands.
- If one does: KEEP (wide), unless R4 below shows the fold is the probe's.

## 6. What this run supports, by my round 7 rule
**Neither scope yet.** Outcomes are clean on the ci set and the map, which is the necessary half. But the rule's evidence must come from faces where the rule acted, and it mostly didn't act:
- columns were laid from rims on 8 torus, 109 cylinder, 2 cone and 0 sphere meshings, with 127 torus and 267 sphere kept by the seam guard;
- the cut's rims sit mostly on walked faces, whose triangles are not logged.

The triangle bounds I set (no face over 2×, ci total ≤ 25%) pass where logged: cylinder at most 2.00, sphere 1.44, total +1.8%. But those are bounds on a sample that leaves out most of the cones and the walk.

**An improvement to the rule, prompted by the blind spot.** The cut's reason is lattice nodes under a chord's middle, and a walked face has no lattice nodes. So the cut should be read only from the rims of faces that lay a lattice. A walked face's rim takes points only where its edge is shared with such a face. That keeps the walk's meshes as they are unless a neighbour needs the points, and it aims the cost at where the reason holds. Sentence change: "The rims a face's lattice reads along one of its chart's axes, and that lattice, divide that axis as one: each such rim's chords are cut at the other such rims' chord points, …". I hold this unless R2 shows the narrower cut leaves a two-rim lattice face misaligned. It cannot, since that face's own rims are all cut.

**Runs I would not sign a scope without:**
- **R1: the seam guard lifted.** Rim columns on faces whose polygon holds one id at two u, composed with `repeat_columns`' #678 guard. Run on the ci set, the map and the controls, logging outcomes, rounds and triangles.
  - Clean on an arm: no seam exception for it.
  - A seam face regressing: the sentence carries the exception ("a face that sees one vertex at both ends of a period keeps its lattice's own columns") and a row, or that arm is scoped out.
  - Sphere then gets its first rim-column faces. A sphere face clean under R1 lets the sentence name it. A sphere face with none in the sets stays "not reached".
- **R2: walked faces logged (triangles, outcome)** under the cut as the probe has it, and under the narrowed cut above.
  - The walk within my bounds under the probe's cut: either cut is fine, and I'd still prefer the narrowed one.
  - Over the bounds: the narrowed cut is required.
  - Cones in particular: 40 of 66 meshings are cut, and none is logged.

**Scope from R1 to R3:**
- **GENERAL:** R1 clean on torus, cylinder and cone; R2 within bounds; R3 shows no need for removal.
- **TORUS:** the torus clean, and another arm regressing in R1 or over the bounds in R2 (under the narrowed cut).
- **WITHDRAW** (the one-rim sentence with the removal kept wide): the torus itself regresses in R1, or R3 shows a torus face that needs removal and the fix isn't a probe defect.

## 7. The two-rim body under four coaxial rims
The rim the probe added is a real rim by the rule's definition. On the inner face, the brick's y = 0 plane meets the tube on the inner equator (v 180°), which is a coordinate line holding v. So including it is the rule as written, not a misreading, unless the probe also took the y = 0 *section* where it is not a coordinate line.

**It may be evidence about the rule's guarantee.** My argument that a node at a chord end's azimuth never folds used ρ < R, which holds because the v 90° and 270° rims are the face's farthest points from the axis. The inner equator is the face's *nearest* line to the axis. Nodes beside a chord of that rim have ρ > R − r, so at a chord end's azimuth they still lie past that chord's line seen down the axis. Whether that is the fold side for this face depends on the face's orientation there, which I have not computed. If it is, then aligning columns protects chords only on a rim where the face lies on the near side of the chord, and the sentence's "no node stands under a chord's middle, where a triangle on that chord can be wound against the face" claims the cure is complete where it is not. (unsure; this is the open point)

**What tells them apart: R4.** On two-rim r 0.05 c 0.8 and r 0.1 c 0.95 under the run, at δ 1, give the first folded triangle's corners, which boundary edge each boundary corner lies on (v 90° rim, v 180° rim, v 270° rim, or the section curve), and each node's column against the nearest chord point of every rim.
- **Probe defect:** a node standing inside some rim chord's span (a column missing).
- **Neither, a different fold:** the fold's chord is on the section curve (x = c), which is not a rim; main refuses there too, so it is a fold outside the rule's domain and its own row.
- **Evidence about the rule:** the fold's chord is the v 180° rim's, with its node at a chord-end azimuth. Then the sentence needs its claim limited to rims the face lies on the near side of, and the unit needs the cut not to import that rim's points where that harms. Plus one more run: the two-rim body with the cut reading only the v 90° and 270° rims, which is M-f′, already meshing.

## 8. The digest and byte rows
Anything resting on "every digest and byte pin passes" rests on nothing here: those faces' meshes moved and the rows still passed, so they don't pin these meshes. Their code did run, since the probe logged changed triangles inside those very tests. I drop that phrase from my For Ev ("every count and digest pin passes" goes). What my claims rest on: check_mesh, the winding and δ checks, the volume rows, and the probe's per-face log. Those ran on the changed code, by the same evidence. For the unit, not this fork: a row on what r1_probe_corpus_hashes and r2_byte_stability_report actually hash, since a byte-stability row that stays green while its body's mesh changes either pins a different δ or body, or is not doing its job.

## Changes to items 1–5 as I sent them
- Item 3 (where the cut acts): the "triangle bounds" now read from R2, not this run.
- Item 4 (guards): the seam guard is no longer an open count; it is R1, and it blocks.
- Item 5 (strike): it now depends on R3, not only on items 2–4.
- For the orchestrator, the order: R3 (it decides the branch), then R4 (it decides whether the sentence's claim holds), then R1 and R2 (scope).
