# Round 2, designer A

**I hold.** An opened shell is the body less a hollow whose kept faces moved in by `t` and whose opened faces did not move, with a step `t` high along an edge where the two run smoothly together. Two arguments changed my reasons and one of my facts. The O4 text gets one sentence rewritten and one recourse added.

## 1. What moved me, and what did not

**From B (the same hollow, but a smooth edge refuses):**
- *"A creased boundary has no canonical thickening at its corners."* **Right, and better than my own argument.** The normal jumps at the corner, so every corner rule for square ends is a choice. It explains why my step is safe: along smooth edges the normal does not jump.
- *"The step is a second case, against `[simple.uniform]`."* **Partly right.** It is a second case, and I should not have presented it as free. It does not change my answer, because B's way round it fails on one of the two parts (section 2).
- *"On the smooth part, the outline to cut is the opened face's own."* **Right only where every edge of the opened face is smooth.** I take it as a recourse there, and also for creases too shallow to reach.
- *Opening the rounds as well gives an inner edge 0.536 below the top.* That runs a moved upright wall on past a **smooth** edge into the round. B's own text refuses smooth pairs, and main refuses the same case on a dome (two equally near answers). With my step, those openings give a flat rim where the rounds began.

**From C (a wall is the part of the body within `t`: flat where the mouth widens, square where it narrows):**
- *"The solid varies continuously through 90° and through tangency."* **Right, and mine does not.** This is the best argument against me. It does not move me, because it is paid for on narrowing mouths, which are common, to gain on near-tangent ones, which I believe are rare.
- *"It jumps: smooth opens, almost smooth refuses."* **Right.** Section 4 says what the person sees.
- *"It is the switch Ev objected to, with the angle set to zero."* **Not right.** Ev objected to a number somebody picked between two ends that were both possible. At a smooth edge the first answer does not exist.
- *"An equal-lean cup's four planes still meet after a second move."* **Right; I checked it** (a miss of 0 at 5°/5°, and 0.021 at 5°/0° for a move of 0.5). So "square-ended cups cannot be shelled again" is a matter of geometry only for unequal leans. For equal ones it is a gap in the kernel. My round 1 table overstated it.

**Against C, new:**
- **On a slanted pipe one edge narrows on one half and widens on the other.** At the two changeover points the lean is zero and the square end is tangent to the opened face. The end has to change kind inside the tolerance band, so this is a split at a tangency, or a refusal. Main opens this part flat today. (`likely`)
- C's corners still need two rules (the higher end wins at an outside corner, the lower at an inside one) and refuse where the two kinds mix. B's point about corners applies to every narrowing mouth in C.

**Mine that neither answered:** a cut cannot restore the flat rim of a narrowing mouth on the part as drawn. C's "draw the part taller" concedes this. Also, no plane flattens a rim on a curved opened face.

## 2. The rounded parts must open

**A refusal is not good enough, and the box opened at its side shows why.**
- **Block, all edges rounded, opened at the top.** Every edge is smooth. "Shell closed, then cut the top's outline through" gives the right body, so a refusal with that recourse would be tolerable here.
- **Box, upright edges rounded, opened at a side.** Two of the side's edges are smooth and two are square. The side's own outline runs from height 0 to 30, and cutting that would take away the top and bottom walls. The right cut runs from 2 to 28, **which moves with `t`**. That is exactly the outline PR 10226 said nobody should have to draw. So the recourse fails on an everyday part, and shell is the only tool that knows the answer.

**Is the step a second rule?** It is a second case of one rule:

> **The hollow is bounded by the body's faces, each moved in by its own distance (`t` if kept, nothing if opened); two that share an edge are carried on until they meet there again, and where they share one normal, so that they cannot, the strip of that normal between them closes the hollow.**

It is not ad hoc in Ev's sense:
- Nobody picks a number. The new edge must lie `t` in from one face and 0 in from the other, and with one normal no such point exists.
- It chooses between nothing. The strip is the only closing face that keeps both neighbours whole up to their edge.
- It is not about openings. Any two unequal distances on a smooth edge need it, so a lid thinned to 0.1 beside a 2 mm wall would too. B's "thin lid" limit therefore leads to the step, not to a refusal.

## 3. The mouth that narrows

**What the person expects:** a flat rim in the face they picked, at the height they drew, with the inner wall running straight up to it. On a bottle or a reducer that rim seals, or takes a weld or a lid.

**With a square end** the inner edge drops by `t·sin(lean)`: 0.17 at 5°, 0.52 at 15° and 1.41 at 45°, for `t` = 2. The mouth then touches a flat lid along one line. To repair it they must draw the part taller by that amount, which depends on `t`. On a chamfered box they must change both the chamfer and the height.

