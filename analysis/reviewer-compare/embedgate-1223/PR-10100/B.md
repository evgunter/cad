Report B (head 63dc0c30ce7)

**APPROVE-WITH-FIXES.** The cut and its cover held in every pose I tried. What fails is the statement of what is granted (claim 5), the fail-fast property (claim 7), and several conditions no row guards.

## Findings

**1. MAJOR, sure, run. "About 1.41ε is the most it grants" is true of the corner, not of where the faces meet.** Slide and lift are each held within ε, but a lift moves the two planes' common line by lift / sin(angle).

I used straight corners of two arcs, `G` slid and lifted within ε, truth from the planes' real common line, ε = 1e-9:

| Angle between planes | Slide, lift | Head | Main | Faces meet at |
|---|---|---|---|---|
| 0.136 rad (pose 1) | 0.9ε, 0.9ε | certified | refused | 6.7ε |
| 1e-2 | 0.5ε, 0.5ε | certified | refused | 50ε |
| 1e-3 | 0.9ε, 0.9ε | certified | refused | 900ε |
| 1e-4 | 0.9ε, 0.9ε | certified | refused | 9000ε |

- The 0.5ε/0.5ε pose at 1e-2 and 1e-3 is also certified at 1e-6 and 1e-12.
- The concession is not new in kind. Main certifies two-line corners 1e-3 rad short of straight that meet 90ε off. The module docs already allow "ε over the lesser departure sine".
- The PR extends it to curved corners, while saying the opposite: the PR body ("that is the most it grants"), `injective.rs:250` ("the faces may meet as far from the vertex as that") and `cut_corner_rows.rs:285`.
- These are hand-built pairs. I did not build a finished body that shows it.
- That row never compares with a truth. Its helper `meet` samples the line through the origin, which is not the common line once a face is lifted.

**2. MINOR, sure, run. Claim 7 is false for a near-full-turn corner.** A floor whose corner is 2π − d, against a wall with a straight rim, asked at 17 cell halves from 0.25 m down to 2^-34 m:
- **d = 1e-4, 1e-6 and 1e-7:** head splits at every size (`Cut::Smaller`, `injective.rs:22970`). Main refuses at once, or after one split.
- **d ≤ 1e-9, and corners straight to a rounding:** at most a few extra splits, then refused.
- **Likely cause:** each quadrant is nearly antiparallel, so it needs a cell of about d²/16 over the curvature.
- These pairs cross, so the cost is budget, not soundness. I did not count splits in a full walk.

**3. MINOR, sure, run. A corner's slide is still unread under other planes that pass within ε of the vertex.** The carrier arm reads the corner's value only.
- A wall's convex corner moved into the floor's interior by 1.2ε, 3ε, 1000ε and 1 mm, the vertex still listed, is certified for all four floor corners tried. Main does the same.
- By inspection, a plane through a side's named edge (`Anchor::Through`, or a conic's plane) also skips it, since `sign_on` tests only `Anchor::At` (`:21511`).
- Tier 3's end pin stops such a body. The code comment is precise ("the vertex's stored point"). The PR body's "every corner read under a plane through a shared vertex" is broader than what is done.

**4. MINOR, likely, inspection. On a cylinder `held_at` claims more than the pin says** (`:4224`). A quadrant's corner there is the pcurve image's end. The module docs' joint concession puts that within ε of the carrier, and the carrier's end within ε of the vertex. So a pinned corner may be 2ε along the face, not ε. On a plane it is read off the carrier and is right.

**5. MINOR, sure, run. Conditions the PR adds that no row guards.** I broke each alone and ran the cut rows plus 345 corner, vertex, notch and horn rows at the default ε. Those marked * also ran at 1e-12 over 232 rows. All stayed green:
- `leans_in` dropped, for either edge or both*, though the docs rest the horn and slit declines on it;
- the convex decline dropped; the two-lines decline dropped; the `at_v` filter dropped;
- `held_at` always false*, or either half of it alone*, or its vertex check dropped*;
- `quadrant`'s `origin` set to `None`*, or taken from the wrong wall*;
- `slid_from` on a curved chart returning 0*, or the whole distance*.

