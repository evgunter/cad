TESSLANE fork 12, designer, round 7. (Read addendum-7.md and round7-for-B.md only; nothing run.)

**1. Your reading is right.** Addendum 7 is the case in which I hold the other designer's final state: rims and lattice on one division, each rim cut at the face's other rims' chord points, the removal struck with its code. Two things in their round 6 answer I take: the rejection of my "removal makes the which-rim choice harmless" (it is harmless only on a thick tube; my own 0.952 > 0.924 says so), and that a future face with a node past a chord that runs along no axis refuses typed and becomes a row with its body in hand. Nothing is open between us. I drop the single-rim runs.

**2. What the count has to show, fixed now.** "Worse" means a face or body that meshes and passes its checks today and, under the cut with columns aligned and removal off, refuses, fails a check, or ends a round budget.

| the count reports | binds every arm | scoped to the torus | withdraw the cut |
|---|---|---|---|
| outcomes | none worse on any surface | none worse on a torus face; one or more worse on another kind, each on a face the cut touched | any torus face worse |
| fold and correction rounds | no face's rounds rise by more than 2, none within 4 of a budget | a rise on non-torus faces only | a torus face's rounds rise to within 4 of a budget |
| triangles, ci set total | non-torus faces' total rises by 10% or less, and no single non-torus face more than doubles | over either figure on non-torus faces | not a ground on its own |
| chord points after closure | no rim ends with more points than the sum of the rims it was cut against, and the closure ends in at most 3 passes on every body | same | a body where the closure does not end, or where a rim's points grow past that sum (the cut is feeding itself) |
| rims agreeing to a rounding, not bit for bit | every such pair shares an identity the unit can read (same vertices and same count on one schedule) | same | a pair that agrees to a rounding with no identity to read: the cut would need a tolerance, and I would not ask Ev for one |

Two readings fixed with it:
- *If the cut mends anything* (a refusal that meshes, or fold rounds that go to zero) on a non-torus face, that counts for "every arm" and is stated to Ev; it does not offset a worsening.
- *The 10%* is a judgement, said as one: `[mesh.sizing]` allows refining past need where exactness is more code, and a tenth more triangles on faces that needed none is the most I would call "slightly". The other designer may name another figure; I would sign anything from 5% to 20% fixed before the number lands.

Fallback on withdraw: the one-rim sentence, the removal kept in the every-lattice-node wording, the two-rim face a row carrying addendum 7's result.

**3. What else could change the text Ev signs: one thing.** The column half of the sentence has been run on torus faces only. If the count runs the cut on every arm while the columns hack stays torus-only, it measures a state no answer proposes (rims cut alike, lattice not through them) on cylinders, cones and spheres. So the count must run with the columns laid through rim points on every arm it cuts, which is M-h folded in; or the sentence is scoped to the torus whatever the count says. Thinner tubes, the overhang, the single-rim runs, the corrected predicate: none changes the text.

**4.**

## For Ev

**Decision asked: one sentence added to `[mesh.sizing]`, and one paragraph struck from it, the removal you signed on PR 8761 on 2026-12-14.** Both designers recommend both (likely).

**Terms.** A *rim* is a circular edge of a face that runs along one axis of the face's chart. The mesh draws it as straight *chords* between *chord points*. The *lattice* is the grid of points the mesher lays inside a face; its *columns* cross the axis the rim runs along. A *fold* is a triangle wound against its face. A *chord cut* adds a chord point to an edge; both faces of the edge then read it. The *removal* is PR 8761's rule: a lattice node that a fold joins to two boundary points is taken out and the face meshed again.

**What was found.** Built as signed, the removal meshes two of the eight thin-torus cells it was for. The cause is upstream of any fold: a face's rims and its lattice each divide the same axis on their own, so a lattice node can stand inside a chord's span. On the inner half of a thin torus that node is past the chord's straight line and every triangle from the chord to it is a fold; adding points does not help, and taking nodes out helps only while the tube is thick enough for another row to carry the chord.

**Change 1. Add to "Rim chords use the face's grid step", after its first paragraph:**

