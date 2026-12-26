# Designer B: how a person sketches by constraints and dimensions

## Recommendation (likely)
**A profile gains a second written form: pieces, relations among them, and dimensions. It is
read by a construction, not by a solve.** A float-free planner orders the relations into a
sequence of closed-form steps (the forms PATHS and the mate fold already compute: a line cut by
a line, a line cut by a circle, two circles, an offset, a tangent), and that sequence is
evaluated at every scalar. Which of two roots a step takes is a *written side* on the relation
(a discrete variable, as `Center { winding }` and `Sweep { side }` are today), never a stored
coordinate. A sketch the planner cannot order refuses by name. No numerical solver is in
`build`; one may sit in the viewer, to move a draft, where nothing it computes reaches a body.

Why: it is what the kernel already ruled for the 3-D case and for arcs. Mates place copies by a
constructive fold that "measures nothing", refuse `Unpinned` and `Overconstrained` structurally,
and leave numerical solving as an unbuilt rung (`crates/editor-core/ASSEMBLY.md` A1, A11).
`[recipe.forms]` keeps what the person wrote and lowers each form through one reading.
`[coincidence.structural]` says "a numerical routine's output is one opaque symbol per call",
so a wall flush with the edge a solved sketch dimensioned it from is `unproven-coincidence`.

## Premise check
1. **The issue is evidence of a missing form, not a missing solver.** What is absent is a way
   to state a shape whose *order of determination* differs from its *order of traversal*, and
   whose statements have no direction ("parallel" names no parent). PATHS ties the two orders
   together ("only a later step may read a piece"). A solver is one possible reading of such a
   form; the row's question 3 presumes it.
2. **Questions 3, 4 and 6 follow from question 1** and need no ruling of their own from Ev.
   The brief's first example needs no solve under any answer (two offsets and a slide): what
   stops a person today is the order rule, SELFREF's parked reads, and the GUI.
3. **The priority.** Ev asking for the track is the consumer DESIGN's roadmap waited for, so
   "nobody is known to need it" is stale. The two P2 rows' *Done when* presume the witness
   contract and are rewritten under this answer. P1 fits the form and its Python door (the
   code-first user DESIGN ships first); the interactive sketcher is a separate, larger row.

## Ratified text I would change, and its provenance
- **W1 to W9** (`crates/editor-core/README.md`). PR 79, merged 2026-07-23: agent-written, one
  round of Ev's in-chat pushback (W4's bulk re-witness and the wall-mode drag are Ev's), then
  "looks great!". Ev engaged, but it predates PATHS (PR 124), `[recipe.forms]`, `[intent]` and
  A11, and nothing reads a witness. Its one argument against discrete choices (PR 79's body:
  "per-subproblem discrete tags have no canonical transport" between plans) holds against tags
  on *plan steps*, not against sides on *relations*, which no re-plan touches. I would narrow
  W1 to W8 to the rung they still fit: a cluster no closed form orders, and mates' rung (c).
  W9, the structural layer, stops being a diagnostic and becomes the reading.
- **`[open.sketch-solver]`** closes: the reading is a construction, an engine is a proposer
  outside `build`, and the second layer of diagnosis is each step's own margined verdict.
- **`[intent.statements]`** lists three kinds of statement and "nothing else". A relation that
  places a piece is a fourth, unless it is to a piece what a mate is to a copy. That sentence
  is Ev's to write.
- **GUI-DESIGN G2** ("its own document, one level down, whose commit is one recipe edit") is
  already not how the profile editor works: each step edit commits (`[recipe.doors]`), and the
  sketcher should edit relations the same way. `[recipe]`'s "Replay never solves" stays true
  here, and the witness contract breaks it.

## The answers as final states
**A. Relations read by a construction (recommended).** *Stored:* pieces (points, lines, arcs,
each with a minted id, as steps have); loops as cyclic lists of pieces sharing end points (a
shared point is the coincidence, by construction); relations (parallel, perpendicular, tangent,
on, distance, angle; equal is reading one variable), each holding reads of `Length`/`Angle`
variables and, where its equation is even under a reflection, a side; a `turn` over three
points where no one relation carries the choice. Nothing solved is stored. *Makes true:*
evaluation at `Dual`, `Interval` and `Sym` with no new lane rule; a dimension edit is a value
edit and cannot change which solution is meant; a piece's name is its minted id and survives
every re-plan; steps and relations share their closed forms (`[one-way.places]`). *Leaves
impossible* some sketches a solver takes (see Measured). *Reversible:* a numerical cluster is
one more kind of plan step, over the same stored relations.

