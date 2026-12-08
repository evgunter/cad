## Round 2 answers

**The orchestrator's summary of what we agree on is right**, with one correction. I now also take the chord pass's test as a test on the walk's own triangles, not on a face's boundary points. Answer 1 gives the reason.

**1. What the chord pass's test reads: MOVED, to the other reply's test on the walk's own triangles.**
- **The other reply's computation holds.** I checked it against `validate::folded` as I read it. A corner is folded when the triangle normal's dot with the outward normal there does not exceed the rounding bound. A tie at zero is a fold.
- Take a torus inner half, a top-rim chord A, B at radius R and azimuths ±w/2, and a bottom-rim point P at radius R and azimuth φ. At A the outward normal is axial. The y component of (B−A)×(P−A) is ±2R²·sin(w/2)·(cos φ − cos(w/2)). That has no tube radius in it, and it is exactly zero at a chord end's azimuth (computed).
- So my every-face test would cut every half-tube, thick or thin. After the cut, P stands at the chord's end, the read is a tie, the tie reads as a fold, and the pass would never end. My earlier rule was wrong as worded, and I withdraw it.
- **The invariant, stated so it is true of the mesh.** A face meshed from its boundary points alone has a triangulation fixed by its chords, and that triangulation is wound outward. Two kinds of face are meshed that way:
  - Walked faces. The walk is a merge by azimuth, so its triangles are known from the chords. The test asks about triangles that will exist.
  - Planar faces, if the flat-ring measurement shows they refuse the same way. There the invariant reads "the face's chorded loops do not cross".
  - A face with a lattice is not named. A boundary point under a chord there says nothing about a triangle the mesh will contain.
- **The tie does not arise on a walked face** (computed). On a cylinder the normal at a rim is radial, and the triangle holds the ruling from A to P, so its dot is positive. On a cone, a cut point at P's azimuth puts P on A's ruling, strictly inside the chord in the unrolled cone.
- **A chart-arm face whose two rims end joined directly after the removals.** That is a triangle of boundary points alone, folded or at a tie. It refuses at once, under the new name, with δ as the lever. That is true: a finer δ chords the rim finer, the sag falls under the tube, and the middle rows stay. It is a valid body refused at a coarse δ, the thin-tube case. The refusal is honest about it, and it sits with `a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it`.

**2. Is a point that was taken out offered again: MOVED to leave it to the code.**
- Both ways end in the same answer: the face refuses `CertificateExceeded` on its correction budget. The correction has no second choice of point, so remembering only saves rounds.
- The final state is the same, so the README sentence does not say it. Each round is bounded either way: by the points the lane placed, times the correction budget.

**3. The corner-brick row: MEET.** Nothing in the answer rests on it, and it does not reproduce on main. I leave it.

**4. One wording: MEET.** I take the other reply's text and trim the mechanism.
- *Rim chords use the face's grid step* gains: "A walked face is triangulated from its boundary points alone, so its chords are ones the walk can wind outward. Where the walk's triangle on a rim chord would be wound against the face, a point of the other rim standing past that chord, the chord takes a point at that point's azimuth. Every walked face is read again, against the same chords, until none is. Each added point is at an azimuth its face already holds, so this ends." If the flat ring refuses, "walked face" becomes "a face triangulated from its boundary points alone, walked or planar".
- *The lattice keeps clear of the boundary* gains: "The surface between a boundary chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's. A point the lane placed that the triangulation joins to a chord it stands past is taken out, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."

**5. Measurements before Ev: MEET, with one cheap addition.**
- The P1 frustum at δ 0.0728 with its large rim split by hand (`Body::split_edge`, the door the split-edge witness already uses) at 135°, 180° and 225°. Expected: it meshes, closed. It is the cut's worked example, and the question should not go to Ev on an unrun example when the body is one call away.
- The rest are as listed: the flat ring, the N = 5 window, the three chords, the tie read on `less_box`, and the torus cell with the 12 folded nodes left out.

## For Ev

**Decision asked.** Approve a sentence added to each of two `[mesh.sizing]` bullets. Both designers agree on the answer. Confidence: likely.