> ⟦scope, by the count: nothing, or "On a torus face,"⟧ The rims a face has along one of its chart's axes, and its lattice, divide that axis as one: each such rim's chords are cut at the other rims' chord points, and the lattice lays a line through each of them, keeping its step past the rims' ends. Today's means: a face's columns are read from its rims' chord points, and a rim's chords from the other rims of the faces it bounds along that axis. With a column at each chord's end, no node stands under a chord's middle, where a triangle on that chord can be wound against the face.

Measured (a probe, not the final code):
- every refusing cell of the tracker row meshes, ten box positions over three tube thicknesses at five tolerances, with no fold, removal or correction round;
- a torus whose two rims are chorded differently (the box cuts one rim only): refuses today at both thicknesses tried; with both rims cut at each other's points it meshes at both, 24 runs, no round of any kind;
- over the mesh crate's test set and the sphere pole map: ⟦faces the cut touches, by surface kind⟧; ⟦outcomes changed⟧; ⟦rounds⟧.

**What a mesh pays.** A rim takes the chord points of the face's other rims along that axis, so some meshes get finer: on the two-rim torus the rims go from 8 and 6 chords to 14 and 12. Over the test set: ⟦chord points added; triangles before and after, torus faces and other faces⟧.

**Change 2. Strike the removal** (the second paragraph of "The lattice keeps clear of the boundary", and its code). You approved it a few hours ago; plainly, nothing measured needs it once Change 1 is in:
- the thin torus it was written for never reaches it, and is cured at every thickness tried, where no wording of the removal cured the thinner tube;
- the two-rim torus meshes with it off;
- over the test set it never fires;
- on the sphere pole map it fires on 30 face meshings and the result is the same with it off: 39 cells mesh and pass their geometry check, 9 refuse, the same cells.

After the strike every fold keeps the cure it had before PR 8761 (a point at its centre, and a typed refusal when the rounds end). A future face with a node past a chord that runs along no axis would refuse typed and be tracked with its body in hand. PR 8761's other addition (a chord cut where a boundary point stands in a chord's lens, on plane, cylinder and cone faces) is untouched.

**What this revisits.** Fork 11 recorded "one chord count for both rims" as not chosen. This is its kin (shared points, not a shared count), reached because columns alone cannot stand at the chord ends of two rims that disagree.

**Confidence.** Change 1 cures the row: sure (measured). Costs no outcome elsewhere: ⟦from the count⟧. Strike: likely. Both reversible. The text changed is agent-written and was approved by you on PR 8761 ("this plan sounds good").

## For the orchestrator

**The unit owes.**
- *The cut, by identity.* A rim is not cut where the other rim already has that point: decided by the two rims sharing end vertices and one schedule count, never by a tolerance. The row's own body (two rims agreeing to a rounding) is the pin: zero cuts there.
- *Where it sits.* In the chord pass beside fork 11's lens cut, over all faces together, cuts of a pass applied together so no order of edges is read. Say in the docs which runs first and why; my lean is this cut first, since the lens cut reads boundary points against chords and should see the final chords.
- *Closure.* Repeat until no rim gains a point; pin the pass count on a stack of three coaxial faces, and refuse typed on a budget.
- *Columns.* A list read from the rims' chord points through the edge's chords (not by chart v), continued at the face's step past the rims' ends; each gap its own cell bound and its own clearance box; composed with `repeat_columns`' pole guard.
- *The foot.* "The other rim's chord point" on this rim is the point at the same chart coordinate along the shared axis; say so, for arms where that is not an azimuth.
- *Removed.* `Candidates::take_out`, the barred places, `MAX_REMOVAL_ROUNDS` and `removal_budget`, `correction::point`'s barred-side skip, the "Taking a lattice node out" module docs, `FoldedTriangle`'s cure clause; the `chords.rs` "a pure function of" comment changes.
- *Pins.* The ten row cells and the four two-rim cells mesh with no round; `every_lane_reads_the_pieces_of_its_split` re-blessed; r 0.02, c 0.95 named.

**Rows.** The thin-torus row closes on landing, its "Why" rewritten to the node-inside-a-chord's-span cause and its table corrected. New: the boolean panics at r 0.1, c 0.9 and r 0.05, c 0.95. New, only if the count scopes to the torus: the other arms' two-rim faces. Tell the chord-lens-cut lane a second cut in the same pass is now proposed, pending the count and Ev.

**For the count's run:** log, per body, the closure's pass count and each rim's points before and after; without those the fourth row of my table cannot be read.
