# Round 3, designer C

**Halfway is a real rule, and it does clear up the corners completely. But it gives a plain box opened at its top a rim bevelled at 45°.** Ev's message does not mention that, and Ev should hear it first. I recommend **square, cut off at the opened face** (my round 1 answer): `likely`.

**The fact that organises everything (`sure`, flat faces).** Let `δ` be how far the inner rim edge sits below the opened face.
- Two walls at a corner of the opening agree for every pair of leans only if `δ` is the same at every angle.
- A flat rim on a box needs `δ` = 0. A smooth edge forces `δ` = `t`.

So **no rule has all three of: a flat rim on a box, no break at a smooth edge, and no step at unequal corners.** Each candidate gives up exactly one:

| rule | box flat | continuous | corners agree |
|---|---|---|---|
| flat, step at smooth edges (#10989 now) | yes | **no** | yes |
| halfway | **no** | yes | yes |
| square, cut off at the opened face | yes | yes | **no** |

## 1. The rule exactly

**Your reading is right.** At θ = 180° the end makes 90° with each face, which is the smooth case. "Halfway between flat and square" would give 135° there.

**Stated by position:** the end is where the opened face and the kept face are equally far away. On it both distances reach `t` together, so its inner edge is *the closed cavity's own edge*. An opened shell is then **the closed shell less the opened face's own share**, always with `δ` = `t`.

- **Flat faces:** the bisecting plane.
- **Curved faces:** equidistance gives a parabolic cylinder (a flat opened beside an arc side along a straight edge), a paraboloid (flat and sphere), or a cone (pipe, or flat and coaxial cone). The first two are not kernel surfaces. The surface ruled from the old edge to the cavity's edge is a plane or a cone more often. That is O4's joint again.
- **Inside corner (θ > 180°):** still θ/2, on the faces carried on, as in the closed shell. At 270° it is 135°.
- **The original case (unequal walls):** solved. Both ends contain the line from the opened face's corner to the cavity's corner. No step and no rule. Between flat walls the line is straight.
- **Hollow shallower than `t` under the opened face:** a tray `H` deep with `H` < 2`t` has no closed cavity. By nearest face its floor would be only `H`/2 thick, so it must refuse. Flat and cut-off keep a full floor whenever `H` > `t`.
- **Second opened face:** the ends meet where all three distances agree. But a kept face narrower than 2`t` between two opened ones comes out as a ridge thinner than `t`.

## 2. Ev's identity

I measured the area of mismatch in cross-section, in units of `t²`, by sampling.

- **Sets of faces of one solid, sharing none** (walls of `A` ∪ `B` = walls of `A` with walls of `B`): **halfway holds exactly, everywhere**, with no overlap. It is the only rule that tiles, since the two ends at an edge must add up to θ. Flat and cut-off also hold at outside edges, by overlapping. At a 270° inside edge both miss 1.00.
- **Two solids that overlap, opened where one was cut from the other:** **fails for every rule that stays inside the body.** `A − B` and `B − A` hold nothing of `A ∩ B`, but the shell of the union has material there beside the crease. For faces crossing at 90°, flat and cut-off miss 1.00, and halfway misses 2.01.
- **One solid cut in two, each half opened at the cut, then glued:** **halfway fails and flat holds**, where the outer wall runs straight across the cut. Halfway leaves a V-groove round the seam of area `1/sin α`, for a cut at angle α: 1.0 at 90°. Flat leaves none at any α. Cut-off leaves none at 90°, and 0.29 at 60°. Where the outer face is creased at the cut, flat holds only if the cut bisects the crease.

So Ev is right for the first reading, and for halfway alone. As literally written, with solids and minus, it does not hold for any candidate.

## 3. What a person gets

Width of the rim, and `δ`, both in units of `t`.

| part (θ) | halfway | cut-off | flat |
|---|---|---|---|
| box, straight pipe (90°) | **45° bevel**, 1.41 wide, inner edge 1 below, sharp outer edge | flat, 1 | flat, 1 |
| moulded cup, 5° (85°) | 1.48, 1 below | flat, 1.004 | flat, 1.004 |
| bottle, 5° (95°) | 1.36, 1 below | 1, 0.09 below | flat, 1.004 |
| 45° chamfered top (135°) | 1.08, 1 below | 1, 0.71 below | flat, 1.41 |
| wall at 10° to the opened face (170°) | 1.004, 0.98 of a square end's tilt | 1, 0.98 below | flat, **5.76** |
| rounded block (180°) | square, 1 | the same body | the same body |
| sharp wedge (10°) | 11.5, none of the face left | flat, 5.76 | flat, 5.76 |

- **What is left of the opened face:** nothing under halfway. Under cut-off, nothing where the mouth narrows, and the wall's own thickness where it is upright or widens. For the sharp wedge that is 5.76`t`, which Ev may dislike, but there the solid itself is thinner than the wall.
- **Getting a flat rim at the drawn height:** under halfway *every* part, the plain box included, must be drawn `t` taller and then cut. A finished or imported body cannot be redrawn. Under cut-off this is needed only for narrowing mouths, and by `t·sin(lean)`.

## 4. When it refuses

- **Halfway against the closed shell:** it needs the closed cavity to exist, so it refuses whatever the closed shell refuses, trays shallower than 2`t` included.
- **Halfway on plain plates:** a plate with an arc side, opened at its top, gets a cone on the arc and a plane on the straight side. Unless the two run smoothly together, they meet in an open conic, which several of the kernel's doors still refuse (`doors-that-read-the-plane-cone-section-do-not-carry-its-open-conic`). Two arcs that meet give two cones crossing. Flat and cut-off have only flat faces there. **So halfway puts the difficulty on the commonest parts.**
- **Cut-off:** no refusal at shallow angles. Its hard corners are two *curved* walls that narrow unequally side by side, and a round smaller than the wall.
- **An opened cup shelled again:** four surfaces meet at each rim corner under halfway, *even on a box*. They still share a point when the two walls lean equally, and split when not (gap 0.06 of the move for 95° beside 90°). Cut-off has this only at narrowing or smooth mouths. Flat has it at no creased mouth.

## 5. Rules continuous in θ

Let `f(θ)` be the end's angle from the kept face.

- **At 90°:** 90°, for a flat box.
- **At 180°:** 90°, forced by the shared normal.
- **Near 180°:** approach 90°, for Ev's first point.
- **Near 0°:** at most θ, or the wall leaves the body.
- **Flat at a narrowing mouth:** `f` = θ.

The first four can be had together. **The fifth cannot hold all the way up**: `f` = θ rises to 180° and the smooth edge needs 90°. A continuous rule that is flat for a while must turn back at an angle that somebody picks, which is the ad hoc rule again.

- **Halfway, θ/2:** misses the first.
- **Square everywhere, 90°:** misses the fourth.
- **Cut-off, min(θ, 90°):** meets the first four. It is also not a patchwork: it is **the shortest way through the wall from the edge, inside the body**, since the length is `t/sin f`. It leaves the least rim of any rule that stays in the body. I found nothing better.

**Does Ev's first paragraph rule out my round 2 answer?** Yes, in my judgement. #10989 told Ev of both the break and the 5.8`t` rim, and of the counts, and Ev dislikes both. I know of no untold reason that would rescue it. What Ev has not been told is about *halfway*: the bevelled box.

## 6. Recommendation now

**Square, cut off at the opened face: each wall ends by the shortest way from its edge to its inner side, inside the body.** `likely`; `sure` that halfway should not be the rule for shell while a box opened at its top is meant to be a plain cup. **What moved me back from round 2:** Ev's judgement on the break and on the leftover face. I had called that break a cost and said it was not refuted, and Ev has now weighed it. The impossibility above adds that some fault must be accepted, and this one is the smallest. It is a step at corners where two walls lean unequally and at least one narrows (0.17 mm for 5° beside upright at `t` = 2). The step lies on a wall's own inner side, so it adds no face and needs no rule of its own. A bottle's rim also dips slightly. Halfway changes every part, and flat refuses or leaves a flange.

**If Ev is given two final states: cut-off, or halfway.** The choice turns on whether a plain box opened at its top must have a flat rim. If yes, cut-off with its small steps at some corners; if a bevelled rim everywhere is acceptable, halfway, which has no steps and needs no corner rule.

**Text for O4 *Opened*:**

> *Opened* (`shell_open`). **An opened shell is the walls of the faces that are kept.** The wall of a face is the part of `B` within `t` of it. With none opened, this is the closed shell. The result never leaves `B`.
>
> - **Beside an opened face a wall ends by the shortest way** from its edge to its inner side that stays in `B`. That is along the kept face's own normals, or in the opened face where those normals leave `B`. So the rim lies flat in the opened face where the walls are upright or the mouth widens, and is square to its wall where the mouth narrows or the two faces run smoothly together. The two agree at 90°, so nothing jumps.
> - **Two kept walls join as their faces do.** At a convex edge each runs on into the other, and both are kept. At a re-entrant one each is carried on, its end included, until it meets the other. Every face of the result is a kept face, a wall's inner side or a wall's end. Where two ends stand at different heights, the step between them is part of an inner side.
> - **An edge between two opened faces** bounds no wall, and is gone from the result.
>
> One routine makes the walls of a set of faces of a body, and shell is its caller. Any other operation that thickens faces calls the same one.

**Not checked:**
- I built nothing in the kernel. The corner joins on curved walls are by reasoning.
- The 723 openings lost by square ends were lost by a build that closes steps with the joint. This rule does not use the joint, and I expect most of them back (`likely`). **Count that before relying on it.**

Script: `/root/.local/share/cad-work/shell-opening-C/r3.py`. Start 18:20 UTC, end about 18:24 UTC, 2026-12-26. Token totals not readable.

