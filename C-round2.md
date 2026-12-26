# Round 2, designer C

**I move to A's answer:** the kept faces move in by `t`, the opened ones stay, and where the two share a normal a step along it closes the hollow (`likely`). It was alternative C in my first report, and I rejected it for its jump at tangency. I now think the jump costs less than the unwanted rim my own answer gives. A's text needs two corrections, below.

"Material outside the body is the cause" still holds. All three of us have every wall inside `B`.

## 1. What moved me, and what did not

**Moved me:**
- **How each answer fails.** Mine silently gives a rim the person did not ask for on common parts (bottles, reducers, chamfered tops, slanted pipes). No later operation repairs it, since a cut at the drawn height does nothing and a lower one shortens the part. A's refuses on rarer parts (shallow creases), and says so. `[loud-failure]` prefers the second. I had listed both costs, but had not compared them this way.
- **A: the opened face is part of what the person wrote.** They pointed at it, so a rim that lies in it is anchored in intent.
- **Both: one routine, a distance per face.** Main has the staged door for it already (`offset_surfaces_together`). My answer needs a second construction, the swept end, with rational patches on conic borders.
- **Both: asymmetry (B lists my answer as "cut off by the body").** The solid is continuous at 90°, so this is not a defect of definition. But the same cup turned over gets a different kind of rim, and a user sees that.
- **Both: re-use.** Mine keeps four-surface corners and slow patches on narrowing drafted cups. A's gives ordinary corners at every crease.

**Did not move me:**
- **B: "corners between the two kinds still step", so mine needs a rule.** Wrong for my definition. The joining rule is the closed shell's, and the step lies on a wall's inner side.
- **B: "a square end has no canonical corner".** Right about #10226. Not about walls carried on and joined as their faces are.
- **B: refuse at smooth edges.** See 2.

**Mine that neither answered:**
- **Continuity.** A concedes the jump and B avoids it by refusing. Neither shows it to be harmless. I give it up as a cost, not as refuted.
- **An equal-lean cup's four planes still concur**, so the re-shell refusal is not wholly a matter of topology. This matters less now.

**Two corrections to A's text** (both `sure`, worked by hand):
1. **"The two do not meet again" is false in general.** Take an opened flat that runs smoothly into a *concave* round of radius 5`t`. The round's moved twin, carried on under the flat, does reach it, 3.32`t` from the edge (√(6² − 5²)). A dome opened off a cylinder does the same: that is main's 0.218 lip. So "do they meet" and "is the edge smooth" are different questions, and the rule must ask the second. The reason is local: at a smooth edge, the only place `t` in from one face and 0 from the other *at that edge* is along the shared normal. A crossing further off is another place.
   It also means that A's "for a plane opening, two built answers are never adjacent" fails beside a concave round. The rim there is about 3.3`t` wide just off tangent, and a step at tangent. Only the tolerance band's refusal lies between.
2. **A round of radius less than `t`** (a 1 mm fillet, a 2 mm wall) has no moved twin, and the step comes down `t` deep without meeting the side wall's moved plane. The definition gives no body there, so it must refuse and say so. A 1 mm fillet on a 2 mm wall is an ordinary part, so this deserves its own tracker row. #10930's row `an-opening-beside-a-round-no-wider-than-the-wall-refuses` covers a near neighbour of it.

## 2. The rounded block, and the box opened at a side

**They should open.** B's window (hollow it closed, then subtract the top's outline) gives the same body. So a refusal would send the person to redraw, by hand, an outline that the kernel already has, for the only body the request can mean. B says two things could be meant, but the person has already said which: naming the flat top is the window, and naming the top and its rounds is the tray.

**It is a second clause, but not an ad hoc one.** One sentence holds both:

> The hollow of an opened shell is bounded by the kept faces moved in by `t` and the opened faces unmoved, and at each edge between the two it is closed where they meet again, or, where they share one normal, by the piece of that normal between them.

The second half has no constant and no choice. A hollow must be closed, and where two faces share a normal but stand `t` apart, that normal is the only direction the edge gives. The kernel already holds the verdict (`Dihedral::Tangent`), and it refuses in the band. Ev objected to a chosen angle at which the kind of end changes.

**What Ev should be told plainly:** the step is not the limit of the creased answer, so the result does change kind at tangency. If Ev calls that ad hoc too, B's refusal is the fallback, and nothing else in the text changes.

In the side-opened box, the flat top and bottom get 2 mm rims and the rounds get steps. The step meets the moved flat wall and the opened plane in one point. On the smooth edge four faces meet but only three normals, so that corner can be moved again in principle.

## 3. The mouth that narrows

