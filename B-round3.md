# Round 3, designer B

**In short: Ev's rule is sound, and it is the only candidate with corners that need no rule. But it puts a 45° bevel with a knife edge on the plain box and pipe, which Ev was not shown. I would put the choice to Ev between halfway and "square, cut off at the opened face", and I lean to the second, `unsure`.**

## 1. The rule, exactly

**Reading.** Yours fits: the end is the surface through the shared edge that makes θ/2 with each face. Equivalently, its direction is halfway between the two inward normals, which at a smooth edge is the shared normal, so it "matches the smooth join exactly". I tried two other readings (halfway between the flat end and the square end; halfway between the opened face and the wall's normal). Both give 45° at a smooth edge, so neither fits.

**What it is.** The halfway surface is the mitre of the closed shell: the moved opened face and the moved kept face meet on it. Its inner edge is always the closed hollow's edge, exactly `t` below the opened face, at every θ. So the rule is one sentence:

> Make the closed shell. Each face owns the part of the wall between it and its moved twin, out to the mitres with its neighbours. Opening a face takes its part away.

- **Flat faces:** the end is the bisecting plane, `t / sin(θ/2)` wide.
- **Curved faces:** the end is the strip of straight lines from the edge to its twin on the closed hollow. That is a plane for two parallel lines (a plate's arc side beside an opened flat side), a cone for two coaxial circles (a pipe), and a rational ruled patch otherwise, which #10930 already makes. The true equidistant surface is not needed.
- **Inside corner (θ over 180°):** the same formula; the end leans the other way, stays in the body, 2.83 wide at 270° for `t` = 2.
- **Two kept walls that lean differently (the original case):** it is solved. The two ends and the walls' own mitre all contain the line from the outer corner to the closed hollow's corner, since that line is equidistant from all three faces. The ends meet along it like a hip roof, with no step, at any leans. Sure for planes; for curved walls it holds because both strips end on that same segment.
- **Beside a second opened face:** the edge between two opened faces is gone, and ends towards each meet on the same line as above.
- **Hollow shallower than `t` under the opened face** (a tray between `t` and `2t` deep): the closed hollow does not exist, so by the sentence above it refuses. Flat rims open these today (#10439). A definition by nearness could still give a body (floor plus sloping stubs), but I would refuse it.

## 2. Ev's identity

Write `f(θ)` for the angle between the kept face and the wall's end.

- **Sets of faces.** For disjoint face sets `K1`, `K2`: `wall(K1 ∪ K2) = wall(K1) ∪ wall(K2)`, without overlap. It holds exactly for halfway, corners included, because the pieces partition the closed shell. It needs `2·f(θ) = θ`, so halfway is the only rule with it. Flat rims give the union with overlap at ordinary edges, and miss a `t × t` square at an inside corner (4 mm² at `t` = 2).
- **Solids, split by a cut, each part opened at the cut.** Cut a box across its walls, shell each half opened at the cut face, and put them back. Halfway **fails**: each half ends in a 45° bevel, and the union has a V-groove round the whole inside, `2t` wide and `t` deep (cross-section `t²` = 4 mm²). Flat rims **hold**: the two parts need `f(θ1) + f(θ2) = 180°` with `θ1 + θ2 = 180°`, and with `f ≤ θ` that forces `f(θ) = θ`. It fails for flat only where a face of one part is within `t` of the other. "Square, cut off" holds only for cuts square to the wall.
- **Solids that overlap, with literal set minus** (an L made of two bars): no rule that stays inside the body holds, because the union's wall at the inside corner lies in `A ∩ B`. Halfway misses `2t²`, flat misses `t²`.

So there are two identities, and each picks out one rule: additivity over faces picks halfway, and "shell then cut equals cut then open" picks flat. Ev should know that the second one is lost.

## 3. What a person gets under halfway (`t` = 2)

| Part | θ | End | Left of the opened face |
|---|---|---|---|
| Box, straight pipe | 90° | 45° bevel 2.83 wide; a 45° knife edge at the drawn height, inner edge 2 below; a pipe ends in a cone | only its outer edge |
| Moulded cup, widens 5° | 85° | 42.5°, 2.96 wide | nothing |
| Bottle, narrows 5° | 95° | 47.5°, 2.71 wide | nothing |
| Rounded block | 180° | square, 2 high: the same body as before | nothing |
| Wall at 10° to the opened face | 170° | 85°, 2.008 wide: nearly square | nothing |
| Sharp wedge | 10° | 5°, 22.9 wide: a 5° feather | nothing |

- **The wall is thinner than `t`** over the last `t / tan(θ/2)` of every wall beside an opening (the last 2 mm on a box), down to nothing at the edge. No other candidate does this.
- **A flat rim at the drawn height:** draw the part `t` taller and cut it at the drawn height. That works at every θ, because the inner edge is always `t` below, and it then gives exactly the flat-rim body. But the drawn height must read the wall thickness, and every ordinary cup needs it.

## 4. Refusals, and shelling again

- **Against flat rims:** halfway never refuses for a wall that does not reach the opened face, so the 37 shallow openings and the rounds below 37° open. It refuses trays between `t` and `2t` deep, and an opened round of radius at most `t` (its twin does not exist).
- **Against the closed shell:** nothing new but the kind of the end strip. Every edge and corner it uses is already the closed hollow's. It is the simplest of all the candidates to build.
- **Shelled again:** every rim corner joins four faces (two walls, two ends), on the plain box too. So no cup with corners shells again until four-face corners are built. A round pipe still does. This is worse than flat rims and than #10226.

## 5. Every continuous rule

Four things are wanted:

1. A flat rim at 90° (`f(90°) = 90°`): the box and the pipe.
2. A square end at 180°, reached without a break (`f → 90°`).
3. Staying in the body near 0° (`f ≤ θ`).
4. Corners that need no rule.

| Rule | `f(θ)` | 1 flat at 90° | 2 smooth at 180° | 3 in the body | 4 corners |
|---|---|---|---|---|---|
| Flat, with the strip | θ, then 90° at 180° | yes | **no: breaks** | yes | yes |
| Square everywhere | 90° | yes | yes | **no** | **no** |
| Square, cut off at the face | min(θ, 90°) | yes | yes | yes | **no**, where a mouth narrows |
| Halfway | θ/2 | **no** | yes | yes | yes |

Among these, 1, 2 and 4 cannot be had together: rule-free corners come either from every end lying in the opened face (θ) or from every end passing through the closed hollow's corner (θ/2). I found no better function. Any curve that is flat near 90° on both sides and returns to 90° at 180° must turn round at an angle someone picks.

**Does Ev's first paragraph rule out flat with the strip?** Yes, in my judgement. Both properties were described to Ev correctly, and they are Ev's to weigh. I said in round 2 that the fallback, if Ev rejected the break, is "square, cut off". What Ev has not been told is on the other side: the picture had no box, and the PR's table says "flat rim" for it under both rows. Under halfway the plain box is bevelled to a knife, the wall is thinner than `t` at every opening, and cut-then-open no longer equals shell-then-cut.

## 6. Recommendation

**What moved me.** I withdraw my round-1 claim that a set of faces has no canonical thickening at a corner: the mitre partition is one, and Ev's rule is it. I also drop flat-with-the-strip, on Ev's judgement of its two properties.

**I would put the choice to Ev between halfway and "square, cut off at the opened face".** It turns on whether an opened box must keep a flat rim and a wall of full thickness in one step; if it need not, halfway is the simpler and more principled rule, and flat rims become "draw `t` taller and cut".

**My lean is "square, cut off", `unsure`.** My reason is one I can state without reference to custom: shelling promises a wall of thickness `t`, and halfway breaks that beside every opening, on the commonest parts. "Square, cut off" breaks nothing there, is continuous, and leaves nothing of the opened face at a shallow angle. Its price is that the original corner question returns where a mouth narrows unequally, with steps and four-face corners, and that it has neither identity. If Ev, knowing the box is bevelled, still prefers halfway, I would not argue further: it is coherent, and the cheapest to build.

**Text for O4 *Opened*, if halfway:**

> *Opened* (`shell_open`). **Each face owns its part of the wall, and opening a face takes that part away.** In the closed shell, the wall between a face and its moved twin ends at the mitre with each neighbour: the surface from the edge they share to the edge their moved twins share. `shell(B, t, open)` is the closed shell less the parts of the opened faces.
>
> So a wall beside an opened face ends halfway between the two: at 45° on a square edge, and square where the two run smoothly together. Its inner edge is the closed hollow's edge. Nothing of an opened face is left, the result never leaves `B`, and the wall is thinner than `t` beside an opening. A flat rim is a second step: a part drawn `t` taller, cut at the height wanted.
>
> The walls of two disjoint sets of faces together are the wall of their union. **One routine makes a set of faces thick**, and shell is its caller.
>
> *What refuses*: whatever the closed shell refuses, so a hollow must exist under an opened face.

**Text if "square, cut off":** designer C's round-1 text stands as written; I have nothing to add to it.

**For the orchestrator.**
- Show Ev the box and the pipe under halfway before asking. That is the one fact that could change the answer.
- I computed widths and angles by formula (script in my directory); the hip-line claim at corners is by argument, not built.
- A side note, not a proposal: flat and halfway are the two ends of one family, "the removed face had a wall `d` thick", with `d` = 0 flat and `d` = `t` halfway. Only `d` = `t` has an answer at a smooth edge.
- Round 3 started 18:20 UTC and ended 18:27 UTC, 2026-12-26. Token totals are not readable from here.
