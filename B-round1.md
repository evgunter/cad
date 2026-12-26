# Designer B: what an opened shell is

## Recommendation (likely)

**Yes, revisit #10226, and go back to the boolean.** An opened shell is `B − C`, where `C` is the hollow: every kept face moved inward by `t`, every opened face moved by nothing, and each edge and corner found again where the moved surfaces meet. This is what main builds since #10439 ("an opened face is no wall, and stays where it is"). It should be the definition, and not a *Not yet* on the way to square ends.

The reason: "the kept faces made thick, each ending on its own normals" is not a definition at a corner. A set of faces with a creased boundary has no canonical thickening where two boundary edges meet, because the normal jumps there. So every corner rule is a choice: the joint face in O4, the "middle of three surfaces" in #10989, a flat fill. That is why "there are no good answers". Under the boolean a corner is just where two moved walls and the opened face meet, three surfaces, the same as every corner of the closed shell.

Where the hollow never reaches the opened face (a flat top that runs smoothly into rounds), the boolean has no answer and refuses with two recourses: open the rounds as well, or cut a window. That refusal is the one real cost. I think it is the right loss, argued below.

## Premise check

- **The brief's framing "where, and in what surface, do the walls end" already assumes walls that end.** Under the boolean no wall "ends": the hollow has a boundary, and the opened face is part of it. The question that needs an answer is "what is the hollow of an opened shell".
- **O4's title says "a shell is a boolean by definition", and *Opened* silently stopped being one.** The opened shell of #10226 is not `B − anything`: it can stick out of `B`. The closed and opened shells are "one sentence" only in words. The closed one never needs an end, and the end is where all the trouble is.
- **The objection to "opening is a subtract" in #10226 holds only where the flat rim works.** It said the user would have to draw the hollow's outline, which moves with `t`. That is true of a box. On the rounded block the hole *is* the opened face's own outline (52 × 32), which the user has and which does not move with `t`. So the two cases are complementary: where the walls reach the face, shell opens it; where the face is smooth with its neighbours, a cut of the face's outline does. This answers Ev's first question on #10226 ("is the opening a part of the shell tool or a subtract?"): both, for different parts.
- **Provenance.** The *Opened* text was agent-written (commit `00f04a9b6e8`, 2026-12-23) and approved with "looks good!" after Ev was told of the lost flat rim and "a small step". Ev was not told what closes the step, nor of the lost second shelling, nor of the 308 refusals. Ev's own words ask for no square end. They object to an ad-hoc rule, and ask that thickening logic be shared. Weigh it as approved in passing on incomplete facts.
- **Ev's "sticking outside the body seems fine to me?"** was a probe of an asymmetric rule (cut what sticks out, keep what falls short). Under the boolean both directions of lean behave alike and nothing sticks out, so the asymmetry goes without needing that answer.

## The two final states, part by part

`t` = 2 mm unless said. "Flat" is the recommendation; "square" is O4 as ratified. Numbers are mine, by hand and checked in Python; none is built by me.

| Part | Flat (boolean) | Square (O4) |
|---|---|---|
| Plain box, pipe | Cup, tube. Flat rim. | The same. |
| Moulded cup, walls lean 5° | Flat rim in the opened face, 2.008 wide, either direction of lean. Closed-form volume. | Rim leans with the wall, inner edge 0.174 above (widening, outside `B`) or below. Flat rim needs a second plane cut. |
| Neighbours that lean differently | Flat rim of varying width. Corners of three surfaces. | A 0.175 step at the corner, closed by a rule. Refuses where the joint is not a plane or cone, or by the #10989 rule at some corners. |
| Block, upright and bottom edges rounded, opened at top | Builds. | Builds. |
| Block, all edges rounded, opened at flat top | **Refuses at every `t`.** Recourses below. | 52 × 32 hole with sides 2 high. |
| Plate with a curved side | Builds (the 1433 of main). | 308 of 1433 refuse with the joint rule. |
| Shallow crease, flat neighbour, `t` = 0.2 | Rim `t/sin a` wide: 1.15 at 10°, 2.29 at 5°, 5.73 at 2° (main refuses this one, uncertified). A feather edge, true to "outside kept, wall `t`". | Clean step of `t`. Better here. |
| Shallow crease beside a round, `R` = 1, `t` = 0.2 | Builds only while `R·cos a ≤ R − t`: 45° builds, 20° refuses (builds up to `t` = 0.060). | Builds. |
| L-shaped tray | Builds, flat rim. | Inside corner needs its own fill rule. |
| Mouth of several faces | Defined: an edge between two opened faces is gone. Not built on main yet. | Defined, built on #10930. |
| Shelled or cut again | Works. | A leaning cup cannot be shelled again (corners of four surfaces). |

**The rounded block under "flat".** Two things a user can mean, and both have a spelling:

- *A tray with a rounded lip*: open the top, its four rounds and four corner patches. The upright walls' moved planes run up into the rounds. For 4 mm rounds the inner edge is 0.536 below the top, at the same height on the corner patches (computed: `4 − √12`). This needs mouths of several faces, which is defined and owed anyway.
- *A window in the top*: closed shell, then subtract the top's outline extruded through the wall. `Node.subtract` and `Node.extrude` exist. This is the body O4 gives.

## Why the boolean is right as a final state