So the end-pin reading is untested, and so is the curved slide. `a_corner_a_rounding_past_straight…` passes at 1e-12 with `held_at` false, so its pins matter only to how the corner is spelled. With `leans_in` dropped, no crossing horn or slit I tried was certified.

These did go red: no lean, the wider lean, one piece left out, either edge's normal as the ray, `Smaller` as `Unread`, the `Smaller` guard, slide unread, `held_at` always true, the whole distance on a plane, the anchor check dropped.

**6. NOTE, sure. Stale text.**
- `:4194`: `origin` is "set on a plane face's two-line corner pieces … `None` on every other piece". `quadrant` now sets it on curved corners and cylinders. `Origin`'s own doc at `:4200` has the same problem.
- `:21302` and `:23069` still say a corner is read by its value alone.
- `work/embedsmooth/the-vertex-arms-read-a-corner-at-v-by-membership-where-v-is-off-a-carrier.md:33-34` cites the two renamed tests by their old names.
- `:22938`: "a smaller cell cuts the same pieces" does not cover `Unread` when the partner is unpresented.

## What held

- **Claim 1, faces not moved:** 1,950 drawn pairs over ε = 1e-6, 1e-9 and 1e-12. They had lines, circles and ellipses, both senses, reversed edges, corners from 1e-4 rad to within 1e-4 of a full turn, planes from 1e-6 rad to square, sizes 1e-6 to 1e3, and vertices up to 1e6 m out. Head certified 528, and none meets off the vertex in the cell. 450 more pairs were moved by up to 3ε. Head's new certificates there include none that meet past 1.415ε; finding 1 needs a chosen pose.
- **Claims 2 and 3:** I found no gap in the cover argument, the strip or the cut ray, by reading and by those pairs.
- **Claim 6:** no certificate lost on any drawn pair. On finished bodies (rods with plates, mouths, slabs and bricks), built on main's merge base and on head:
  - At home, 1,532 face pairs were compared. Head gains one, `mouth ∪ half rod`, and loses none.
  - Turned or moved 900 m out at ε = 1e-12, 1,467 pairs were compared, all alike, splits included.
- **Suite:** topo under CI's profile at the default ε, 5,771 passed.

## Ratings

- **Idiom and structure: 4.** It reuses `quadrant` and `pieces_parted` with no new separator, though `present_cut_corner` works out edge directions and normals again beside `straight`, `curves_lean` and `present_vertex_corner`.
- **Test quality: 3.** There is an independent closed-form truth and good crossing controls, but finding 5's conditions are open.
- **Honesty of docs and comments: 3.** The PR body is candid on limits and on what was not run, but the 1.41ε sentence misstates the grant.

## Style

- **Matters most (Q1, likely):** three functions now decide which side of an edge the face is on, each its own way: `present_cut_corner`'s `arm`, `present_vertex_corner`, `present_curves_corner`.
- **(Q2, sure)** `quadrant`'s `vc` must be the end of `walls[0]`. Only a comment says so, the pin now depends on it, and the wrong-wall mutant is green.
- **(Q5, likely)** `held_at` returns true for a spelling, not a measured distance, so its name and doc promise more than it checks.
- **(Q7, unsure)** `present_cut_corner` returns `Option<Result<…>>`, where `None` means five different declines. Naming them would have made the missing rows visible.
- **(Q4, sure)** `present_quadrant`'s caller list (`:17333`) omits the new caller of `quadrant`.

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 only lightly.

## Not checked

- Mirrored or gathered bodies (I only turned and moved them), and bodies at `Interval`.
- Topo's suite at 1e-6 and 1e-12, sweep's suite, clippy and the gates.
- Some finished-body runs hit my 100 s limit, so the last bodies of three of the four sets went uncompared.
- I saw no other review of this PR.
