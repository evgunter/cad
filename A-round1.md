# Designer A: what an opened shell is

## Recommendation

**Yes, revisit it. An opened shell should be the body less a hollow whose kept faces have moved in by `t` and whose opened faces have not moved.** So a wall ends where it runs into the opened face, and its rim lies in that face.

One addition is needed. Where a kept face runs *smoothly* into the opened one (tangent planes coincide along their whole edge), the moved wall and the unmoved face stand `t` apart along one shared normal. The step between them along that normal, `t` high, closes the hollow. That step is the "square end", and it exists only there.

**Why, in short:**
- It is the closed shell's own definition, with a distance per face in place of one distance.
- Every corner is then where three surfaces that are already there meet, so the corner question of PR 10989 does not arise.
- It opens the rounded box, which is what PR 10226 was for.
- It keeps every opening main builds today at a crease.

**What it costs:** a wall that meets the opened face at a shallow but real crease gets a wide rim, or refuses. The 2026-12-23 decision avoided that, and this one does not.

Confidence: **sure** that square ends everywhere is the wrong final state; **likely** on the smooth step as the right addition.

## Corrections to the premise

1. **Two different defects were treated as one.** Main fails where a wall is tangent, or nearly so, to the opened face. The decision changed how *every* wall ends to repair that, and so moved the trouble from rare edges to every corner between unequal walls. The missing concept is small: what bounds the hollow where two faces with one normal move by different distances.
2. **O4 now contradicts itself in spirit.** It opens with `shell(B, t) = B − offset_inward(B, t)` and "The offset lies inside the body by construction" (Ev approved that definition in PR 907). *Opened* then allows a wall outside `B`, which no subtraction from `B` gives. One has to give way, and I would change *Opened*.
3. **"A plane cut at the opened face's height flattens it" holds only for a mouth that widens.** On a narrowing 5° mouth at `t` = 2, the square end's inner edge is already 0.174 *below* the opened face. A cut at that face changes nothing, and a lower one shortens the part. To get main's rim you must draw the part taller. A curved opened face has no plane to cut with at all. So "a cut makes a square end flat, and nothing makes a flat one square" was a weaker argument than it sounded.
4. **"Shell reads nothing of the opened face" is not a virtue in itself.** The user pointed at that face. Reading it is anchored in what was written (`[intent]`).
5. **Provenance.** `git log -S` finds *Opened* in commit `00f04a9b6e8` (PR 10226), agent-written. Ev's "looks good!" followed two stated consequences: the lost flat rim and a small corner step. Ev had not been told what surface closes that step, that ordinary plates would refuse for it, or that a leaning cup could not be shelled again. "Sticking outside the body seems fine to me?" answered whether to trim a square end, not whether to have one.

## Text I would put in O4, replacing *Opened* down to "One routine…"

> *Opened* (`shell_open`). **An opened face stays where it is while the kept ones move in.** `shell(B, t, open)` is `B` less the hollow bounded by the kept faces moved inward by `t` and the opened faces unmoved. With none opened, that is the closed shell. The result never leaves `B`.
>
> Each edge and corner of the hollow is found again where its surfaces, so moved, meet. So a wall runs on until it meets the opened face, and its rim lies in that face.
>
> **Where a kept face runs smoothly into an opened one, the two do not meet again**: they share one normal along the edge, and stand `t` apart on it. The hollow is closed there by the step between them, along that normal. Whether an edge is smooth is the verdict the body already holds for it, and not an angle chosen here.
>
> A wall that is not smooth with the opened face and does not reach it refuses, and says so.
>
> **One routine moves the faces of a body, each by its own distance**, and shell is its caller. Any other operation that moves faces calls the same one.

*Not yet* entries: the smooth step itself; mouths of several faces that share an edge; a step along an edge that is neither straight nor a circle. PR 10226's second decision (no surface type) stands: nothing here needs one.

## Why the smooth step raises no corner question

