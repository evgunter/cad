# Round 2: cut the wall square to the opening, not square to itself

## Recommendation

**Change what *square* means: a wall ends square to the face that is opened. Where a wall leans in over the opening, its inner side turns `t` below that face and goes straight out through it.** (*likely*; I withdraw my first answer)

Every rim then lies in the opened face, at the height that was drawn. The chip goes, by the same rule that handles everything else, and nothing needs refusing for it. A wall that stands upright, leans out, or runs smoothly into the opening through a round ends exactly as it does today. Picture: `ends.png` (top row the first proposal, bottom row this; chamfers of 0.4t, 0.7t and 1.2t, rounds of 0.4t and 1.3t, a side 15° in, a side 15° out).

**What moved me** is an argument about the mode, not the reaction to the picture. Neither report asked whether "straight in along the kept face's normals" is the right end, since it was ratified. Two facts say that it is not:

- It lets the *face's* slant decide which way the rim faces. A chamfer's slant then shows at the opening however small the chamfer is. That one cause makes the chip, the dipped rim, the steps at corners, and the need to carry faces on.
- PR 10989 told Ev that no rule gives a flat rim on a box, no jump at a smooth edge, and no step at a corner. The proof assumed that a wall ends on *one* strip, from the edge to the moved face. With a flat rim and then a straight side, all three hold. **That claim was wrong, and Ev chose three modes on the strength of it.**

## 1. What "uniform" rested on

It rested on "every kept face alike has a wall `t` thick, with an end of its own". That holds, but it is uniform treatment of *faces*, and a person judges the *opening*.

The chip is a consequence of both rules together. Square cuts any slanted wall into a point that hangs over the hollow: at a chamfer of 1.2t, and at a side that leans in. There it is the whole end of the wall, and reads as a bent sheet cut off. My rule added the side's flat rim above it, which left the point standing alone. With an upright side and a 45° chamfer it shows for legs of 0.29t to t; with the side 10° in, for about 0.24t to 0.84t. The round has none because it is level where it meets the top, so its wall goes straight down. **Under the new rule every wall does what the round's does.**

## 2. What the person wants, and the rule that gives it

A person who opens a block with a broken edge wants a hole through the top: a level rim, sides that go straight in, and the wall `t` thick below. The rule, exactly:

> In the last `t` below the opened face, the hollow is what the moved faces leave there, together with everything that lies straight out from the hollow at depth `t`.

- **Chamfer, 45°, upright side.** Leg up to 0.59t: flat rim from the leg to `t`, inner side straight. That is the plain box with its edge chamfered. Leg above that: the inner side jogs in at 45° below depth `t`, by the leg less 0.59t, and then goes straight out. The rim is 0.41t wide from a leg of 0.59t up.
- **Round.** r < t: flat rim from r to `t`. r ≥ t: straight down from the round's edge. Both as before.
- **Side leaning in by a.** Flat rim, `t(1 − sin a)/cos a` wide: 0.92t at 5°, 0.41t at 45°. The inner side has a bend `t` below it.
- **Side leaning out.** Flat, as today, with no bend.
- **Corner.** All rims lie in one plane, so there is no step at any corner, whatever the leans, and three walls are no harder than two.
- **Re-entrant edges, and walls two or more faces away.** Nothing to say: the hollow at depth `t` already accounts for every wall. No face is carried on past its neighbours to the opening.
- **Two opened faces side by side.** Each wall ends by the rule at each face that it comes to.
- **Flat and mitred** are unchanged. Mitred starts from the same place, `t` below the opened face, and cuts back to the edge instead of straight out.

**Jumps, computed on sections** (`straight.py`): none as a chamfer vanishes, at leans of 20° out to 20° in. None at a tiny flat between the side and a chamfer, where the first proposal jumped. A round cut into flats now tends to the true round. In 3-D (`corner2.py`) the corner goes to the unchamfered one for all three pairs of leans. A tiny cove or step at a re-entrant edge still keeps a wall behind it, as in every mode.