**B. Relations read by a numerical solve under the witness (W1 to W9 as written).** Covers
every sketch. Loses structural coincidence downstream; stores opaque solved bytes that a Python
author can neither write nor read; refuses plain answers after a large jump (`AmbiguousBasin`,
conceded in PR 79); adds `ReWitness` edits to histories; puts a pre-1.0 engine's determinism
inside `build`. It is A with the whole sketch as one cluster: the special case.
**C. A tool that solves and writes PATHS steps, keeping no relations.** The document holds
solved numbers where the person said "parallel" (`[recipe.forms]`: "a derived number stored in
place of the one written"), and an upstream edit re-solves nothing.
**D. No new form: finish SELFREF and have the person order the constructions.** What A lowers
to. It loses because the order is contingent (`[intrinsic.contingent]`), an undirected statement
is stored as a directed read, and one new relation rewrites several definitions.

## The six questions under A
1. **Stored:** above. A profile may mix loops written as steps and as relations (PATHS §6
   admits two kinds already); a relation reads a step's piece or a face's outline as pinned.
2. **Variables, names, lanes, which solution.** Dimensions are ordinary variables and take a
   `Formula`. The plan is a function of the relation graph alone, so every scalar runs the same
   plan and re-runs each step's verdict (PP1 unchanged). The solution is the written sides:
   where none decides a two-root step, the refusal names a statement checked to decide it
   (`[intrinsic.no-guess]`, `[intent.checked]`).
3. **What solves:** nothing in `build`. The viewer may move a draft with any engine (ezpz is
   fine there, with no determinism claim): the lane's choice to log, not Ev's.
4. **What a person is told** (never "did not converge"):
   - `Unpinned`: these pieces keep n freedoms; from the graph alone. The GUI offers *pin as
     drawn*, which writes the missing dimensions as variables at the drawn values.
   - `Overconstrained`: every relation whose equation the rest already fix, never "the later
     one" (A11 (3)). A true but redundant fact becomes a check: an assertion (`[assertions]`),
     which other tools call a driven dimension.
   - *No position at these values* (definite): "c = 12 mm exceeds a + b = 10 mm"; and
     *degenerate at these values* (in band): two roots merging, or two cut lines parallel.
5. **GUI first version:** draw pieces; add relations and typed dimensions (each mints a
   variable, G4); pinned pieces drawn from the evaluation, free ones from their drawn positions
   with their freedoms marked; the four refusals at their pieces; *pin as drawn*. Drawn
   positions are kept beside the node as a label is: display data, in no content key, never
   read by evaluation. *Waits:* inference while drawing, dragging through dimensions, clusters.
6. **Python and Rust:** pieces, relations, sides, and no initial guess:
   `p.distance(c1, plate.left, d, side="right"); p.tangent(s1, a1); p.turn(A, B, C, "left")`.

## Example 1: a rounded slot dimensioned from a plate's edges
*The person* draws a plate outline and in it two arcs and two lines; says the joints are
tangent, both radii are `r`, the first centre is `d` from the left edge and `h` from the
bottom, and the centre line is parallel to the bottom edge and `L` long.
*Stored:* pieces `a1(c1, r)`, `a2(c2, r)`, `s1`, `s2`; loop `[s1, a2, s2, a1]`;
`distance(c1, left) = d [right]`, `distance(c1, bottom) = h [left]`, `parallel(c1→c2, bottom)`,
`distance(c1, c2) = L [along]`, four `tangent`; variables `r, d, h, L`.
*Plan:* `c1` is two offsets cut; `c2` is `c1` slid `L` along the edge; `s1`, `s2` are the
centre line offset by `±r`; the arcs end at the tangent points. No square root.
*Upstream edit* (the plate widens, or its left edge is a face's outline that moved): the slot
follows at the next evaluation, and at `Sym` its flat is parallel to the bottom edge as an
identity. If `d + L + r` passes the plate's width, profile validation refuses as today. Under B
the edit runs Newton and a containment from a witness solved at the old width, and the flat is
an opaque number.

## Example 2: a triangle (PR 79's elbow) that could flip
*The person* fixes `A`, puts `B` at `c` along +x, says `|AC| = a` and `|BC| = b`, and draws `C`
above. *Stored:* the three distances and `turn(A, B, C) = left`, which the GUI wrote from the
drawing. *Plan:* `C` is two circles cut, and `turn` takes the root.
*Edit `c` from 8 to 12, with `a + b = 10`:* "no position at these values", naming `a`, `b`, `c`;
descendants poison. *Back to 8:* `C` is above again whatever happened between, since nothing was
stored on the way. *`c` within the band of 10:* degenerate, refused by the sliver rule.
Elsewhere (from memory, not looked up): SolidWorks, Fusion and FreeCAD continue from the last
solved state and may bring `C` back below; D-Cubed's solver carries "half-space" and
"alignment" on constraints for this reason. Under B a jump from 8 to 3 can refuse
`AmbiguousBasin`. A signed distance is linear in `d`, so `d` through 0 refuses nothing.

## What I want measured, and what each outcome changes
- **Share of real sketches the planner orders whole**, by piece-by-piece pinning and by merging
  rigid clusters, and the size of the remainder. About 95% or more: A as written. A real
  remainder: numerical clusters under W join the first build. Under about 70%: I lean to B.
- **Share of saved sketches not fully constrained** (if most, `Unpinned` is the main friction),
  and **redundant but consistent relations per sketch** (how loud "make it a check" must be).
- **Two-root steps per sketch** that a side on the relation's own pieces decides; and for B,
  how often a containment from a stale witness refuses a plain answer.

## Confidence, and what I was missing
- Relations stored, sides written, nothing solved stored: **likely**. A construction over a
  solve as the reading: **likely**, resting on the coverage number, which I lack.
- Structural coincidence is lost under B: **sure** of the quoted rule; **likely** that a step
  with a square root is still read by the second rung (not checked).
- Refusing an under-constrained sketch: **unsure**. It follows `Unpinned` and
  `[intrinsic.no-guess]`, and is the sharpest break with what people expect.
- Sides on relations decide every two-root step: **unsure**; no proof, and no full list.
- Whether the mate fold's subgroup algebra, taken in the plane, *is* the step that places a
  rigid cluster. If so a relation between clusters is a mate, and no new kind. Not checked.
- Git history (shallow checkout): PR 79's page alone. `sketch.rs` and the pane only skimmed.
