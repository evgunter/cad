# Review of PR 10930, reviewer 2 (frozen head `d0706226e5`)

**Verdict: NOT-MERGEABLE-AS-IS.** The design holds and the ordinary bodies are right, but (1) a wall can be
built through another part of the body in silence, (2) a plain box panics when four faces are opened, and
(3) several ordinary bodies that open on main refuse here, and some uses are gone, that "What is lost" does not
name, a slanted cut of an extruded round bar first among them.

Probes: `crates/step-import/tests/r2/` on `shell/review-10930-r2` (`main.rs` oracle and survey, `targets.rs`
aimed bodies, `uses.rs` uses, `mutants.patch`). The oracle reads the operand only: a point is in a kept
wall if its depth is in [0, t], its foot is on that face, and no kept neighbour across a convex edge is nearer. The
result is read by the winding number of its mesh. The same binary was built on the merge base.

## Findings

### MAJOR 1. A wall runs on through another part of the body, in silence
`rims_clear` (`topo/src/shell.rs:2063`) asks only the END faces against the other faces. Where a wall leans out, its
inner side also runs on past the opened plane, up to the end's inner edge. A part of the body whose tip stands
between the opening and that end is never asked about.
- DEMONSTRATED, `arm_steep`, t = 3 mm: section (-10,10) (8,-8) (40,-8) (40,40) (x,40) (x,10.2) (25,14) (25,5) (14,5) (14,10),
  60 mm long, everything above y = 10 and left of x = 24 cut away for z < 20 and z > 40; open the ledge y = 10. With
  x = -7.7 and x = -7 it opens and `validate_geometric` passes. The winding number at (-7.6, 10.4, 30) and
  (-6.9, 10.4, 30) is **2.000**: the arm's tip and the wall both fill it, so volume counts it twice (42539.9 mm³).
  A union with a far block then takes the body as sound. Controls: x = -6.5 and -5 read 1.000; x = -8.5, where the
  tip reaches the end itself, refuses `RimCrosses`. Main reads 1.000 at all of these points.
- `an_end_that_runs_into_the_body_refuses` is this body with the tip moved a little further. Confidence: sure.

### MAJOR 2. Opening four faces of a box panics
`bare` (`topo/src/shell/rim.rs:309`) takes the first edge the region has on both sides, kills it if one end is a
tip, else calls `kemr`. Where the region's inner edges form a tree and the first one found is not at a tip, `kemr`
parts the rest off as a ring; that ring ends as a lone vertex, and `cycle_of` panics: "internal error: entered unreachable
code: LoopKey(1v1) bounds a face of a finished wall, so it is a cycle".
- DEMONSTRATED, `subsets`, t = 2 mm, every set of up to four surfaces: box 40×30×20, **7 of the 15** four-face sets panic (all leave two
  adjoining walls) and one more refuses "construction scaffolding is left at rest (2)". Triangular prism 3,
  quarter cylinder 3, half ring 7; half cylinder and half cone 1 each, at THREE faces (a cap, the round, an end).
  Main refuses every one, typed. The PR lists "opened faces that share an edge" as new. Confidence: sure.

### MAJOR 3. A slanted opening refuses if the round wall is more than one face
`place` (`rim.rs`, the last loop, over `walls`) moves the ends of the cavity's edges between walls and restates each with
`restated_spec` and `repin`. `repin` updates only `Intersection` and `TangentIntersection`. The seam between two arcs of one
cylinder keeps its declared source at its old span, and `set_edge_curve` refuses it.
- DEMONSTRATED, `bars`: Ø30 bar extruded from two or three arcs, cut at 2, 20 and 45°, six azimuths, t = 0.5 and 2: **72 of 72
  refuse** ("edge 13v3's description does not certify: the mapped-source residual at sample 1 … D4 ¶2"). Main opens
  each one run there (48 of 48; four azimuths), at the closed form's volume (1952.107 and 7219.380 mm³). The same bar made by a full revolve opens, and
  every row of `shell_square_ends` on a whole round bar uses the revolve. Six of six such bars in the random survey are lost too.
- Not in "What is lost". The body lists "cups cut on a slant with flat and round walls together" as new. Mechanism: likely
  (read, not traced). The loss itself: sure.

### MAJOR 4. "What is lost" is incomplete
The PR names two lost shapes. Each below opens on main and refuses here (DEMONSTRATED, `losses`, `survey`; sure):
| body, opened at | t (mm) | said here |
|---|---|---|
| 40×40×30 box with one side bowed (bulge 0.1, 0.4, −0.2), at a flat side beside the bow | 0.5, 2 | uneven on a curved edge |
| circular-segment bar, at its flat | 0.5, 2 | the same |
| wedge of a cone that NARROWS to its flat top (half, quarter, 1.2 rad); the PR lists only "widens" | 0.5, 2 | the same |
| half-round bar cut at 2° or 20°, at its flat side | 0.5, 2 | the same |
| the same bar, at its round side | 0.5, 2 | "neither straight nor a circle …" |
| the same bar, at the cut, for some directions of the cut (MINOR 1) | 3 | `NotValid` |
| 60×40×30 block with one 10° corner facet 3 mm wide, at the top | 2 | "parameter interval runs backwards by …" (claim 10) |
| random convex polyhedra: 11 of 52 bodies, one opening each or so | 1–3 | as above, or "meet across the opening" |

