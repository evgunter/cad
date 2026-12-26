# Designer C: what an opened shell is

## Recommendation (`likely`)

**Revisit #10226, and change one clause: a wall is part of the body.** An opened shell stays "the walls of the faces that are kept". The wall of a face becomes *the part of the body* within `t` of that face, measured along its normals. So a wall ends on its own normals **or at the opened face, whichever comes first**.

- **Where the mouth widens** (moulded cup), the wall ends flat in the opened face, exactly as on main.
- **Where it is upright**, nothing changes.
- **Where it narrows, or is rounded into the opened face**, the wall ends square, inside the body, as ratified.
- **At corners**, no step face, no joint surface and no "middle of three surfaces" rule is needed. The walls join as the closed shell's walls do.

**Reason.** Material outside the body is what causes the fins at corners, the collision test, the second plane cut on ordinary cups and the slowest openings. Without it, the corner question of #10989 follows from the definition instead of needing a rule.

**The one real cost, and the question for Ev:** a mouth that *narrows* (bottle, reducer, chamfered top) does not get a flat rim in one step. At 5° and `t` = 2 its inner edge lies 0.17 below the outer. If Ev wants that flat in one step, the coherent answer is **B** below (the author says which end), not a rule that picks by geometry.

## Premise check

1. **"Square or flat" is a false pair.** Main's flat end goes wrong only where the mouth narrows towards tangency. The ratified square end goes wrong mostly where the mouth widens. The two agree at 90°, so taking "whichever comes first" changes nothing abruptly there. (`sure`)
2. **The corner has two causes.** One is material standing outside the body. The other is the joint surface, which is only our choice of how to fill a step. (`sure`)
3. **"An opened leaning cup cannot be shelled again" is partly a kernel gap.** By symmetry, two flat walls that lean *equally* and their two square ends still meet in one point after all four move. I computed a miss of 0 for 5°/5° at plan angles of 90° and 120°. With 5°/0° the fourth plane misses by 0.025 for a move of 0.3, so that corner really does split. If an equal-lean cup refuses, the cause is not that the planes part. I did not find out what it is.

**Provenance.** The *Opened* text is commit `00f04a9b6e8`, written by an agent. Ev's own words on this point were a doubt ("i don't know about the outward case. sticking outside the body seems fine to me?") and then "looks good!". Ev was told of the lost flat rim and the small step. Ev was not told of the joint surface, the re-shelling loss, or the parts that would stop opening. The cut-off alternative was also put to Ev as "shell does a cut of its own". Here it is not a cut: it is what "a wall of this body" means, and the closed shell already obeys it.

## The definition, exactly

`t` = thickness, `B` = body. A kept face's wall has an inner side (the face moved in by `t`) and, along each border with an opened face, an **end**. The end is the surface swept by the kept face's normals along that border, where those normals run inside `B`. Where they leave `B`, the end is the opened face itself.

Where two kept faces meet, their walls join as the faces do:
- **At a convex edge** each wall is carried on into the other, and the material is both walls together.
- **At a re-entrant edge** each is carried on, ends included, until it meets the other.

**Every face of the result is therefore a kept face, its moved twin, or an end.** Where two ends stand at different heights, the step lies on a moved twin that is already there, which just grows. This holds by construction: unions and intersections of the pieces have no other surfaces. (`sure` for corners of two kept walls)

Corner heights, with `d1`, `d2` the horizontal depths in from the two walls' rim edges, `a1`, `a2` the tangents of the leans, and 0 the opened plane. An end is at `-a·d` if its wall narrows, and at 0 otherwise.

| corner | convex: the higher end wins | re-entrant: the lower end wins |
|---|---|---|
| both widen or upright | flat | flat |
| equal narrowing | mitre, no step | mitred valley, no step |
| unequal narrowing | line from the outer corner; small step on one inner side | valley, no step |
| one narrows, the other upright or widening | the flat one runs whole; the other stops at its inner side | no step |

- Where both walls narrow, or one is upright, this gives the same solid as #10989's rule. It needs no third surface.
- #10989's awkward "one in, one out" corner gets an ordinary answer. The opened face shows there only as the rim of the widening wall.
- I sampled seven convex corners (1.5 M points each), comparing strict normals with walls "carried on". They agree, except at an obtuse unequal corner (8°/3°, plan 130°), by about 0.013 in volume at `t` = 2. "Carried on" is right there: strict normals would add a sliver face.

