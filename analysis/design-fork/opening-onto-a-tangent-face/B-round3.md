# Designer B, round 3

## Part 1. What an opening is

### Recommendation (likely)

**An opening is not an operation. Shell gives walls to faces, and an opened face is one that got none. How a wall ends is part of what a wall is, so shell needs no rule for it and no angle.**

Two definitions, both general:

- **A wall.** The wall of a set of faces S is S thickened by t along its inward normals. Inside S, an edge between two faces is found again where their moved surfaces meet (the closed shell's rule, unchanged). At the boundary of S the wall ends on the normals there. This is the ordinary thickening of a surface with a boundary.
- **A shell.** `shell(B, t, open)` is the part of B that lies in the wall of the faces not opened: `B ∩ wall(faces(B) − open, t)`. With nothing opened this is today's closed shell, `B − offset_inward(B, t)`, which Ev ratified in PR 907.

Per edge between a kept face G and an opened face F, this gives:

- **Interior angle over 90°** (smooth edges, shallow slopes, re-entrant edges): the wall's own end lies inside the body. The wall ends square.
- **Interior angle under 90°**: the wall's own end would poke out through F. The body cuts it off, leaving a rim on F, as today.
- **Exactly 90°** (the plain cup): the two coincide. The body varies continuously through 90°, so there is no jump at any angle, including tangency.

I retract two things from my earlier rounds:
- **The fixed angle a\*.** It existed only to switch between two meanings that the agreed rule had mixed.
- **"An opened face moves by distance 0".** That framing makes an offset with unequal distances, which is undefined at a smooth edge. Under the wall definition no edge ever has unequal distances.

Nothing was built this round; the cases are worked by hand.

### What Ev's question showed

- **Missing: we never said what a wall is.**
  - The rule sent to Ev mixed two meanings. One is "the kept face's inner surface carried on until it meets F" (an offset of the whole body). The other is "the kept face's own wall, ended on its normals".
  - The first has no answer at smooth edges, and the second has no flat rim on some drafted cups. The angle was the seam between them.
- **Missing: why shell holds the choice.**
  - A wall belongs to a surface with a boundary. The kernel can name such a surface only as "these faces of this solid", inside shell's call (`open` is a `Faces` read in `Node::Shell`).
  - So shell looked as if it were choosing something. It was standing in for an operation on a surface.
- **Not shown to be wrong:**
  - the square end at smooth edges;
  - the rim built edge by edge round the opened region;
  - never offsetting the opened face.

### What changes against the PR as sent

One class of edge: interior angles between 90° and about 160°. Examples are a vessel that narrows towards its opening, and a top beside a 45° chamfer.
- **The PR:** a flat rim on F.
- **Now:** a square end, at right angles to the kept wall. On a wall leaning 5° at t = 2, the rim's inner edge sits 0.17 mm below its outer edge.
- **To get a flat rim there:** one more node, a `Split` by a plane just below (`Node::Split` takes a plane today).

No new wedge is ever made: every new edge is 90° or blunter, or is an edge the body already had.

### Final states, and what each makes a person do

**1. Shell is the body within the walls of its kept faces (recommended).** One node for every case.

**2. Shell makes only closed hollows; an opening is a cut.** The person's tool says how walls end.
- The person needs the hollow's inner outline, which they did not draw and which moves with t.
- The cut must end flush with the hollow. The other designer measured that refusing on the rounded block (`CurvedPairUnsupported`).
- On that block the tool's side also passes exactly through a tangent edge of the hollow (the line at x = 4, z = 28). The Boolean would need a decided answer for an edge lying in a tool's face.
- The cut that works today is a plane below the ceiling, which loses the lip and at least t of height.

**3. Opening bores straight out from the hollow's copy of F.** It is continuous, with one rule, and is the cut of state 2 made by the kernel.
- Every drafted wall kinks t below the rim.
- It needs F's own offset, so opening a round of radius under t refuses.

**4. The rule as sent (two ends, switched at a fixed angle).** One node for every case, but a jump at 19.5° and an invented constant.

**5. Keep everything within distance t of a kept face.** Continuous, but leaves a quarter-round overhang and a strip of the opened face. Unchanged from round 1.

| Case | 1 (recommended) | 2 (cut) | 3 (bore) | 4 (as sent) |
|---|---|---|---|---|
| Plain cup | One node; flat rim t wide | Shell, draw the inner outline, cut flush | As 1 | As 1 |
| Cup widening to its opening | One node; flat rim on F, t / sin wide | As above; the tool must carry the draft | Flat rim; kink | As 1 |
| Cup narrowing to its opening | One node; rim square to the wall. A plane split if it must be flat | As above | Flat rim; kink | Flat rim |
| Rounded box, top open | One node; lip at full thickness, 52 × 32 hole with sides 2 mm high | Cut through a tangent edge; refuses today | As 1 | As 1 |
| Side opening beside rounded verticals | One node; strips of F at top and bottom, square ends at the tangent lines | Outline with arcs' ends; flush | As 1 | As 1 |
| Two adjacent openings | One node; the edge between them bounds no wall | Two cuts, or one tool round a corner | Two bores that must be joined | As 1 |
| Pipe tee, opened at its three ends | One node; flat annular ends | Three flush cylinder cuts | As 1 | As 1 |

### Principles

- **`[simple.uniform]`.** Closed and opened shells are one sentence; every edge of an opening asks one question (does the wall's end lie in the body).
- **`[intrinsic.meaning]`.** The test at an edge reads the thing itself: where the wall's own end is. It does not read whether two surfaces cross, or an angle chosen by us.
- **`[one-way]`.** The wall's end is stated once, in the meaning of a wall. The same statement would serve a thickening verb if one is added.

### Edges of the recommendation

- **An edge whose angle crosses 90° along its length.** The definition gives the body (part square, part rim on F). Building it needs the edge split there. Refuse typed, *not yet*.
- **Within the band of 90°.** The two answers agree to within tolerance, so the rim on F's surface stands and no refusal is needed. (likely; I did not check this against `[verdicts]` in detail.)
- **A general curved boundary.** The square end is a ruled surface that is not a NURBS: a fit (O2) or *not yet*, as both designers said before.
- **The O4 paragraph "Opened"** is rewritten to the two definitions. It changes what the clause decides, so it waits for Ev.

## Part 2. Should the kernel have a value that is only a surface?

### Answer (likely)

**The opened shell needs the meaning of a surface, and that meaning is enough today. A surface as a value of its own is a sound later step, and it does not need radial edges.** With the meaning stated, an opened shell follows from two general operations, thicken and meet, with no rule of its own. That is what Part 1 recommends.

### What the value would mean

- **A sheet**: faces joined along edges, oriented, with a boundary. Each edge has two faces, or one where it is on the boundary. It has a side but no inside, no volume and no cavity.
- **A type of its own, beside `Body`.** `Body` would stay "solids only", so nothing that reads a body's material would have to answer for a sheet (`[unrepresentable]`).

### What DESIGN says today, and its weight

- `[topology]`: "Only manifold solids are represented" and "Radial-edge topology is added only if sheet or wire bodies demand it."
- `docs/KERNEL-VERBS.md` lists sheet and wire bodies as missing: "This needs a design first", with "a thin solid" serving meanwhile.
- **Provenance.** The present wording dates from a prose pass (`ea39c4180`, 2026-12-23). The checkout is shallow, so I could not find who first wrote it or whether Ev asked for it.
- **How I read it.** It is a deferral, not a refusal.
- **Its premise is too strong.** A sheet with a boundary is still a manifold: it needs an edge that may have one face. Radial cycles are needed only where three or more sheets share an edge, or a sheet is attached to a solid.

### Who would make and use it

- **Makers:** the faces of a body (all, or a chosen set); an open path extruded or revolved; a sketch region; an imported open shell.
- **Users:**
  - thicken (sheet, t, side) to a solid;
  - a sheet as a splitting or trimming tool (`Split` takes only a plane today);
  - replacing a body's face by a surface;
  - lofted skins.

### The opened shell under it

`shell(B, t, open) = B ∩ thicken(faces(B) − open, t, inward)`.

- **Thicken alone** ends every wall square, with no exception. That is the whole of its rule.
- **The meet with B** is what gives a flat rim where the square end would leave the body (the widening cup). It also keeps the ratified promise that hollowing never adds material.
- **The meet is flush with B over the whole outside**, so it is a meet by definition and is not run as one, exactly as O4 already says of the closed shell.

A wall's end, case by case, is the same as state 1 in Part 1's table. Without the meet, the only cases that differ are edges with interior angle under 90°. There the rim stands square to the wall and rises t · sin(draft) above F's plane, until the person cuts it.

### What the type buys and costs

- **Validity.**
  - Tier 2 (`validate_closed`) is closedness, and would be asked of bodies only. A sheet needs its own tier: a manifold with a boundary, consistently oriented.
  - The role of a shell "read from outside by a ray", volume and containment have no meaning for a sheet, and would not be offered.
- **Topology.** `Edge` is born two-sided today. A boundary edge needs a one-sided form, as a variant and not a null face.
- **Booleans.** Solid against solid is unchanged. Sheet against solid (split, trim) is new work with its own coincidence cases. Sheet against sheet is where radial edges would first be demanded; leave it out.
- **Naming.** Faces and edges are named as now. Thicken needs the names shell already mints: an inner twin per face, and an end face per boundary edge. That is the same list-shaped rim record both designers asked for.
- **GUI.** A sheet is drawn two-sided and picked like a body. Each one-input verb must say whether it takes a sheet; most would not.

### Do today's needs justify it

- **Not by the shell alone.** The surface that shell needs is always "these faces of this solid", which the document already holds as a `Faces` read. No free-standing sheet has to exist for the opened shell to mean what Part 1 says.
- **What would justify it:** a thin extrusion of an open path, a surface as a cutting tool, or imported surface models. I found no tracker row demanding any of these; I searched only `docs/` and `memories/` for the words, not all of `work/`.
- **Order.** Ratify the meaning now, written so that thicken is stated as an operation on a face set. When the type arrives, thicken moves onto it, and shell becomes shorthand, with no body changing.

## Questions for Ev

1. **Is a shell the part of the body that lies in the walls of the faces it keeps, where a wall is those faces thickened along their normals and so ends on its normals at its boundary?** If yes, an opening is only faces without a wall, shell has no rule for how walls end, and the fixed angle goes.
2. **Should a surface become a value of its own now, with thickening as its operation, or is the definition enough until something else needs surfaces?** I recommend the definition now and the type later. If Ev wants the type now, it needs a design round of its own, starting from `[topology]`.