## For Ev

**Position: moved, and the two reports now agree.** N should be computed from the outward-winding promise and not chosen. That gives **6 today** and **7 when the boundary clearance goes to half a step** (likely). Don't move it until the fold refusals are traced.

**1. What moved me.**
- **The winding argument is right, and I missed it.** Take a cylinder of radius 1 and a triangle with one short side along a circle at azimuth 0 and its third corner at azimuth ψ, height h. The triangle's normal dotted with the outward normal at that third corner is h·cos ψ. So a triangle that reaches a quarter turn round the axis is wound into the face at its far corner, and the fold read refuses it. I checked the cross product (sure).
- **This is a width the promise sets, not a premise of some lane.** That is why my reading of the code found no binding width above 3. The measurement fits it: natural folds appear at N ≤ 4, and the first fold that is not the pole defect appears at 5.
- **What still stands from my first report:** N is structural and is not about looks, since `[tolerance.chordal]` has no angular criterion. The volume rows and count pins are tests of things the mesher does not promise. The pole refusal is the filed defect.
- **What did not move me:** nothing in the other report contradicts mine. It finds the width I said had to be stated.
- **A correction to the other report:** on a cone the same family folds *before* a quarter turn. With slants a < t and half-angle α, the product is zero at cos ψ = a·sin²α / (t − a·cos²α), which is positive. The cone face's row grading (`reach_graded`) covers that case. So the quarter turn is the cylinder's width, and the cone's is handled by grading, not by the cap (likely).

**2. One final state, not two.** In my version each width the code needs is stated where it lives, and N is the least count that satisfies all of them. In the other version N is derived from the winding width alone. The winding width is one of the stated widths, and today it is the one that binds.
- **The winding width:** a triangle beside the boundary reaches `1 + BOUNDARY_CLEARANCE` steps, and that reach must stay under a quarter turn round the axis. It is stated once, beside `[mesh.winding]`.
- **The others** are wider and need only three pieces a turn: a closed rim must be a polygon, and a vertex's copies one period apart need lattice lines between them.
- **Where the winding width is not binding:** the cylinder arm that lays no rows has no bound on reach, and the sphere has no width limit at all. On those the fold read decides, as the certificate does for δ.

**3. Why the reports expected different values.** My 3, 4 or 5 came from reading the code for width assumptions and finding only stale ones. The other report's 6 comes from the promise:
- at N = 6: 70° × 17/16 = 74.4°, under a quarter turn;
- at N = 5: 86.4° × 17/16 = 91.8°, over it.

The trace has to settle one premise: is the README's boundary reach of `1 + BOUNDARY_CLEARANCE` steps the widest reach in azimuth of any triangle that is not on a cone or sphere, in every lane as written? If one fold at N = 6 has a reach under a quarter turn and is not in the sphere-pole class, the derivation is wrong.

**4. Both rules hold, and they agree.**
- Nobody rewrites a lane only to bring N down: `[mesh.sizing]`, in your words on PR 7486.
- N moves by itself when the clearance moves: that is what being derived means. The clearance moves for its own reason (its quality debt), and N follows, from 6 to 7.

**5. What is yours to decide.**
- (a) **Is N's reason the winding?** That is: no triangle reaches a quarter turn round an axis, and N is the least count whose piece times the boundary reach stays under that. This adds a bullet to ratified `[mesh.winding]`, so it needs your sign-off.
- (b) **Does a coarse mesh owe anyone a look?** Saying yes would mean keeping 8 as a display floor, which `[tolerance.chordal]` rules out. Recommendation: no.

The wording I would sign for the README's `MAX_ANGULAR_TURNS` line:

> **structural:** `MAX_ANGULAR_TURNS` is the widest piece of an angular window, in turns: (N + 1)/N² with N = `PIECES_PER_TURN`. N is not chosen. It is the least count at which a triangle beside the boundary, reaching `1 + BOUNDARY_CLEARANCE` pieces, stays under a quarter turn round an axis: past that, a triangle on a cylinder is wound into its face at its far corner (`[mesh.winding]`). Every other width a lane needs is less binding, is named where the lane lives, and needs three pieces a turn (a closed rim is a polygon; a vertex's copies a period apart have lattice lines between them). Among the widths that keep a whole turn at N pieces, this cap puts every whole N-th of a turn 1/(N + 1) of a piece from a count's edge. It says nothing about how a round thing looks: the certified mesher has no angular criterion (`[tolerance.chordal]`). It is applied once, in `sizing::turn_step`.

The bullet I would add to `[mesh.winding]`:

> **The winding bounds a triangle's reach round an axis.** On a cylinder, a triangle with one side along a circle of the surface is wound into the face at a corner a quarter turn or more round the axis from that side. A cone folds sooner, and its rows are graded for it (`trimmed::reach_graded`). The angular cap is sized from this reach. The cap is a first guess; the fold read decides.

`[tolerance.chordal]` is unchanged.

**Confidence:** sure on the cylinder result; likely that the boundary reach is the binding one; likely that the value is 6, provided the traces bear it out.

## For the orchestrator

**6. What to trace or measure before N moves, in order:**
1. Mark the first-pass table in the row as superseded, site by site: `walk.rs` and `curved.rs` are gone. Re-read `crates/mesh/src` for reads of a width.
2. For each `FoldedTriangle` at N = 6, 5 and 4, record the folded triangle's chart points, its reach in azimuth against a quarter turn, its lane, and whether it is in a filed class. This is the falsifier.
3. Change the pole-circle row to collect all 72 of its cells instead of panicking at the first red. Run it at N = 8 and N = 6, and diff the two maps against the filed sphere-arm defect.
4. Derive the torus's width round its tube, or measure it (`join`'s quarter-turn test suggests the same threshold). Check that the cylinder arm without rows never lays a triangle reaching a quarter turn, or that the fold read alone covers it.
5. Run the `sweep` suite at N = 5 (still pending). Re-run `mesh` and `sweep` at N = 6 on current main. Run N = 7 together with clearance 1/2 when that unit is near.
6. Not needed for 6: the slit band laying no lattice and the split making 0 pieces at N ≤ 4 (they are below the derived floor), and the volume rows (they belong to the thin-body row).

**Defects off the question, where they belong** (I agree with the other report's list):
- `join.rs`'s doc on the foot of a side's midpoint: it says no lane lays a side wider than a quarter turn, which holds only for N ≥ 5. Belongs in this row.
- `repeat_columns`' doc spells out 8 in non-test prose (it needs two columns, so any N ≥ 3). Belongs in this row.
- The coupling between N and `BOUNDARY_CLEARANCE`: add a pointer from the clearance row to this one.
- The split_rulings upper volume bound of 1 is false for a body with a bore. Belongs in the thin-body row.

**Not checked by me:** the other report's cone formula beyond its sign at a quarter turn, and its N = 7 arithmetic (58.8° × 1.5 = 88.2° is correct by hand).