**With a flat rim** somebody who wanted a square end loses the bevel, and has to cut it themselves. I know of no common part that asks for it.

**Where mine stops being expected.** The rim is `t / cos(lean)` wide: 1.00`t` at 5°, 1.04`t` at 15°, 1.15`t` at 30°, 1.41`t` at 45°, 2.0`t` at 60° and 2.9`t` at 70°. Up to 45° I think everyone expects it. By about 60°, twice the wall, it starts to surprise. Past 70° the person probably expected the hole to be the face they picked. This is a judgement, and nothing in the rule reads these numbers.

## 4. Near tangency (`a` = crease between the opened face and the wall's outer face)

| crease | beside a flat neighbour | beside a round of radius 5`t` |
|---|---|---|
| 0° exactly | step, hole edge at the crease | the same |
| 1° | rim 57`t` wide: a body only on a very wide face, else a refusal | refuses; the thickest wall that opens is 0.001 of the one asked |
| 5° | rim 11.5`t`: a body if the face has room, else a refusal | refuses; thickest is 0.02 of it |
| 20° | body, rim 2.9`t` | refuses; thickest is 0.30 of it |
| 40° | body, rim 1.56`t` | body, rim 2.06`t` (it starts to open at 36.9°, with a rim of 3`t`) |

- **Between the wide rim and the step there is always a refusal, when the opened face is flat.** So no small change turns one built body into a very different one. With a curved opened face it can: the dome 0.0001° off tangent gets a lip where a tangent one gets a flat ring. That is a real flaw, and I have no rule without a chosen number that removes it.
- **The refusal can be acted on**, since the thickest wall is known: `R(1 − cos a)`. For example: *"The wall under this round never reaches the face you opened: at 2 mm it tops out below it. It opens up to 0.6 mm. Or make the round tangent to the face, open the round as well, or shell it closed and cut the opening."* (20°, `R` = 10.) At 1° and 5° a thinner wall is no real help, so "make it tangent" should come first there.
- **A flat neighbour that runs out of room** should say so: "the rims would be 23 mm wide and fill the face" (5°, `t` = 2).

C is better than mine in every row from 1° to 20°. I accept that loss.

## 5. A choice given to the person

**Yes, it is right that nobody recommends it**, for a reason beyond "two meanings":
- `flat` would still need an answer at smooth edges. Either it refuses, and the user must learn why to switch, or it has my step, and then `square` has almost no use left.
- `square` brings back every corner question for the sake of a rim that no part on the list needs.
- If a real part ever wants it, it can be added without changing what `open` means. It should then be a choice for each opened face.

I disagree slightly with C on when to take it. If Ev thinks narrowing mouths are everyday parts, that argues for a flat rim as the only meaning, not for a flag.

## 6. Recommendation now

**Hold.** Go back to main's hollow as the definition: kept faces move in by `t`, opened faces stay, and edges and corners are found again where those surfaces meet. Close the hollow along smooth edges with the step. This gives the flat rim everyone expects on every leaning cup, widening or narrowing. It raises no corner question with one opened face, keeps the shell inside the body, and opens both rounded parts, one of which has no fixed outline to cut. Its price is a refusal, with a stated thickest wall, at creases too shallow to reach. **Likely**, up a little from round 1: `sure` over square ends everywhere; `likely` over C, and the deciding fact is that narrowing mouths are commoner than shallow creases; `likely` over B, on the side-opened box.

**If Ev dislikes the step**, B's version is the fallback: the same text without it. The two share everything else, so B and I agree on the main question. Only the smooth edge is open between us, and that is what I would put to Ev as the second question.

**What would change my mind:** a count showing that ordinary parts meet the opened face at 1° to 35° more often than their mouths narrow. That would favour C.

**O4 text.** As in round 1, with the smooth-edge paragraph and the refusal replaced:

> Two of the hollow's faces that share an edge are carried on until they meet there again, so a wall runs on to the opened face and its rim lies in that face. **Where a kept face runs smoothly into an opened one they share a normal, and cannot meet again: the strip of that normal between them, `t` high, closes the hollow.** Whether an edge is smooth is the verdict the body already holds for it, and not an angle chosen here.
>
> A wall that is not smooth with the opened face and does not reach it refuses. The refusal names the wall and the thickest `t` that would open, and offers a tangent edge, opening the neighbour too, or cutting the closed shell.

**Not checked:** I built nothing in the kernel. Before this goes to Ev, please build the side-opened box and the all-rounded block by hand with their steps, and count shallow creases against narrowing mouths on the survey parts. New numbers are in `/root/.local/share/cad-work/shell-opening-A/r2.py`. Token totals are not readable from here. Round 2 ran from 07:22 UTC to about 07:25 UTC, 2026-12-26 (last clock reading 07:23:28, before writing this).
