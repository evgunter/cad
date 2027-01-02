# Round 3 — designer A
## Recommendation: take V for vertices, and do not claim it for edges (`likely`)
**Each vertex is built within ε_in of its print, its surfaces moving, each by at most ε_in, only where it would otherwise miss that.** Curved edges cannot be promised the same, and the PR must say so. A file with no such move refuses.

**What changed my mind, apart from Ev's question.** I had said that the distance from a print to the built corner is "a claim nobody made". That is wrong. A vertex's coordinates are numbers of the file, and my own clause says its numbers hold to ε_in. Having no limit ignored one of them. `[tolerance.boundary]` also promises that our own file comes back "within ε of it", which a corner several ε away breaks.

## 1. The witness argument holds only for writers that are exact enough (`sure`)
The writer's solid is a witness only if *its own* surfaces meet at *its own* vertices. If its vertices stand up to τ off its surfaces, its exact corner is about τ/sin θ from the vertex it prints.
- **One corner alone: always satisfiable, with no witness needed.** If the print is within ε_in of each surface, shifting each surface by its own miss puts the corner on the print. V needs less than that.
- **Many corners that share faces: not always.** I drew a shallow faceted dome, three facets to a corner, and solved for the smallest bound that lets every facet and corner fit, in units of ε_in (above 1, V refuses). 8 draws each, median / worst:

| Angle between facets | exact writer, rounded by up to 0.58 | τ = 0.1 | τ = 0.3 | τ = 1 |
|---|---|---|---|---|
| 0.3 | 0.47 / 0.51 | 0.14 / 0.25 | 0.48 / 0.96 | 1.4 / 2.8 |
| 0.1 | 0.50 / 0.55 | 0.33 / 0.51 | 1.1 / 1.3 | 2.8 / 3.8 |
| 0.03 | 0.51 / 0.56 | 0.76 / 1.1 | 3.1 / 4.1 | 8.4 / 12 |

So rounding never breaks V, and a writer whose kernel tolerance *is* ε_in breaks it on shallow faceted shapes. The dome is the hard case: on most parts few faces are shallow to all their neighbours. **The sentence already given to Ev on the PR, "this should always be possible, since the original part did it", needs correcting.**
- Splines and trims: a surface recognised as a plane may already stand ε_in from its print, so V must count movement from the *printed* surface. Trims and pcurves are not read, so they add no condition.

## 2. Edges: no, not as a promise (`sure` for fitted curves)
- **Straight edges follow from their ends.** If both ends are within ε_in of their prints, so is the whole line between them.
- **A curved edge printed as a spline is a fit.** It lies near both walls, and its distance from their section varies along its length, divided by the sine. A plane and a drill have a handful of numbers to move; they cannot follow that. Our own exporter is the counterexample: the edge behind PR 12479 was 1.093e-6 m from its section at ε = 1e-6. Requiring ε_in there would refuse our own files.
- **Edges printed as circles or ellipses** have finitely many numbers and an exact writer as witness. They could join the condition later.
- **Holding vertices alone is right**, since a vertex is the point that one measures from and places against. What the user sees: both ends where the file put them, and the middle of a curved edge possibly bowed by more than ε_in, along faces that barely part there. That is reported. Keep today's limit of 10 ε_in for closed-form sections; I no longer ask for it to go.

## 3. What moves, and how often
One corner of three planes, two of them at the angle shown; the print misses each plane by up to the stated part of ε_in (2,000 draws a row, near-dependent ones left out):

| Misses up to | 0.24 rad | 0.05 rad | Largest surface shift when active, median / max |
|---|---|---|---|
| 1 ε_in | active in 91% | 98% | 0.3 / 1.0 ε_in |
| 0.3 ε_in | 45% | 85% | 0.07 / 0.27 ε_in |
| 0.05 ε_in (8 digits, 1e-6 declared) | 0% | 32% | 0.01 / 0.03 ε_in |

- **Surfaces move far less than the corner would have.** In the tracker's example the corner comes back from 1.63 to 1 ε_in by shifts of at most 0.39 of each miss: about 0.12 ε_in.
- **Stacked wedges:** the corner move in question 2 was at most 0.07 ε_in at 8 digits and 0.12 at 7, so V is idle there. Where a file declares its last digit as ε_in, question 2's move can itself carry a corner past it. Both conditions must therefore sit in **one** solve, not two passes.
- **What is lost.** An exactly printed plane may shift because a *vertex* was printed or computed loosely. Shifting without tilting keeps level planes level and parallels parallel, so try shifts first and tilt only where no shift does. Coaxial, tangent and axis-normal partners shift as one group. If all the surfaces at a corner are one group, a shift gains nothing.
- **Aim slightly inside ε_in**, or the corner lands exactly on the limit and its reading turns on rounding.

## 4. A curved surface that must move
- **The move is a shift of the whole surface**: a drill's axis with everything coaxial to it, or a spline's control net. Both are exact, and the surface keeps its kind.
- **Soon (`likely`)**: planes, flat spline walls read as planes, and a drill group, where the corner's surfaces are free to shift apart.
- **Not soon**: a wall that stays a spline and shares a boundary column with its neighbour. Shifting it alone opens that seam, so the loft moves as one and only the drill is left to move, which cannot cure a small angle between wall and cap. I do not know how many of the 26 are of this kind; count them before promising a number.
- **Until then such a file refuses**, as it does today, but worded as the kernel's limit ("the move that would bring this corner within the file's uncertainty is not built"), not as "the file's statements miss each other". Building and reporting would ship exactly what Ev doubts.

## 5. The three compared
- *No limit (my first answer)* takes every such file, but puts a visible point any distance from its print, though a better model usually exists.
- ***V*** keeps vertices, faces and straight edges within ε_in. It costs a more demanding solver, slight surface shifts, and shallow faceted parts from writers as loose as ε_in.
- *Refuse past ε_in (today)* keeps the same promise and loses sound files by the angle of their faces.

V contains today's rule: it accepts everything today's accepts, with the same body, and some of what today's refuses. That also makes it the safe step: if V proves too strict, a limit can be loosened later.

**Refusals.** "No move found" is not "none exists". Say that the file misses its own uncertainty only where that is proved (the problem is nearly linear at these sizes, so a proof is realistic); otherwise it is the kernel's limit. Surfaces not told apart over the faces that meet still refuse, as in round 2.

**What would change my mind:** foreign files, from writers that work at their declared uncertainty, refusing in number for want of a move. This can be measured on the corpus before building: solve the same small problem on each file's planar corners. If many fail, I would build those and report the distance, with a stated limit.

**Clause, in place of "How far the built one stands from the print is reported and decides nothing":** "A vertex is built within ε_in of its print. Where its surfaces would meet farther off, they move as healing moves them, and a file that no such move satisfies refuses. An edge runs where its surfaces meet between its vertices, so where they meet at a small angle a curved one may stand farther than ε_in from its printed curve, and that is reported." Also drop "or a vertex" from the last sentence of the topology paragraph.

**Limits of the draws** (`corner3.py`): planes only, linearised; the dome bounds each coordinate, not the distance, so it is generous by up to √3.