- **`[simple.uniform]`.** One rule: faces move by their distance, and edges and corners are where moved surfaces meet. No rim rule, no corner rule, no test of angle or smoothness. Opened and closed are then one *routine*, not just one sentence, with the distance of an opened face as its only difference.
- **`[one-way]`.** Square ends make a second way to get a flat rim (shell, then cut at the same face the shell already named), and the common part needs it every time. Under the boolean the cut is used only for the window, where it says something the shell did not.
- **`[loud-failure]`, `[intrinsic.no-guess]`.** Where the hollow does not reach the face, the geometry does not determine an opening, and the kernel says so. The refusal is of the same kind as O1's "past the point of collapse": the rim widens continuously to a finite limit (0.342 at `R` = 1, 20°) and then there is none. Nothing jumps from one kind of end to another.
- **Continuity with a thin lid.** If faces could have their own thickness, a lid thinned towards 0 would converge on the flat-rim cup. It does not converge on the square-ended one. (I am not proposing per-face thickness; it is the general form that the opened shell is the limit of.)
- **`[operations.local]` and re-use.** The result stays inside `B`, has only three-surface corners, and can be shelled, cut and exported as today. #10930 itself lists a STEP read-back lost and openings 3 to 100 times slower with square ends.
- **It is what a user expects.** A moulded cup has a flat rim. Other systems give the flat rim wherever the walls reach the face; I am sure of that as general practice but checked no vendor documentation in this session.

**What it leaves possible that one might not want.** A feather rim at shallow creases (legitimate geometry, poor for manufacture; a lint could say so, I would not refuse it). And a refusal whose onset depends on `t` beside a round.

## Alternatives, and why each lost

- **Keep O4, with a corner rule (#10989 or the joint).** Lost because the corner has no canonical answer, so the rule is exactly the ad-hoc kind Ev objected to. One case of #10989 reads the opened face after all. It refuses ordinary plates, makes the common cup a two-step part, and blocks a second shell. If Ev keeps O4 nonetheless, the least bad corner is the one that needs no new surface (#10989's), with its refusing corners accepted. I would not build the joint.
- **Square ends, cut off by the body where they stick out.** Flat when the mouth widens, square when it narrows. Asymmetric, and corners between the two kinds still step. Already questioned by Ev.
- **Flat where the hollow reaches the face, square where it does not** (what other systems do, per the Creo quote in #10226). Lost on `[simple.uniform]`: the result jumps from a rim to a lip as `t` or an angle crosses the reach condition, and corners between the two kinds need rules again. A refusal with a recourse is better than a jump.
- **A flag on the shell, flat or square.** Two meanings in one operation, and square keeps its corner problem.
- **Everything within `t` of a kept face, inside `B`** (the true set-theoretic generalisation of the closed shell). Flat when the mouth widens, but a quarter-round overhang when it narrows or is smooth. Rejected in #10226, rightly.
- **Shell makes only closed hollows; every opening is a subtract.** Lost for the box, where the outline to cut is the hollow's, which the user never drew.

## Ratified text I would change

`crates/geom-brep/README.md`, O4 *Opened*. In substance:

> *Opened* (`shell_open`). **An opened face is a face that moves by nothing.** The hollow is made as the closed one is, with each kept face moved inward by `t` and each opened face left where it is, and each edge and corner found again where those surfaces meet. The shell is the body less that hollow, so the hollow is open wherever it touches an opened face. A rim is the strip of an opened face between a kept face and its moved twin. An edge between two opened faces bounds no wall and is gone. Where a kept face's moved surface does not reach the opened face beside it, as where the two meet smoothly, there is no such hollow, and the shell refuses, naming the two faces. The recourses are to open the neighbour too, or to cut the opening from the closed shell.

- **Delete** the three bullets on square rims, steps and "not read at all", and the *Not yet* for the square end. Keep the *Not yet* for a mouth of several faces that share an edge, and for four or more opened faces.
- **"One routine makes a set of faces thick"** becomes: one routine moves a set of faces by their distances and finds their edges and corners again; shell is its caller, and any operation that offsets or thickens faces calls the same one. This keeps Ev's requirement that the logic be shared. A thicken-with-square-ends routine has no caller left and should not be built until one exists.
- `[topology]`'s corrected sentence on a surface type (from #10226) stands. No surface type is needed by this.
- `docs/GUIDE.md` already describes this behaviour ("each face named in `open` becomes a rim").

## What follows for the tracker

- PR #10930 does not merge as it is. Its parts that are independent of the square end (opened faces that share an edge, a face with two holes, the clearance findings) are worth carrying over. I could not judge how separable they are.
- PR #10989 closes, or is rewritten as this question.
- `work/shell/a-wall-does-not-end-square-at-an-opening.md` becomes "a face smooth with its neighbours refuses to open, with a recourse that names the cut", plus a P-ranked row for mouths of several faces, which the tray recourse depends on.
- The window recourse should be tried once in the kernel on the 6 × 4 × 3 block (the row says the hand-made subtract is valid at tier 3).

## Confidence

- Revisit, and return to the boolean: **likely**. The one thing that would move me is evidence that the all-rounded block opened at its flat top is a common first-try part that users will not accept as "shell, then cut".
- "A square end has no canonical corner": **sure** (the boundary normal is discontinuous at a crease vertex; I worked the planar case).
- The table's flat-rim numbers: **sure** (they match main's measured 1.15 and 2.29 and the 20°/45° pair).
- The tray recourse geometry (0.536): **likely**; computed, not built, and it depends on multi-face mouths.
- "Other systems give a flat rim where the walls reach": **likely**, from memory.

## Not checked, and assumptions

- I did not read the code of `shell_open` or of #10930, only their READMEs and PR bodies. I assumed #10439's body describes main accurately.
- I do not know why 308 curved-side plates refuse under O4 when their sides stand square to the top. If they are drafted or slanted parts, the table's row holds; if upright, it points at a build defect rather than at the definition.
- Whether #10439 had Ev's approval I did not check; it changed code, not ratified text.
- Token totals: I cannot read them. Started 07:15 UTC, ended 07:20 UTC, 2026-12-26.
