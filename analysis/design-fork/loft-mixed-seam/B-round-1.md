## Probe facts

Method: a throwaway test in a detached worktree, on the 40 × 30 rectangle to radius 8 circle (four arcs), 10 mm apart, v-degree 1, today's walls, witness tolerance. Each strut was cut with `split_edge` at my closed-form point. Two builds were used, and nothing was committed.

**Three phases give three different kinds of turn, and tier 3 passes the cut body at all three.**

| | phase −30° | phase 0 | phase 45° |
|---|---|---|---|
| Kind of turn | flat | pinch | fold |
| Sign change on the kernel's walls, as a fraction from the circle (closed form in brackets) | 0.1565, 0.0535 (0.1562, 0.0534) | 0.2735, 0.2205 (0.2738, 0.2205) | 0.3185 (0.3182) |
| Tier 3 on the cut body | OK | OK | OK |
| Level section crosses itself | no, at 5 heights | no, at 5 heights | yes, 2 crossings at 0.75 of the height; none at 0.1, 0.25, 0.5 or 0.9 |

- **Today, uncut:** all three refuse with four `MixedDihedral` findings. At −30° two of the four are already `Turn { from, to }`, so the contact reader does bracket the turn on a shared row.
- **Closed form:** it matches the kernel's walls to the scan step (0.0005) on every strut at every phase.
- **Normals at the turn, on the strut at the (−20, −15) corner:**
  - **−30°:** both walls keep a normal, and the unit normals agree at the turn: (+0.483, −0.644, −0.593) and (+0.483, −0.643, −0.594).
  - **0°:** one wall's normal vanishes there (1.4e-19 against about 1.5e-4 nearby) and comes back reversed: (+0.336, 0, −0.942) below, (−0.336, 0, +0.942) above. The other wall's normal is ordinary.
  - **45°:** both walls keep a normal, and the two are opposite at the turn: (+0.597, −0.795, +0.110) and (−0.595, +0.795, −0.115).
- **How far off the cut may sit:**
  - −30° passes at 0, +1e-7 and +1e-5 of the strut's length, and refuses at +1e-3 and ±1e-2 (as a `Turn` on the piece that still holds it).
  - 0° passes at every offset tried, including ±1e-2.
  - 45° passes up to +1e-2 and refuses at −1e-2.

**The other readers, on the cut body (−30° and 45° only; phase 0 would have needed a third build):**

| Reader | −30° (flat) | 45° (fold) |
|---|---|---|
| Tier 2 | OK | OK |
| Finish at rest (`leaf`) | finished | finished |
| Census (tier 3′) | OK | refuses: `UnrecordedContact`, `EdgeEdgeCross` between strut pieces |
| Self-intersection certificate | `Refused(Uncertified { shared: Edge, arm: Departure })` on a strut | `Violated`, two walls 2e-18 apart |
| Volume | 4.23724e-6 ± 6e-10 | 2.99735e-6 ± 1e-9 |
| Mesh | checks, 4.23726e-6 | checks, 2.99746e-6 |
| Subtract a brick below z = 5 mm | returns a body | returns a body |

- At −30° the self-intersection certificate has no arm for the departure at such a strut. It is not a violation, and the body is otherwise accepted everywhere.
- At 45° volume, mesh and the Boolean do not notice that the body crosses itself.

## Round 1

**1. Phase 0 is a pinch. The other report is right and mine was wrong.**
- My determinant does have one simple root there. I did not check which factor vanishes. On the point-interpolated wall, the incoming wall's derivative around the section is (1−v)·a0·T0 + v·A1. With T0 exactly opposite A1 it is zero at v = a0/(a0+|A1|), which is my root.
- Today's weighted wall adds only a term along the strut, so there the derivative is parallel to the strut and the normal still vanishes. For a two-section slab the two walls are the same ruled surface, differently parametrised along each ruling. The kernel confirms it (1.4e-19).
- The corrected classification, with T0 written as x·A1 + y·B1:
  - no turn when x + y ≥ 0 (x + y = 0 is the generic threshold);
  - **flat** when x and y have opposite signs;
  - **fold** when both are negative;
  - **pinch** when one is zero.
- **How common:** flat and fold each hold on an open set of placements. A pinch is the measure-zero wall between them, but it sits where documents sit: an axis-aligned rectangle and a circle split at its quadrant points pinch on every strut. So my claim that the thresholds sit at generic values was wrong for this one.
- **Final state at a pinch: it refuses.** The message names the strut and says that the rectangle's side runs opposite to the arc it is joined to, with the match as the lever. I would not promise it as unbuilt work: within ε it cannot be told from a fold, which is invalid.
- **What the probe adds, and neither report had:** cutting is not enough. Tier 3 passes the cut body at a fold and at a pinch, and at the pinch one face's outward normal is reversed over part of the face with no reader objecting. The cut must be made only after the turn is decided flat (both normals clear of zero and aligned). Fold and pinch must refuse before any cut, since no check at rest catches them once the edge is in two pieces. The other report's `MaterialPairing` suggestion is that decision. This belongs in the PR.

**2. Where the cut is made: one shared door at the end of a build. I move to the other report's answer.**
- What moved me: the tilted D and the elbow turn along a cap's rim, a wall against a plane, which no loft-stated shared row covers. The rule is about any edge at rest, so `[one-way.places]` gives it one home beside the merge and the join.
- My argument was that the door which knows the row should use what it knows. It is answered: the shared door still asks the one contact reader, which already brackets the turn (`Turn` above).
- Kept from mine: where that reader cannot locate or classify the turn, the door refuses typed, naming the edge.

**3. Recording for the viewer: the shared door's record of what it cut, with the new vertex's name. No separate list on the loft's result.** I withdraw my `Lofted` field: it would state the same fact twice. The Loft tool reads the one record.

**4. Ratified text.**
- We agree on `[topology.conventions]` and C7. I accept the other report's two additions (the `[edges]` sentence and SELECT-DESIGN GS-Q2), which I missed.
- I accept "a vertex only where the class changes". A touch that returns to the same side gets none, since a vertex with one class on both sides would be joinable.
- I would still reword "Edges at rest are maximal" in `crates/topo/README.md` to say that a join needs one class. The other report says the code already behaves so. I did not run that, and the README does not say it.
- C7's new text must say that flat, fold and pinch are told apart before the cut, for the reason in 1.

**What remains split.** Only the pinch's label: the other report calls it valid but unbuilt, and I call it a refusal with no promise. Both refuse with the same lever.

**For the orchestrator.**
- The self-intersection certificate's missing `Departure` arm at a strut piece that closes at both ends is owed work if that gate is to pass such bodies.
- The fold passing tier 3 once cut is a hole in tier 3 that exists today, for any hand-cut or imported body. File it under LOFTMATCH.
- The worktree is `/root/.local/share/cad-work/designer-b`. The probe is the uncommitted tail of `crates/sweep/tests/self_intersection_proves_injectivity.rs` (tests named `designer_b_*`), and its output is `/tmp/claude-0/s/229924427431/scratchpad/designer-b/run.txt`.