## What a user sees (`t` = 2 where a number is given)

| part | main | ratified (#10226) | recommended |
|---|---|---|---|
| plain box, pipe cut square | flat | flat | flat |
| moulded cup, widens 5° | flat | rim 0.17 *above* the mouth; second cut needed | **flat, as main** |
| cup narrows 5° / 15° | flat | inner edge 0.17 / 0.52 below | as ratified |
| neighbours that lean differently | flat | step on a joint surface | table above |
| 60×40×30 block, all edges rounded at 4 | refuses | 52×32 hole | the same hole; shell volume 14 950.7 by slicing |
| plate with a curved side, opened at its top | flat | flat | flat |
| the same, opened at a flat side beside the arc | flat, or refuses if shallow | often refuses at the joint | flat if it widens; otherwise the plate's flat faces run whole and the arc's end is a plane. All corner surfaces are planes or the moved arc |
| box, upright edges rounded, opened at a side | refuses | refuses | defined: flat walls run whole, rounds end square |
| shallow crease, narrowing | rim up to 11 `t` wide, or refuses | square | square |
| L-shaped tray, drafted | flat | contested | flat if it widens, valley if it narrows |
| mouth of several faces | refuses if they share an edge | defined | defined; an edge between two opened faces disappears |
| wedge of a cone widening to its top | opens | refuses | **opens, as main** |
| widening cup, shelled or cut again | works | refuses to shell | **works, as main** |
| narrowing cup with corners, shelled again | works | refuses | refuses until four-surface corners are built |
| pipe cut on a slant, opened at the cut | flat | wavy all round | flat on one half, square on the other |

The last row is the ugliest result. The usual order avoids it: shell first, then cut on the slant. The same order gives a flat rim on any narrowing mouth at full height: draw the part taller, shell it, cut it. That is `[one-way]`, since cutting is the cutting tool's job.

## Why it is right as a final state

- **`[simple.uniform]`**: one sentence covers closed and opened, flat and curved, smooth and creased. No angle selects a kind of end, and the solid varies continuously through both 90° and tangency.
- **A shell never adds material**, and opening one more face never adds any.
- **The new hazard goes away.** #10930 needs a test for an end running into another part of the body. That test is most of the time of an upright opening, and #10930 says it can let a crossing through undecided. An end inside its own body cannot run into the outside of it. Two walls' ends can still meet each other across a narrow mouth, and that check stays.
- **Names get simpler.** With no separate step faces, `RimStep` has nothing to name.

**What it leaves open:**
- The opened face is read again: which end comes first, and the flat end itself. Ev liked that it was not read. The reading is one signed length (lean × `t`). Zero gives the flat end, and in the tolerance band it refuses, as #10930 already does.
- An end can be part flat and part square along one edge (slanted cuts).
- Two *curved* walls that narrow unequally still meet along a marched curve and may refuse at first. So may a narrowing cone or ball wedge beside a flat wall, where the section is a plane–cone hyperbola. These are missing sections, not missing definitions.
- Corners of three or more kept walls, some convex and some re-entrant, should refuse at first.
- A drafted cup that narrows, with rounded corners, keeps #10930's rational patches, with their slow certification and the STEP read-back gap.

**Reversibility:** good. B can be added on top later without changing what this one means.

## The alternatives

**B. The author says which end: `flat` or `square`.** The runner-up, and defensible.
- *For:* a narrowing mouth really has two reasonable rims, and the geometry does not say which is meant (`[intrinsic.no-guess]`, `[intent.stored]`). Every part that main opens stays exactly as it is, slanted pipes included. The rounded block opens with `square`.
- *Against:* two definitions to build and keep. `flat` still refuses near tangency, so the user must know to switch. The choice matters only where a mouth narrows, and there drawing the part taller and cutting already gives flat.
- *Take it if* Ev sees narrowing mouths as everyday parts. `square` should then be the recommended definition above, not the ratified one.

**C. An opened face is a wall of thickness zero: flat at every crease, a square cap where the edge is exactly smooth.**
- *For:* loses nothing that main builds, opens the rounded block, and would generalise to a thickness per face.
- *Against:* it jumps. Beside a flat neighbour the rim is 5.8 `t` wide at a 10° crease, and there is none when smooth. Beside a round the moved wall does not reach the flat until the crease is 18° (`t/R` = 0.05), 37° (0.2) or 60° (0.5). So a part that is smooth opens and one that is almost smooth refuses. It is the kind of switch Ev objected to, with the angle set to zero.

**D. Keep #10226 with #10989's corner rule.** Coherent, but moulded cups need a second cut and cannot be shelled again, a wall can hit its neighbour outside the body, and the opened face is read at one corner anyway. Its gain, that both directions of lean behave alike, is symmetry in the description. The user sees flat against not flat either way.

**E. Keep #10226 with the joint face.** The joint is often not a surface that the kernel has, and it refuses ordinary plates.

**F. Main as it is.** Refuses every rounded top.

**G. Everything within distance `t` of a kept face, in any direction.** Leaves a quarter-round overhang on the rounded block.

**H. Shell only closed; open by subtracting.** The user would have to draw an outline that moves with `t`.

**A surface type** makes none of these easier. That part of #10226 stands, and so does the rule that one routine thickens a set of faces. That routine now takes the body as well as the set.

## Text for O4 *Opened* (replaces the bullets from "The wall of a set of faces" to "gone from the result")

> - **The wall of a face is the part of `B` within `t` of it, along its normals.** So where a kept face borders an opened one, its wall ends on its own normals or at the opened face, whichever comes first.
> - **Walls join as their faces do.** At a convex edge between two kept faces each wall runs on into the other, and both are kept. At a re-entrant one each is carried on, its end included, until it meets the other. With no face opened, this is the closed shell.
> - **`shell(B, t, open)` is the walls of the faces of `B` that are not opened.** It lies inside `B`, and opening another face only takes material away.
>
> It follows that:
> - Every face of the result is a kept face, the inner side of its wall, or a wall's end. Where two ends stand at different heights, the step between them is part of an inner side.
> - The rim is flat, in the opened face, where the mouth widens or its walls stand upright. Where it narrows, or runs smoothly into its walls, the end is square, and its inner edge lies below the opened face. A flat rim there is a plane cut.
> - Nothing asks whether two faces meet smoothly. At 90° the two kinds of end are the same.
> - An edge between two opened faces bounds no wall, and is gone from the result.

*Not yet* list: ends on a border that is neither straight nor a conic, the curved corners above, mixed corners of three or more kept walls, and shelling a body again where four surfaces meet. `docs/GUIDE.md` on #10930 needs its rim paragraph changed to match.

## What the orchestrator needs

- **#10930 is mostly reusable.** Its square ends serve narrowing and smooth borders, and main's flat rim serves the rest. Its step faces, and its test against the body's outside, go.
- **#10989 should be rewritten around this question**, with the narrowing mouth as what Ev gives up.
- **Check before asking Ev:** build a narrowing cup with sharp corners, one cone wedge that widens, and the box with rounded upright edges opened at a side. Then rerun the 1433-opening survey. I expect the plates among the 308 refusals to open, because their corners need only planes and moved arcs. That is by reasoning, not a run (`likely`).
- **Worth filing:** why an equal-lean cup does not shell again, given that its four planes still concur. `a-corner-where-four-planes-meet-has-no-offset` (on `shell/opening-corner`) treats every such corner as splitting.
- **Assumed:** the survey's parts are straight extrusions, so their top and bottom are square to the sides. I built nothing in the kernel.
- **Not read**, as instructed: the 2026-12-26 orchestrator comment, `analysis/` branches, the fork log and `work/shell/log.md`. The diffstat of `shell/opening-corner` showed that it adds one line to the fork log. I did not read that line.

**Confidence:** `sure` that material outside the body causes the fins, the collision test and the extra cut on widening cups. `sure` that two-wall corners need no new surface. `likely` that this is the best final state. `unsure` how much Ev minds the narrowing rim, which decides between this and B.

Calculations: `/root/.local/share/cad-work/shell-opening-C/c.py`. Token totals: not readable from here. Start 07:15 UTC, end about 07:22 UTC, 2026-12-26 (last clock reading 07:19:41, before writing this).