With one opened face `O`, a step along a smooth edge contains `O`'s own normal. Two steps that meet at a corner of `O` both contain the normal line through that corner, so they agree exactly, whatever the walls do. A step next to a creased wall meets that wall's moved surface and `O` in an ordinary three-surface corner. I checked this with a wall leaning −5°, 0° and +5° beside a smooth round: a single point each time.

Several opened faces have one exception: two openings that meet at an edge of the body, each cut out of a smooth face, at different slopes. That refuses.

Steps are planes for straight edges, and planes, cylinders or cones for circular ones. The rational patches that PR 10930 needs for leaning ends go away.

**Is it an ad hoc rule again?** The rejected rule had a chosen angle. This one asks whether two equations have a solution. The new edge must lie `t` in from one face and 0 from the other: with two normals that is a point, with one normal it is impossible. The kernel already decides the case (`Dihedral::Tangent`) and refuses in the band between.

## What a user sees

60 × 40 × 30 mm parts, `t` = 2, opened at the top unless said. *Square* means the ratified text.

| Part | Proposed | Square ends everywhere |
|---|---|---|
| Plain box, pipe | flat rim, `t` wide | the same |
| Cup, walls 5°, widening or narrowing | flat rim 2.008 wide at the drawn height; volume 14077 (narrowing), 17209 (widening) | rim leans, inner edge 0.174 above or below |
| Walls at 5° beside upright | flat rim, corner is a point | step of 0.174 |
| 5° out beside 5° in | flat rim, corner is a point | step of 0.349 |
| All twelve edges rounded, R 4 | 52 × 32 hole, sides upright and 2 high; volume 14950.7 (sampling gave 14953) | the same body |
| Same block, top *and* its rounds opened | flat rim `t` wide at height 26, where the rounds began | the same |
| Upright edges rounded, opened at a side | hole bounded by steps at the two rounds, and by 2 mm flat rims at top and bottom | refuses (PR 10930) |
| Top edges chamfered 45°, opened | flat rim 2.83 wide | rim at 45° |
| Plate with an arc side | builds as on main | many refuse: the 308 of 1433 |
| Shallow crease | wide rim or refusal, below | builds if its corners do |
| L-shaped tray, walls leaning | flat rim; the inside corner is three planes | a gap to fill |
| Box opened at top and front | one L-shaped rim across both faces; unbuilt on main, needs PR 10930's kind of rim surgery | builds |
| Cup shelled again | sharp-cornered leaning cup: every rim corner has three planes; solved at 0.5 mm, inside and out | refuses |
| Cut again, exported | planes and the walls' own surfaces | STEP does not read back over rounded corners |

By PR 10930's own table a drafted, rounded cup takes 2.4 to 3.6 s with square ends, and 0.025 s on main.

**The shallow crease, plainly.** Beside a flat neighbour the rim is `t / sin a` wide: 1.4`t` at 45°, 2.9`t` at 20°, 5.8`t` at 10°. A convex round of radius `R` reaches the opened face only if `cos a ≤ 1 − t/R`: from 11° at `t/R` = 0.02, 26° at 0.1, 37° at 0.2, 60° at 0.5. Below that it refuses. The refusal should name the kept face and offer: open that face too, make the edge truly tangent, or use a thinner wall.

**There is a jump at tangency.** For a plane opening, refusals lie between the wide rim and the step, so two built answers are never adjacent. With a curved opened face they can be. A cylinder of radius 0.5 opened at its dome, `t` = 0.05, ends in a flat ring if tangent, and in a curved lip 0.218 high if 0.0001° off. Main builds that lip today. Square ends have no such jump, which is their best remaining argument.

## The alternatives, as final states