**The defect.**
- The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of the face between a chord and its arc is that chord's *lens*. The face's chart counts the lens as inside the face; the mesh's boundary leaves it outside.
- A point in a lens, joined to its chord, makes a triangle that faces into the surface, which `[mesh.winding]` refuses.
- This happens when a chord's sag reaches across most of the face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ. Nothing in the mesher represents the lens today.

**The two refusals have different causes.**
- **The shallow frustum: the boundary is wrong.** Its two rims are chorded separately (9 and 8 chords), and a small-rim point lands in a large-rim chord's lens. No lane can triangulate that boundary outward (computed). The fix belongs in the chord pass, the step that picks every edge's points before any face is meshed.
- **The thin torus: the mesher's own point is wrong.** A grid point the mesher laid sits in a rim chord's lens. Today's cure adds the folded triangle's centre, which lies in the same lens nearer the rim. It cannot converge (computed; the traces show 18 and 31 rounds). The point has to go, not gain a neighbour.

**The rules.**
1. **The mesher's own point.** A point the mesher placed that its triangulation joins to a chord the point stands past is taken out, and the face is triangulated again. No point is added for such a fold. A face that meshes today is untouched (sure).
2. **The boundary of a walked face.** The *walk* meshes a cylinder or cone face from its two rims alone. Where the walk's triangle on a rim chord would face inward, that chord gains a point at the other rim's offending azimuth, and this repeats until none does.
   - It always ends, because it only copies azimuths the face already has.
   - It changes nothing where no fold would happen.
   - Example: on the measured frustum at δ 0.0728, the large rim goes from 9 chords to 12 (15° to 40° wide); the small rim keeps its 8.
   - If a flat shoulder ring (planar) is measured to fail the same way, the rule covers planar faces too.
3. **What neither rule reaches refuses under its own name.** That is a triangle of boundary points alone facing inward: a tube thinner than its rim's sag at this δ, or a walked cylinder piece past a quarter turn. The refusal says the chords are the cause and δ is the lever. The centre cure is kept only for folds beside a sphere's pole.

**Rejected:**
- Dropping lens points before triangulating. The only workable test also flags points across a thick tube, and it would move meshes that are fine today.
- Applying the boundary rule to every face. On a torus, a bottom-rim point under a top-rim chord reads "past" at any tube thickness (computed).
- A finer even count. 71 chords for a face 0.1% of its radius wide, where a cut adds one to three points.
- One shared count for both rims. It densifies a taper's small end and would change PR 8752's input.

**Consequences.**
- PR 8752's clause is unchanged: the walked cylinder's quarter turn still binds. The N = 5 torus refusal is expected to go (one measurement outstanding).
- The clearance box and its planned move to 1/2 are untouched. 1/2 would not reach a lens, which is as deep as the rim's sag.
- Both changes are additions to clauses, so they can be reversed.

**The text.** "Rim chords use the face's grid step" (your review, S29) and "The lattice keeps clear of the boundary" (your PR 6966) each gain the sentences above, in the README's own style.

## For the orchestrator

- **Converged** on every point. I moved on the chord pass's test (the walk's own triangles, walked faces only; planar if the flat ring refuses) and on remembering removed points (left to the code; same final answer). The tie computation, checked against `validate::folded`: the y component of (B−A)×(P−A) is ±2R²·sin(w/2)·(cos φ − cos(w/2)). It has no tube radius in it and is zero at a chord end.
- **Before Ev:** the five measurements already planned, plus the P1 frustum with its large rim split by hand at 135°, 180° and 225° (expected: meshes, closed). It is the cut's worked example and needs only the existing `Body::split_edge` door.
- **Settled by neither designer (code matters):** whether removal rounds share `MAX_FOLD_ROUNDS` or are bounded by the number of placed points; the new variant's name; whether removed points are remembered.
- **Docs to change with the code:**
  - `FoldedTriangle`'s Display text ("a finer δ may clear it": not true of the frustum, where δ 0.065 and 0.08 mesh and 0.0728 does not).
  - The census comment and module doc in `trimmed.rs` (the centre "takes the fold apart"; "indices only grow").
  - The `chords.rs` module doc, if the walked-face rule makes the chord pass read which faces are walked.
- **Corner-brick row:** left. Nothing rests on it.

