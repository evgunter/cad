# Designer B, round 3: every built corner within ε_in of its print

## Recommendation

**Take V for corners, and refuse where it cannot be had. Do not ask it of the middle of a curved edge.** (V for corners: likely. Edges: sure that it cannot be asked of all.)

- It reads every file that today's test reads, and more, and nothing it builds has a corner farther than ε_in from where the file put it. So it beats "refuse, as today" outright.
- It beats my first answer on Ev's ground: the corner is what people see, measure and place against. My reason against using prints, that a cache must not flow back into a description, was misapplied. A print is the file's statement, not a cache of ours, and here it bounds the surfaces without defining them.
- It is **not** always satisfiable, and the sentence "its numbers miss its own stated uncertainty" is false of some files it refuses. Both need saying to Ev.

## 1. The witness: right for rounding, wrong for a writer with a tolerance of its own

*One corner alone* needs no witness (sure). If the print is d₁, d₂, d₃ off its faces and the corner is r·ε_in away, shifting each face by (1 − 1/r) of its own miss brings the corner to ε_in. Each shift is less than the face already misses by. In the 1.6e-7 m example, the largest is 1.2e-8 m.

*Corners together* share faces, and there it depends on the writer. Drawn with planes; u = ε_in; 20 draws each; "impossible" is a proved lower bound above u:

| Solid | Writer | Corner off print with no limit, median | V impossible | Least achievable, median |
|---|---|---|---|---|
| shallow cap, facets 0.12 rad from the top, 4 / 8 sides | exact solid, rounded at u | 6 / 8.5 u | 0 / 0 of 20 | 0.34 / 0.46 u |
| same, 0.02 rad | same | 44 / 52 u | 0 / 0 | 0.47 / 0.45 u |
| same, 0.3 rad | each corner anywhere within u of its faces | 6.6 / 7.8 u | **17 / 20** | 1.2 / 2.0 u |
| same, 0.12 rad | same | 16 / 18 u | **20 / 20** | 3.5 / 5.4 u |
| octahedron, cuboctahedron, two pyramids | either | 0.9 to 2.1 u | 0 | 0.4 to 0.7 u |

- **The second kind of writer is real, and this kernel is one.** A kernel that certifies a corner "within its tolerance of each face", and declares that tolerance, prints such corners at full digits. Its own solid is no witness, because its corners were never where its faces meet. By the meaning of ε_in as a coincidence distance, such a file is sound. (The draw is the worst case: it uses the whole of u, each corner on its own.)
- Splines fitted by the writer are the same case along an edge (section 2). Trims and parameters are not at stake: import derives its own.
- So the refusal must not blame the file. It should say that no movement of the faces within ε_in puts every corner within ε_in of its print, give the distance that could be had, and offer that as the ε_in to import at. That is a way out which the user chooses, and today's refusal offers one already.

## 2. Edges: ask it of the ends; it cannot be asked of the middle

- **Between two planes nothing more is needed**: ends within ε_in put the whole straight edge within ε_in of the printed one.
- **For a curved edge it is decidable but often false of sound files.** A fitted curve may wander inside the strip near both faces, and no movement of the faces follows it. A print that bends once from side to side of that strip, at 0.3 rad, stays 3.3 ε_in from every straight edge; at 0.05 rad, 20. These are proved bounds, for planes; curved walls have a few more freedoms, not enough to follow a fit.
- **Asking it would lose files that main reads**, our own among them. PR 11743 and PR 12479 exist because a marched edge lies within ε of both walls and farther from their section.
- *The difference has a reason.* A corner is one point, and its faces can always be put near it. An edge's print is as many numbers as its writer cared to fit, and says only "on both faces".
- **What the user sees:** corners hold, and between them a curved edge may bow off its print along both faces, by up to ε_in over the sine. Say so to Ev. I would keep today's 10 ε_in limit there as the kernel's own, and report the distance. My "no limit" for edges does not survive Ev's doubt as a promise, and lifting it is no part of this.

## 3. What moves, and what is lost

- **How often:** never where the file prints finer than it declares. With prints 100 times finer than ε_in, 0 of 240 draws needed it, down to 0.02 rad. It acts where the last digit *is* the declared uncertainty: in every draw of the caps, and in 4 to 15 of 20 of the ordinary polyhedra, whose corners have four or more faces. So it is not only about small angles: 2's own move can leave a corner at 1 to 2 ε_in, and V must be in the same solve and not a step after it.
- **How far:** where it held, the faces moved 0.2 to 0.5 ε_in (median), at most 0.72 for the rounding writer. Without it a three-face corner moves no face at all.
- **The real cost: a good plane tilts because of a poor point.** A writer with exact planes and loose corners gets its exact planes moved by up to ε_in. At a fine ε such a face no longer lies flush with what was built against it, where a displaced corner breaks no relation. Exact relations, parallels included, stay conditions and come first. Levelness is not one and can be lost.
- **The bound must be met with room.** Solved to equality, the corner sits exactly at ε_in, and a later reading of it there can go either way by a rounding. Aim a little inside.

## 4. The flat loft wall

**No spline has to move (likely).** Import already reads a flat spline wall as a plane (PR 12479), so that corner is plane, plane, drill. Moving the two planes with the drill held still brings the corner within ε_in in about 95% of single corners drawn from 0.05 to 0.3 rad (1,023 of 1,076); with the drill shifted too, in all. So 2's solver for planes reaches most of the 26, if each drill is one fixed surface in it. A curved spline wall could only be moved rigidly, with its net unchanged; that comes later.

**Until then refuse, as today**, worded as the kernel's limit. To build and report now would teach users a promise that V then takes back.

## 5. The three answers, and what would change my mind

1. **V for corners, else refuse** (likely).
2. *No limit, reported.* Coherent, moves no face, reads the most. It loses because a user who measures a corner gets a number outside what the file claims, with only a report to say so. Second choice.
3. *Refuse past ε_in, as today.* Loses to V: same promise, fewer files.

**I would go back to 2 if** full-print files from other systems turn out often to have corners more than their declared ε_in from where their faces meet, since V would then tilt exact planes or refuse there. Count this on the corpus before building: it needs only each corner's distance, which the import already computes. **I would drop V for 3 if** the joint solve failed on most of the 26.

**Clause, in place of "how far the built one stands from the print … decides nothing":** "Each face moves by at most ε_in, and each vertex is built within ε_in of its print; the faces move for that where they must, in the same least movement. An edge runs where its faces then meet, and its distance from its print is reported. Where no such movement exists, import refuses, and names the uncertainty at which one does." My round-2 sentence on faces stands.

**Not checked:** nothing ran in the kernel. Planes only, except one tangent plane for the drill. That this kernel's own exports can have such corners is from reading `Corner::proves`, not from a file. Scripts: `B/v3.py`, `B/drill.py`, `B/edge.py`.
