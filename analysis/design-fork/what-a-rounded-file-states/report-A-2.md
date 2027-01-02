# Round 2 — designer A

**What moved me.**
- *From C:* "least, jointly" should reach every continuous move (answer 1). I had kept the earlier record for pairs.
- *From C:* a crossing must be definite over the faces' run. My one-corner proof missed this: two planes cross once at any angle, so for planes it never refuses (answer 3).
- *From B:* edge ends need the allowance of their vertex's reach, and the 10 ε_in cap is already not one rule today.
- *From B:* the least-squares answer can pass ε_in on one face of a sound file whose last digit is about ε_in. My bound was on the sum of squares only. It is a limit to state in the row.

**Held.** No cap. Print compared with print. Topology is a statement of the file. Nobody answered these otherwise. B found independently that the cone file has no corner on more than two surfaces, so cause C stays out of the PR until the trace is in.

## 1. How far "least, jointly" reaches: every continuous move (`likely`)

- **The deciding argument: one class can hold both kinds.** A drilled plate whose corner is on four planes has an axis-normal pair and a shared corner in one connected class. "The earlier stays" and "least" then give two answers for the same plane. A pair would also change its rule when a corner is added to the part.
- **Numbering already decides imports.** I applied `snap.rs`'s stated rule to three coaxial records A–B–C, linked A–B and B–C: 4 of the 6 file orders refuse. That is a defect whatever becomes of corners.
- **The premise put to Ev was incomplete.** PR 7074 said nothing in the file prefers one record. The least move does prefer one answer, so this should be asked again and not slipped in.
- **File order keeps one job:** which of several records *of one locus* survives. That choice is discrete, and no least move decides it.

**Level and round-numbered planes.** I drew both cases at 8 digits:
- Level faces of stacked wedges with upright walls did not move (below 1e-16 m), although their corners are on four planes: the misfit is among the walls alone.
- A level face whose corners also hold three leaning planes moved 2.5e-9 and 5.0e-9 m. At ε = 1e-9 it may then not read flush with a native face at z = 0.

That is a real loss, it is reported, and a file with more digits avoids it. The earlier-record rule does not prevent it: it keeps the level plane only if the writer happened to list it first. A rule that favours round numbers would guess at intent. A user can understand "moved 5e-9 m"; nobody can act on "refused because of the numbering".

## 2. What may be promised of the body: C is right (`sure`)

B's argument shows that the two *sheets* stay close to each other between the print and the built edge. It does not bound the distance between the boundaries. On a knife edge of 0.05 rad with ε_in = 1e-6, a print short of the tip by 4e-5 m can lie within ε_in of both planes. The built tip then stands up to 4e-5 m from everything printed. B is right for two faces that are nearly flat to each other, where the edge slides along what is almost one sheet.

What is true: each face lies on its printed surface to O(ε_in), the topology is the file's, and edges and vertices are where those surfaces meet. It is O(ε_in) and not ε_in, because recognition and healing may each move a surface. In the knife edge, what is gained or lost is a sliver no thicker than about 2 ε_in. That is a good sentence for the PR body, but I have not proved it for every corner, so it stays out of the clause.

## 3. The far side: it needs a reason of its own (`likely`)

"No proof of one corner" is a limit of the kernel, and for planes it never fires. The file's own ambiguity is different: **over the faces that meet there, the surfaces are not told apart at ε_in**, so the file does not say where they cross.

- **The rule.** The angle, times the run of the faces, must read definite at the file's band. For a vertex: along each edge ending there, the surface that stops the edge must part from it definitely over the edge's run. `Reading::PlanesCross` already asks this for two planes, levered at the faces' run.
- **Two walls at 1e-6 rad, ε_in = 1e-7.** Over faces 0.1 m wide they part by 1e-7: not told apart, refused. Over 10 m they part by 1e-5, which is definite. The edge may then be built 0.1 m from its print, 1% of the faces.
- **So the move is bounded by the feature:** about ε_in over the angle is less than the run over K. This is C's bound. It is no hidden angular tolerance, since it reads a displacement at a length, as `[tolerance.epsilon]` asks.
- **Three endings, three voices.** Surfaces not told apart: the file's ambiguity, offering a smaller ε_in if the file is that exact. Two corners within reach: likewise. Told apart but no proof found: the kernel's limit, naming its row.

## 4. One `[ev]` PR, two questions

One PR, because both follow from its first sentence. Each can be answered alone.

1. **Should import hold a printed edge or vertex to the surfaces that the file puts it on, each within ε_in, and not to the curve or corner it builds from them, with the distance between the two reported and not limited?** *Yes:* I build it. *Yes, with a limit:* 10 ε_in stays, worded as the kernel's. *No:* sound files keep refusing where faces meet at a small angle.
2. **Where printed surfaces miss a relation the file states, such as four planes through one vertex, should they all move together by the least that makes it true, in place of the earlier record staying (your "sure" on PR 7074, question 3)?** *Yes:* corners first, then the existing relations. *Corners only:* the earlier record stays elsewhere, and a class holding both refuses. *No:* such a file needs a run at a coarser ε.

**Clause text, whole.** After "Two tolerances, two roles" (whose healing sentence becomes "Healing may move a *surface* by up to O(ε_in) …"):

> **A file states its topology exactly and its numbers to ε_in.** Which faces meet at an edge or a vertex is not rounded; where each face lies is. So the body built has the file's topology, each of its faces lies on the surface printed for it to O(ε_in), and its edges and vertices are where those surfaces meet. Where they meet at a small angle, that can be much farther than ε_in from the printed edge or vertex.

Step 2, for "having verified that the file's curve lies within ε_in of it":

> having verified that the file's curve lies within ε_in of each surface that it is stated on, and that it names one piece of their intersection. A vertex is read the same way: its point is held to each surface around it, and names one corner. How far the built one stands from the print is reported and decides nothing. Where the surfaces leave a vertex free along a curve, its print is all that places it, and it is held to ε_in there. Surfaces that the file's band does not tell apart over the faces that meet refuse as the file's ambiguity, and so does a print that two corners or two pieces answer to. One that is not proved to name a single piece refuses as a limit of the kernel.

Step 3, its opening and its first bullet:

> **Healing**: a relation between surfaces that the topology states (those around a vertex share its point), or that reads Zero at the file's band (tangent, coaxial, axis-normal, two records of one locus), is made exact. The surfaces of a connected class move together, by the least movement of their faces that makes all its relations true, so the file's order decides neither whether a class heals nor where it goes. A class that this would move past ε_in refuses. Each move is reported.
> - Of several records of one locus, the earliest that holds the class of faces moving onto it stays (`[topo.one-record.kept]`): which record is kept is no movement, and nothing else decides it. A net side whose control points read one point is made exactly the first of them.
> - *Today's means:* one construction for each relation, from a closed catalogue, the earlier record staying. *Not yet:* the joint solve, for planes around a vertex first, then for the catalogue's relations (link the rows).

The other bullets of step 3 stay.

**Not checked:** no build was run. The draws are of planes only (`level.py`, `pair.py`, `knife.py` in my directory), and `pair.py` applies the module doc's rule and not the code.
