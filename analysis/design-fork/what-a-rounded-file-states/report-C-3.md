# Designer C, round 3: the variant V
**Recommendation: V for vertices; no limit for edges, whose distance is reported; "refuse past ε_in" for neither.** I
change my first answer for vertices, on an argument that stands without Ev's question: *a file states a point's
coordinates to ε_in just as it states a surface's, and a body that meets both always exists near a sound corner, so
building one that misses the point is not forced.* In round 1 I called the distance from print to built corner "a
number the file nowhere states": true of the corner of the surfaces *as printed*, not of the vertex. I hold my answer
for edges, where no such body need exist (2). Vertices `likely`; edges `sure`.
## 1. The witness argument is wrong as given, and V for vertices survives it
- **The writer's solid is a witness only for an exact writer.** A kernel whose own tolerance is ε_in keeps a vertex
  within ε_in of each surface, and so up to ε_in over the sine from the exact corner of its *own* surfaces. Its solid
  does not satisfy V. The same holds for prints rounded from caches that were already off.
- **A better witness needs no writer.** If a print is within ε_in of each of its three surfaces, shift each surface
  through the print: each moves by its own miss, at most ε_in, and the corner is the print. So one corner alone is
  always satisfiable, whatever wrote it. Parameters and trims do not enter: import reads no printed parameter.
- **Where it can fail: coupling.** A flat face with four or more small-angle corners cannot pass through four prints
  scattered by ε_in. The faces beside it must move instead, by up to the two misses added: 2 ε_in at the extreme
  (argued on a shallow pyramid's base, not drawn). Such a file reads in band and refuses though each statement holds:
  rare, I believe (a tolerant writer, prints at its tolerance's edge), and its refusal must not blame the file.
## 2. Edges cannot be held to it, and the reason is not the solver
- **A fitted curve has no witness at all.** Every writer stores the section of two curved surfaces as a curve fitted
  within its tolerance *of both surfaces* (`[edges]` says the same of this kernel: "every curve in it lies on both to
  within ε"). At a small angle that curve wanders by the tolerance over the sine, differently between each pair of
  knots. No move of two surfaces makes their section follow a wander. V for edges would refuse what PR 12479 reads
  today, and at small angles this kernel's own exported fitted edges, against `[tolerance.boundary]`. Deciding it is
  not the obstacle: `printed_on` already certifies a printed curve's distance from the built one.
- **Vertices alone is still a whole promise where both surfaces are flat**: a straight edge whose ends are within ε_in
  of their prints lies within ε_in of the printed segment throughout. On a curved edge at a small angle the user sees
  ends where the file prints them and a middle bowed off the print by the reported distance, which neither the
  surfaces nor the writer fixed to ε_in.
## 3. What moves, how far, how often (`C/v3.py`: three planes, two at θ, 8 decimals, ε_in the last digit, 2000 each)
| θ (rad) | corners past ε_in | corner off print, median / max | least shift under V, median / max |
|---|---|---|---|
| 1.0 | 17% | 0.7 / 2.2 ε_in | 0.08 / 0.50 ε_in |
| 0.24 | 67% | 1.4 / 6.4 | 0.12 / 0.54 |
| 0.05 | 93% | 6.2 / 27 | 0.14 / 0.64 |
- **The shift does not grow as the angle closes**, so no corner is built metres away: round 2's far side, answered.
- **It is active often where a file declares its last digit** (17% even at 1 rad, where today's rule refuses too), and
  seldom where ε_in is a hundred last digits, as the wedge files declare. In coarse files most small-angle corners
  move a surface: ledgers grow, and an offset printed as 0 becomes 2e-9. With shifts tried before turns (round 2),
  level stays level and parallel stays parallel.
- **Kept relations can conflict with a vertex.** Both are conditions of one solve, and a class that cannot meet both
  refuses: refusals that "no limit" does not have, and I cannot say how many. The corner heal is in the same solve, so
  on the stacked wedges it cannot carry a corner out. The move is least, so the vertex lands on the ball's edge: the
  means should aim inside it by a stated margin.
## 4. The curved case, and until then
In the 26 of 48 files the corner is on a flat loft wall, a plane and a drill's cone. Every surface kind can be
*translated*, a spline wall included, and a translation enters a corner's condition as one shift along the normal
there. So the first means is translations only: linear at each corner, two Newton steps, the same solve as the flat
corners Ev agreed to. I think it can be built with that solver and does not wait on turning curved surfaces (`likely`;
not tried). **Until then: refuse as not yet supported, naming the row**, never as "the file's statements miss each
other". Building now and reporting the distance hands out bodies whose vertices the final rule puts elsewhere.
## 5. Of the three
- **Refuse past ε_in (today)** refuses a file for which a body meeting every statement exists. **No limit (mine)**
  leaves every surface as printed and needs no mechanism; it loses for vertices because it misses a statement it
  could have met, at a point the user sees and measures from. It stays for edges.
- **V, vertices** gives a promise a user can check: every face within ε_in of its surface, every vertex within ε_in of
  its print, every straight edge with them. Its costs are more moved surfaces and the coupling in 1.
- **What would change my mind**: a measure on the 26 wild files showing that V refuses by coupling, or against kept
  relations, more than rarely (then no limit, the move reported); or a translation-only solve failing on the 48
  drilled walls (then the interim is the question). Nothing in the repository was run.