README's *Not yet* does cover the curved joint in general words. The PR body and the tracker row do not say that a box with
one bowed side is in it.

### MAJOR 5. An opened body with a leaning wall loses uses that it had, unlisted
DEMONSTRATED, `uses`: the same bodies opened at the same face on both sides, 88 uses compared, 15 work on main and refuse here. Sure.
- **Shelling again**: all 8 bodies with a leaning or slanted mouth lost it (P1, P2, P3, S4, C0, C2, C3, C4). "A corner where 5 (or 4) planes meet has no
  offset point", or an undecided margin of 1.5e-9 m.
- **STEP read back**: a cup of a cone cut at 1° (S4), and a block with a drafted round boss (H3: "length 7.96e-15 m lies in the
  band"). The PR lists only a patch over a rounded corner (P2, P3 here).
- **A plane cut**: H3, twice, since its new cone end is met in a hyperbola; S4 once.

### MINOR
1. **A small step beside a patch refuses with a kernel's sentence.** Where a flat end and a cylinder's patch end reach the
   joint at nearly one height, the straight strut and the patch's curved strut seem to cross, and the step's face is wound
   both ways. DEMONSTRATED, `dcut`: half-round bar r = 15, t = 3, cut at 20°, azimuth 0.66 to 0.72 rad: "a flat face's boundary
   runs the wrong way round (its outline and holes are swapped, or the face is inside-out)"; 0.64 and 0.74 open. The same at 1°
   near 40°, 140° and 220°. By the heights there are four such windows round the bar, about 5% of directions. Main opens the one compared. Refusal: sure; cause: likely.
2. **`rims_clear` lets an undecided pair through; the PR body says the opposite.** Body: "refuses where the answer is
   undecided". Doc comment and code (`shell.rs:2058`, `:2116`): "A pair it cannot answer is let through", and only
   `Embedding::Crosses` refuses. BY-INSPECTION, sure of the contradiction. I found no body that passes this way: a block over a
   rational end, four placements (`overhang`), always refused.
3. **The disclosed cost is not the worst.** COSTLINE
4. **Python's `Node.shell` still documents the old rim** (`pncad-py/src/py/doc.rs:3499`): "re-authored as annular RIMS", "a plane chart's
   members merge onto it", "a dome's cap keeps every face as a branch of a seamed band, each named for its own designation". None is true now, and it is the
   text a user reads. BY-INSPECTION, sure.
### NOTE
- `band`: a flat wall leaning by 0.3–0.9 ε over t mostly gives "2 ends, 2 struts", not the one flat `Rim`; 1.1–9 ε escalates and
  11 ε and more gives steps. The body's "one that reads zero gives the flat end" holds for circles; for flat walls `one_surface` levers the angle over
  the edges, 30–40 mm, not over t. No wrong body, and the answer does not depend on the order. DEMONSTRATED, sure.
- `Rim(first)` becomes `RimEnd{…}` as soon as one wall leans, and back at draft 0, so a name of the rim does not survive a
  draft edit that keeps the rim. It goes, it never hops. DEMONSTRATED.
- The wall gate's sentence "across 0.00014 m of material" was said of an air gap (`overhang`); the PR files that row.

## Claims
1. **Holds** on every body the oracle could read, MAJOR 1 apart: 2,300 opened bodies, about 249,000 points beside the rim and corners. 15 rows
   had a stray point; I traced those that remained after the oracle's fixes (C118, H131, V117) to the oracle, the rest went with the fixes. Steps on both sides, unequal
   drafts, rounds, chamfers, holes, bosses, polyhedra, revolves. Bodies with spindle faces were meshed and measured only.
2. **Fell**: MAJOR 1. Otherwise no wrong body: 2–3 mm and 6 m parts give the same outcomes as 60 mm ones, and turned and moved 10 m
   154 of 154 comparable openings agree, volumes included.
3. **Fell**: MAJOR 1 (the end refuses; its wall is not asked). Crossing ends refused in every case tried.
4. **Fell in part**: the step is flat, faces out and shares its edges in all bodies with leaning walls; near zero height beside a patch it fails (MINOR 1).
   Three heights at one corner refuse.
5. **Holds** for flat walls from all four starting vertices and at 14 leans.
6. **Holds**: 8 patches on cylinders and cones, 205 points each, are within 2.7e-17 m of depth v·t and a foot on the cut; none turned. (Shape 0, the two-arc bar, refuses: MAJOR 3.)
7. **Fell on the list**: 13 bodies × mesh, move, STEP, shell again, two booleans with volume identities, two cuts. Each works or refuses, typed. But 15 of
   88 uses are lost against main, only the STEP ones of P2 and P3 listed (MAJOR 5).
8. **Fell**: MAJOR 3 and 4. Same random survey on both: 2,178 openings in the wide run, 667 open on both, 286 only here, **64 only on main**. Volumes agree to 1e-6 in 280 of the
   first 634 compared; the largest differences are leaning walls and are right by the oracle.
9. **Holds** for the edits tried (thinner, lean in, lean out, both, order of designation, a hole): names follow or go. `HoleRim` in a stored name: by inspection the format's unknown-variant refusal; not run.
10. **Holds as stated, more broadly than told**: it changes no point, and it refuses plain bodies with a shallow facet beside the opening, where the opened face goes in by the DEEPEST wall's lean and eats a short edge (MAJOR 4, facet and polyhedra).
11. MUTLINE
12. COSTCLAIM

STYLEPART