**The person expects a flat rim at the height they drew**, to seat a lid, stand the part upside down or glue it.
- *Given a square end instead*, they lose that seat: only the outer edge touches. The dip is 0.17 mm at 5°, 0.52 at 15° and 1.41 at 45° (`t` = 2). The remedy is to change the part upstream.
- *Given a flat rim when they wanted square* (rare: a uniform lip, or an edge prepared for welding), they lose the constant width.

**Where flat stops being expected.** For a wall leaning 45° (the chamfer) the rim is 1.41`t` wide and still reads as a rim. At a 30° crease it is 2`t`, and at 20° 2.9`t`. By then it reads as a flange, and at 10° (5.8`t`) as a leftover piece of the face that was removed. So I would say expectation fails at creases below about 20° to 30°, where the wall leans 60° to 70° from upright. That is judgement, not measurement. Bottles, reducers and drafted bosses are well clear of it.

## 4. Near tangency

The crease is the angle by which the two faces miss being smooth. The mouth narrows. Rim widths are in units of `t`.

| crease | flat neighbour | convex round, radius 5`t` | concave round, radius 5`t` |
|---|---|---|---|
| 0 (smooth) | step | step | step |
| 1° | 57 wide; refuses on most parts, as the rims meet | refuses | 3.23 |
| 5° | 11.5 | refuses | 2.91 |
| 20° | 2.92 | refuses | 2.02 |
| 40° | 1.56 | 2.06 | 1.40 |

Beside this convex round it refuses below 36.9°.

- **Jumps:** none between two bodies beside the convex round. Beside the concave round, and beside a flat neighbour on a very wide face, a body changes kind across the tolerance band.
- **Words the person can act on:** "The wall of *face K*, moved in by 2 mm, does not reach the opened *face O*: they meet at only 20°. Open K as well, make the two run smoothly into each other, or use a wall thinner than 0.6 mm." The bound is `t < R(1 − cos a)`, here with `R` = 10 mm. It is exact for a round beside a flat, so the message can state it there. For other pairs it should give the first two only.
- **For rims that meet:** "the rim would be 23 mm wide, and the opened face has no room for it."

A 5° to 35° crease beside a round is the real loss. A's request stands: count those on the random parts.

## 5. A choice given to the person

**Yes, it is right that nobody recommends it now.** I called it the runner-up because, under my answer, narrowing mouths needed a way to be flat. With flat as the rule that need is gone. What would be left for `square` is a shallow crease or a uniform lip, and nobody has asked for either.

It can be added later without changing what an existing document means. If it is, its definition should be the one in my first report (inside the body, walls joined as their faces are), since that needs no step faces.

## 6. Recommendation

**An opened shell is the body less a hollow whose kept faces have moved in by `t` and whose opened faces have not moved, with a step along the shared normal where the two run smoothly into each other.** This replaces *Opened* in O4, and #10989's corner question falls away. Every rim beside a crease lies in the face that was opened, every creased corner is made of surfaces already there, and the rounded block opens. The price is a refusal at shallow creases beside convex rounds, a wide rim beside flats, and a change of kind at tangency. **Confidence:** `sure` that leaving square ends everywhere is right; `likely` on flat over my first answer; `likely` on the step over a refusal. The count of openings refused at shallow creases could move me back. If it rivals the number of narrowing mouths, my first answer is the better one.

**Text for O4 *Opened*** (A's, corrected):

> *Opened* (`shell_open`). **An opened face stays where it is while the kept ones move in.** `shell(B, t, open)` is `B` less the hollow bounded by the kept faces moved inward by `t` and the opened faces unmoved. With none opened, that is the closed shell. The result never leaves `B`.
>
> - **At a crease**, the edges and corners of the hollow are found again where its surfaces meet, as in the closed shell. So a wall runs on until it meets the opened face, and its rim lies in that face.
> - **Where a kept face runs smoothly into an opened one**, the two share one normal along their edge and stand `t` apart on it. The hollow is closed there by the step between them, along that normal. A place further off where the two surfaces happen to cross is not that edge moved. Whether an edge is smooth is the verdict that the body already holds for it.
> - **An edge between two opened faces** bounds no wall, and is gone from the result.
>
> A wall that meets the opened face at a crease and does not reach it once moved refuses, naming both faces. So does an opening beside a round of radius less than `t`, which has no inner side for the step to meet.
>
> **One routine moves the faces of a body, each by its own distance**, and shell is its caller. Any other operation that moves or thickens faces calls the same one.

*Not yet* (as I read it): the step; mouths of several faces that share an edge; four or more opened faces; a step along an edge that is neither straight nor a circle; two openings out of smooth faces that meet at an edge at different slopes.

**Before it goes to Ev:** build the step once on the rounded block and once on the side-opened box, and get the shallow-crease count. I built nothing in the kernel. Start 07:22 UTC, end about 07:25 UTC, 2026-12-26. Token totals not readable.