- **Square ends everywhere, with the joint face** (ratified). Reads only the kept faces, is continuous in every angle, and opens shallow creases. It lost because its corners need surfaces the kernel lacks, on ordinary plates; it needs a second operation for the ordinary flat rim, and cannot give that rim at the drawn height on a narrowing mouth; and it is a dead end for a second shell.
- **Square ends with PR 10989's corner rule.** Repairs many corners. The other two objections stand, some corners still refuse, and it reads the opened face after all. A median of three surfaces is a rule nobody drew. That such a rule is needed is the sign that the ends are the wrong ones.
- **Main as it is, with smooth edges refusing.** Coherent, and the simplest: no step. The way through is to cut the block below its rounds and open the cut face. It lost because the rounded box, and a box with round uprights opened at its side, are everyday parts with one natural answer. **It is the fallback if Ev dislikes the step**, and nothing else in the text changes.
- **The step wherever the wall does not reach**, smooth or not. Opens the 20° case. It lost because the rim leaps from about 3`t` wide to nothing as the angle passes a value set by `t` and `R`. Going there later only turns refusals into bodies, so it stays open.
- **Straight up from the closed hollow** (its ceiling pushed out through the opened face). Always a flat rim, continuous, no unequal corners with one opened face, and the same rounded box. It is the best continuous rule. It lost because its rim is `t·tan(a/2)` wide, so walls get thinner than `t` (0.41`t` at a 45° crease); every leaning cup gets a kink `t` below its rim, with four surfaces at each corner there; and a tray shallower than `2t` with a floor of `t` has no hollow to push from.
- **Everything within `t` of a kept face.** One line, no corners. It leaves a quarter-round overhang on the rounded box, with a strip of the removed face on it.
- **The user says flat or square.** Honest about intent, but square brings back every corner question for a rim nobody has asked for. It can be added later as a separate choice if someone does.

**Reversibility:** going from this to more square ends later only adds. Nothing is released, so either direction is open.

## Principles

- `[simple.uniform]`: closed and opened are one sentence, with a distance per face.
- `[one-way]`: one routine moves faces. Main already takes a distance per face with 0 holding (`offset_surfaces_together`), and PR 10439 already leaves the opened face still. This answers Ev's wish that the logic be shared.
- `[intent]`: the opened face the user named decides the rim.
- `[loud-failure]`: a wall that never arrives refuses.

It also answers Ev's first question, why shell gets to choose: it no longer does. The faces, moved and unmoved, bound the hollow.

## What to do with the open PRs

- **10989:** rewrite to this question. The corner rule falls away.
- **10930:** do not merge as it stands. Worth keeping: the square end along smooth edges only, the list of ends for a rim and its names, mouths of several faces, the holed faces, and the check that no end runs into another face. Drop the leaning ends, rational patches and corner steps.
- **`docs/GUIDE.md`:** keep the flat rim. "Name every face of a surface or none" can go once steps exist, since two coplanar faces meet smoothly.
- **Tracker:** `a-wall-does-not-end-square-at-an-opening` needs a new title and scope. `opening-a-wall-tangent-to-a-fillet-cylinder-refuses-at-the-axial-azimuth` and `opening-a-tangent-dome-ties-at-the-lift` are answered by the step.

## What I could not check

- **How many openings square ends would build that this refuses.** The 1433 counts only what main builds, so it is blind to square ends' gains at shallow creases. This is the one number that could weaken the case. Please have it counted on the same random parts, by crease angle.
- That the step builds in the kernel. A subtraction by hand gives the rounded box a valid body (the tracker row). The side-opened box I worked only on paper.
- Whether a rounded box *opened by steps* can be shelled again. Where a step ends on a smooth edge, four surfaces meet but only three directions, so a point exists; whether the kernel finds it I do not know.
- The claims in the brief about 308 of 1433 and about reshelling I took as given. The code comments on `offset_planes_together` agree with the second.

**Confidence:** flat rims dissolve the corner question for one opened face, **sure**. The step is consistent at all its corners for one opened face, **sure**; for several, **likely**. No opening main builds at a crease is lost, **likely**, since only smooth edges change. Refusing shallow creases is acceptable, **likely**, pending the count.

My calculations are in `/root/.local/share/cad-work/shell-opening-A/c.py`. I did not read the excluded comment on PR 10989 or the excluded files and branches, and I posted nothing and filed no defects. Token totals are not readable from here. Start 07:15 UTC, end 07:22 UTC, 2026-12-26.
