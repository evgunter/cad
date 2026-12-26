# Round 3, designer A

**I change my answer, but not to halfway.** I now recommend **square, cut off at the opened face**: a wall ends on its own normals, or at the opened face if that comes first. (That is designer C's answer and the third alternative in the PR body.) Ev's first paragraph rules out my flat rims.

**The one thing to tell Ev first: halfway tilts the rim of a plain box.** At 90° the wall's end slopes at 45°, from a knife edge at the drawn height to an inner edge `t` below it. Ev's comment mentions mouths that widen or narrow, and not the upright one. Otherwise halfway is a better rule than any of us had seen: it has no corner problem at all.

`θ` is the angle inside the body between a kept face and the opened one: 90° for a box, 85° for a cup that widens by 5°, 95° for one that narrows, 180° where they run smoothly together.

## 1. The rule, exactly

**Flat faces.** The end is the plane that halves `θ`. It runs from the old edge to the edge of the *closed* hollow, where both faces have moved in by `t`. Your reading is right, and at 180° it is the normal strip exactly.

In one sentence: **make the closed shell, give each bit of wall to the face it is nearest to, and take away the opened faces' share.**

- **Curved faces.** The surface equally far from both is a cone for a plane and a coaxial cylinder, but a parabolic cylinder for a plane and a round along a straight edge. A better definition is the surface of straight segments from the old edge to its place in the closed hollow. It is the same surface for flat faces, a plane for parallel straight edges, a cone for coaxial circles, and nothing the kernel has for a slanted ellipse. "Exactly `θ/2`" then holds only for flat faces.
- **Inside corner (`θ` > 180°).** The same plane. At 270° the end stands at 135° to the kept face, so a horn of wall reaches in behind the opened face.
- **The original case is solved.** Every end at a corner contains the segment from the old corner to the closed hollow's corner. So two ends always meet exactly, with no step, whatever the leans. I checked 5°/0° and 5°/−5°. A second opened face at that corner is no trouble either.
- **Hollow shallower than `t` under the opened face** (a 3 mm tray, `t` = 2). There is no closed hollow to cut from. "Nearest face" still defines a body, but its walls are thinner than `t` all the way down. Main opens this tray flat.

## 2. Ev's identity

| What A and B are | Holds for |
|---|---|
| **Sets of faces of one body**, no face in both: the shell keeping A and B is the shell keeping A together with the shell keeping B | **Halfway: exactly, everywhere, with no overlap.** Square cut off: exactly at every outside edge, with overlap. Flat: the same |
| **One solid cut in two**, each half opened at the cut | **Flat: exactly.** Halfway: never |
| **Two overlapping solids**, `A − B` opened where B was taken | None, as written |

**Faces.** Halfway holds because every bit of wall has one nearest face. It is also the only symmetric rule that *splits* the wall: the two ends must add up to `θ`. To merely *cover* the wall, each end needs an angle of at least `θ/2`, so many rules do. At an inside edge between A and B, square leaves a gap of `t²·tan((θ − 180°)/2)` per unit length: `t²` at 270°. As written, the formula also drops any face that is in both sets.

**A cut solid.** Halfway leaves a V-groove at the cut of area `t²/sin θ`: 1.00`t²` at 90° and 1.15`t²` at 60°. Square cut off leaves none at 90°, 0.09`t²` at 80° and 0.29`t²` at 60°. Square everywhere leaves none if the wall runs straight through.

**Overlapping solids.** The right-hand side has no material inside `A ∩ B`, and the left has the wall's inside corner there. For two blocks crossing at 90° the missing area per unit length is `t²` with flat or square ends and 2`t²` with halfway, whose pieces then touch only along a line.

So Ev is right for faces, and that is the natural reading of "keep these". For solids, the identity points to flat.

## 3. What a person gets (`t` = 2)

| Part | Halfway | Square, cut off |
|---|---|---|
| Box, straight pipe | **45° rim, 2.83 wide, knife edge outside, inner edge 2 below** | flat, 2 wide |
| Cup widening 5° | rim sloped 42.5°, 2.96 wide | flat, 2.01 wide |
| Bottle narrowing 5° | sloped 47.5° from the opened face, 2.71 wide | tilted 5°, 2 wide, inner edge 0.17 below |
| Rounded block | square, 52 × 32 hole | the same body |
| Wall at 10° to the opened face (`θ` = 170°) | nearly square, 2.01 wide | square, 2 wide |
| Sharp wedge, `θ` = 10° | sloped 5°, 23 wide | flat, 11.5 wide |

- **What is left of the opened face.** Halfway: nothing, ever. Square cut off: nothing where the mouth narrows, and a strip `t / sin θ` wide where it is upright or widens. That is `t` for a box, but 5.8`t` for the 10° wedge. **Ev should hear that**: the second dislike is cured at shallow angles, and not at knife edges. There the kept wall itself fills the corner, and halfway avoids it only by making that wall thinner than `t`.
- **A flat rim at the drawn height under halfway.** Shelling leaves nothing there to cut. You draw the part `t` taller, shell, and cut `t` off. This works for every lean, since the inner edge is always `t` below. But it is an extra step on *every* box, and shelling closed and cutting at the same height gives the same body, so opening would add nothing.
- **Under square cut off** only a narrowing mouth needs that, by `t·sin(lean)`: 0.17 at 5°.

## 4. When each refuses

- **Flat** refuses where a wall does not reach the opened face (about 130 of the 1902 random openings).
- **Halfway** needs the closed hollow, so it refuses at least where that does, and loses the shallow trays that PR 10439 won. It never refuses for a shallow angle.
- **Square cut off** refuses for neither reason. What is left are unbuilt surfaces: a slanted ellipse, or two curved walls that narrow unequally.

**A second shelling.** Halfway puts four planes at every corner of every rim, a plain box included. They meet again after a move only if both walls lean alike: I get a miss of 0 at 0°/0° and 5°/5°, and 0.007 at 5°/0° for a move of 0.5. Square cut off keeps three planes on boxes and widening cups, so those shell again as on main. Unequal narrowing mouths do not.

## 5. Continuous rules

Let `e(θ)` be the angle of the end from the kept face. What is wanted:
- **90°**: `e` = 90°, a flat rim on a box.
- **180°**: `e` = 90°, the smooth case.
- **Near 180°**: close to 90°, so that little of the opened face is left and nothing jumps.
- **Near 90°**: `e = θ`, flat for a slight lean either way.
- **Near 0°**: `e = θ` for a full wall, or less for less of the opened face. Not both.

**All but one can be had together.** If slight narrowing stays flat, the rule must leave flat at some angle between 90° and 180° that somebody picks. The only angle that nobody picks is 90°, where flat and square are the same end.

| Rule | 90° | near 180° | slight narrowing | corners |
|---|---|---|---|---|
| Halfway, `θ/2` | **45° slope** | good | sloped | none needed |
| Square, 90° | flat | good | tilted | rule needed; sticks out where it widens |
| **Square cut off, `min(θ, 90°)`** | flat | good | tilted | rule only between unequal narrowing walls, or one narrowing and one not |
| Flat, `θ` | flat | **jumps** | flat | none needed |

**A better one, if ends may have two parts:** keep all of the body within distance `t` of a kept face, in any direction. It is continuous, satisfies the face identity by definition, has no corner choice, and gives a rim `t` wide, *flat at the drawn height*, on a narrowing mouth. PR 10226 turned it down, and its price is still real: the rounded block keeps a lip of the opened face `t` wide with a quarter-round underside (a hole of 48 × 28), and every narrowing wall gets a tiny extra round face.

**Does Ev's first paragraph rule out my answer? Yes.** Both properties belong to flat rims and cannot be tuned away. I know of no untold reason that rescues them, and one untold fact makes it worse: **flat also jumps just past 180°**. At `θ` = 190° the opened face, carried on, cuts the kept wall back to a feather edge under its own outer face.

## 6. Recommendation now

**Square, cut off at the opened face.** It gives a flat rim on the box, the pipe and the moulded cup, opens the rounded block square, leaves none of the opened face at shallow angles, and changes smoothly through 90° and 180°. **Likely.** What moved me: in round 2 I chose flat over this because a tilted rim on a narrowing mouth seemed worse than a break at a smooth edge. Ev has now judged both, the break as disliked and the tilt as "kind of sensible". What remains against halfway is the box, and I am **sure** that a 45° knife edge there is wrong.

**If Ev is to choose between two:** *square cut off* and *everything within `t`*. It turns on which part matters more: a bottle whose rim is flat at the drawn height, or a rounded block whose opened face goes completely. I lean to the first of the two rules, because the second puts an extra sliver of a face on every narrowing wall.

**Text for O4 *Opened*:**

> **A shell is the walls of the faces that are kept, and a wall is part of the body.** Where a kept face borders an opened one, its wall ends on the kept face's own normals along that edge, or at the opened face where that comes first. So the rim is flat, in the opened face, where the walls stand upright or the mouth widens. Where the mouth narrows, or runs smoothly into its walls, the end is square and nothing of the opened face is left beside it.
>
> Two kept walls join as their faces do. At an outside edge each runs on into the other, and both are kept. At an inside edge each is carried on, its end included, until it meets the other. Where two ends stand at different heights, the step between them is part of a wall's inner side. With no face opened, this is the closed shell.
>
> No angle is chosen here: at 90° the two kinds of end are the same surface.

**Still weak, and Ev should be told:**
- **Corners** between unequal narrowing walls keep a small step, up to 0.17 at 5° beside upright.
- **A pipe cut on a slant** is flat on one half and square on the other. The end changes kind where the two surfaces are tangent, so it may refuse at first. Main opens it flat today.
- **Main's openings.** In 863 of the 1622 that main builds, a wall narrows. How many still open under this rule has not been run, and it should be before a final yes.

**Not checked:** nothing was built in the kernel. The areas and corners are from `/root/.local/share/cad-work/shell-opening-A/r3.py`, by sampling and by solving planes. Token totals are not readable from here. Round 3 ran from 18:20 UTC to about 18:25 UTC, 2026-12-26 (last clock reading 18:22:52, before writing this).