**What it gives up.** A wall that leans in is thinner than `t` over its last `t`. Measured square to its face it is `t/(1 + sin a)` at the rim: 0.92t at 5°, 0.59t at 45°, and never under t/2. A narrowing mouth shows a bend inside. It sat in PR 10226's list as "an opening goes straight up from the hollow", and was dropped for a kink at every leaning wall. Letting a wall that leans out run on to the opened face removes half of those kinks. The other half stand against a dipped rim, steps and the chip.

**Where it has no answer.** Along a curved opened face "straight out" means along that face's own normals, and the side is a surface that the kernel may not have; there it refuses. *Unsure* how often. On a flat opened face the side is a plane, a cylinder, or the straight sweep of the edge at depth `t`. For a tray between `t` and `2t` deep, the side goes down to the floor's wall and stops.

## 3. If the old square stays and something must refuse

Three lines are possible. I would take none of them over section 2.

| the sentence | refuses | allows | trouble |
|---|---|---|---|
| **R1.** "An end may not stand out below another wall's rim" | only the chip: 45° legs of 0.29t to t; the range shifts with the lean | smaller and larger chamfers, all rounds beside an upright side | a refused band between two that open: enlarging a chamfer goes from yes to no to yes |
| **R2.** "A wall that does not touch the opened face may not reach it" | every chamfer with leg < t and every round with r < t (upright side), at a corner too | larger ones, all plain edges | one line, at about `t`, but a 1 mm round with a 2 mm wall refuses, and a leg of zero opens |
| **R3.** "No slanted face beside an opening" | every chamfer, every side that leans in | upright and outward sides, rounds | refuses every narrowing mouth, the case that square was made for |

**If Ev wants a refusal, R2 is the one**: one sentence, one line, and a real way round. The refused person shells the plain box first and then breaks the edge, which for a leg or radius under `t` gives the flat rim with no chip. An imported part has no such way. The loss is large: a small break on the outer rim is everyday, and thick walls make it worse.

## 4. The page, and what Ev should see

In place of O4's *Square* bullet:

> **Square**: square to the opened face. A wall's inner side follows the moved face to where that is `t` below the opened one, and from there goes straight out. Where the moved face leads outward it is followed all the way. Every rim lies in the opened face.

The words on strips become "at an opened face its inner side ends as the *mode* says". The sentence on two square ends at different heights goes, as there are none. "One wall's end does not cut another's" stays true and needs no text of its own.

**Principles.** `[simple.uniform]`: one rule for the opening, with no case for smooth edges, chamfers, corners or walls that do not touch. `[intrinsic.no-guess]`: no threshold on a chamfer. `[one-way]`: *flat* now differs from *square* only at a wall that leans in, and Ev may ask whether it is still needed. I would keep it: it alone keeps the full wall up to the rim there, with no bend.

**This changes a ratified mode** that Ev agreed to in PR 10989 ("cut off square", the GUI's start), so it is Ev's to decide. The PR should say that the "no such rule" argument was wrong.

**Show Ev beside it:**
1. **Square as it stands, with R2.** Full thickness up to a slanted end; small breaks refuse. The closest to what Ev wrote.
2. **Square as it stands, with the first proposal.** The chip.
3. **Square as it stands, with the side ending at its own edge.** A ridge and a ledge at every small round.

**One question:** "Should *square* mean square to the opening, not square to the wall?" On a no, R2.

**Confidence.** That the rule removes the chip, the steps and the convex jumps: *sure* for flat faces and rounds in section, *likely* for curved walls in general. That it is better than square with R2: *likely*. It turns on whether a level rim matters more than full thickness in the last `t` of a wall that leans in. If that thickness matters more, the old square is right and its slanted ends come with it.

**For the orchestrator.** Nothing was run in the kernel. Much of PR 10930's `square.rs` (strips, feet, steps at corners) would go. The closed hollow with each opened face's outline taken straight out is most of the new body, and walls that lean out are flat's. The kernel refuses a hollow that has no face for a small chamfer or round, and that must be mended first (the row that PR 12367 files). I have not checked whether a mouth so made can be shelled again.
