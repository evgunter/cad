# Designer B: what a rounded file states about its corners and edges

## Recommendation

**A file states its topology exactly and its numbers to ε_in.** That one sentence should head `[import]`. "These faces meet at this vertex" is not rounded; where each face lies is. Two rules follow, and they answer the three cases.

1. **A printed vertex or edge is held to the surfaces that meet there, each to ε_in, and never to the locus built from them. It says *which* corner or curve of those surfaces is meant.** Import builds that one at ε where it is proved to be the only one the print can mean, *however far it lies from the print*, and reports the move. (Cases 2 and 3: one question. Sure of the rule; likely on dropping the 10 ε_in cap.)
2. **Where the surfaces as printed do not meet as the topology says, healing moves the surfaces until they do**, all surfaces of the connected class at once, by the least movement of their faces, and no more than ε_in. (Case 1: a second question with the same root. Sure that they must move; likely on least movement.)

**Why.** The body built then has the file's own topology, and its boundary lies within ε_in of the stated one, point for point, which is what "correct to within ε_in" means (`[intrinsic.epsilon]`). Certification at ε, and the at-rest gate, are untouched. Nothing refuses only because two surfaces meet at a small angle or four faces share a corner.

**May move:** surfaces, only to make a relation true (one the topology states, or one that reads Zero at the file's band, as today). Vertices and curves are not "moved": they are rebuilt from the surfaces, as `[intent.stored]` requires. **Must refuse:** a print off one of its surfaces; surfaces that leave open which corner or curve is meant; a topology that no movement within ε_in makes true.

## Corrections to the premise

- **Cause C is not shown to be the four-face corner (sure, by reading the file).** The brief and the tracker row say the 102 refused holes in cones have case 1's cause. The review's own exhibit, `sound-cones/cross-hole-8-digits.step`, has three faces in all (cone, cylinder, plane), and no vertex of it lies on more than two surfaces. So no corner there can lack a point. The review says only that an edge's end misses by about the print's rounding. What the vertices do have is *seams*: the hole cuts the cone's seam into two pieces, and each seam ties two vertices that are otherwise free. I suspect that (unsure: I could run nothing). It needs its own trace; do not count the 102 as evidence for rule 2, or promise them as its gain.
- **"Up to ten ε_in" holds only for a closed-form section.** For a fitted section `own_piece` caps at ten times the distance read and at the proved tube, so a fitted edge may already be built farther from its print than a closed-form one. The cap is not one rule today.
- **"Three planes always share a point, so a corner of three is not hit"** is right only where the three normals are well apart; otherwise it is case 2.
- Ratified text: nothing says how near a printed *vertex* must be. "The file's curve lies within ε_in of it" came from agent-written text that Ev approved as a whole on PR 7074 (reworded in the December prose pass); Ev's comments there never took up this distance. "The earlier record stays" was put to Ev as a question there, marked *unsure* by all the designers, and answered "sure". Rule 2 does not use it, so it narrows that answer (Question 2).

## Rule 1: the reach

**Terms.** Let a printed vertex or edge have surfaces S₁…Sₙ around it. Its *reach* is the set of points within ε_in of every Sᵢ. For two planes crossing at angle θ it is a prism about their line, some ε_in/sin θ long across; for three, a small parallelepiped about the corner.

**The rule.** The print lies in the reach. The piece of the reach that holds it must contain exactly one corner (or one arc) of the surfaces. That is what import builds.

**Why this is the right notion, not a looser one.**
- *It is what the print is evidence of.* A writer puts a vertex near each surface. Nobody states its distance from the exact corner, which grows as 1/sin θ for the same quality of print.
- *It bounds the body.* Between the printed edge and the built one, both faces run inside the reach, so they are within ε_in of each other. Trimming them at one place or the other moves no point of the boundary by more than about ε_in, even where the edge itself moves 50 ε_in. `[edges]` already says this of ε: near-parallel surfaces share a wide strip, and the edge is where the body trims them.
- *It refuses where the surfaces do not decide*, as `[intrinsic.no-guess]` asks: if the reach joins two corners, or an edge's two branches, no answer is picked.

**A proof exists and is cheap (likely).** Let F(x) be the n = 3 signed distances, and σ a lower bound on the least singular value of F's derivative over a ball of radius ρ about the print. If σ > 0, F is one-to-one there, so the ball holds at most one corner. If also 2√3·ε_in/σ < ρ, the reach's piece cannot leave the ball. So the corner found is the only one. For edges, the proved tube (`analytic_tube_radius`) already does this.

**Drawn** (three surfaces, two crossing at θ, the third generic; prints spread over the whole reach, which is the worst case; u = ε_in = 1e-7 m; 300 each):

| θ (rad) | corner off print, median / max | past 10 u | proved unique: planes / one sphere of radius 5 mm |
|---|---|---|---|
| 0.24 | 3.4 / 10 u | 1% | all / all |
| 0.12 | 6 / 20 u | 23% | all / all |
| 0.05 | 13 / 50 u | 58% | all / all |
| 0.02 | 34 / 128 u | 83% | all / none |
| 0.001 | 690 / 2500 u | 99% | all / none |

The proof fails by itself where curvature makes the corner doubtful. **The 10 ε_in cap does no such work**: it refuses sound corners from about 0.24 rad down, at an angle that means nothing to the user, and would be a hidden angular tolerance, which `[tolerance.epsilon]` rules out. In all draws the segment from print to corner stayed within ε_in of all three surfaces, which is the bound on the body.

**Three consequences to build with it.**
- *Compare print with print.* The printed vertex is held to the surface *as the file prints it*. Where import read a flat spline wall as a plane, or healed a surface by m, the search on the built surface uses ε_in + m. Otherwise a sound file is charged twice for one rounding.
- *Ends follow.* `cover_each_other` must allow an edge to end short of, or past, its print by the stretch that lies in its end vertex's reach, in place of 10 ε_in. Else a well-crossing edge at a moved corner refuses next.
- *Neighbours are the gate's.* A corner that slides past another vertex turns an edge round or makes a loop cross itself; both already refuse (edge sense; `LoopCrossesItself`).

**Worked example.** Two planes at 0.05 rad and a third across them, ε_in = 1e-6, ε = 1e-9. The print is 0.7e-6 m off each; the corner is 2e-5 m away. Today: refused, "statements miss each other". Under the 10 ε_in cap: refused still. Here: built at the corner, move reported as 2e-5 m, and the faces nowhere more than 1e-6 m from the file's.

## Rule 2: incidence is a stated relation, made exact by the least movement

A corner on n > 3 surfaces is n − 3 conditions on them. The file *states* them, exactly. They are stronger evidence than the tangencies and common axes import already heals, which it only infers. So the rounding is in the surfaces, and they move.

**Which surface moves: none is chosen.** The class is every surface joined by such corners. Among the positions that make every stated incidence exact, take the one that moves the faces least: today's means, the least sum of squares of each surface's movement at its own faces' vertices. Then read each face's movement at the file's band (Zero applies, in band refuses as ambiguous, past it refuses), read every incidence at ε, and report each move.

- *Independent of record order, of frame, and of which face is listed first* (`[intrinsic.contingent]`, `[intrinsic.invariance]`). `[import]` lets the file's order decide only "where nothing in the geometry prefers one record"; here the geometry does.
- *Other corners are not a special case.* All are in the one solve.
- *A full-print file is not touched*: all its incidences read Zero at ε, as for a class that is already exact today.

**Tried in Python** on four polyhedra with corners of 4 and 6 faces (8 to 14 faces; 20 random poses each at 8 and 7 digits). Two steps of Newton's method leave at most 3e-16 m. Movement at 8 digits (ε_in 1e-6) was at most 4.3e-8 m, and at 7 digits (1e-5) at most 6e-7 m: under a tenth of ε_in, and less than the print's own miss.

**"The earlier record stays", taken face by face, fails**: on a cuboctahedron (14 faces, every corner on four) 622 of 1000 file orders ask a plane to pass through four points already fixed. The same solid would import or refuse by its numbering.

**Today's reach should be planes.** A class that holds an inexact corner and also a round or spline surface tied to a moving plane refuses, naming a tracker row, until it is solved jointly. A hole square to a face of such a corner is common, so that is the next step, not a remote one. A corner already exact once tangencies and axes are healed (a ball in a rounded box's corner) asks nothing.

**Limit, stated plainly.** For a sound file a solution within ε_in exists: the writer's own body. The least-squares one can exceed it at a single point, though not in the sum of squares. Files that print their last digit at ε_in may thus read in band; I drew none. Minimising the *greatest* movement would close that, but need not have one answer.

## The text I would put in `[import]`

After "Two tolerances, two roles":

> **A file states its topology exactly and its numbers to ε_in.** Which faces meet at an edge or a vertex is not rounded; where each lies is. So import builds the body that has the file's topology and whose boundary lies within ε_in of the one printed, and refuses where there is none, or where the surfaces do not say which.

Step 2, in place of "having verified that the file's curve lies within ε_in of it":

> having verified that the file's curve lies within ε_in of each surface that meets there, and that it names one curve of theirs: the points within ε_in of them all, about the print, hold no second. A vertex is read the same way. How far the built one stands from the print is reported and decides nothing, since it grows without limit as the surfaces near tangency.

Step 3, first sentence extended:

> a relation between surfaces that the topology states (more than three through one vertex), or that reads Zero at the file's band (…), is made exact […]. Where surfaces must move to meet as stated, they move together and least, so neither the file's order nor a choice among them decides.

Add: *Not yet* for classes with surfaces other than planes, linked to its row. The last refusal bullet of step 3 stays, with "data no description satisfies within ε_in" now meaning this.

## Every other coherent answer, and why it lost

**For a printed vertex or edge**
- *Within ε_in of the built one (today's vertex).* Simple, but refuses sound files by the angle of their faces, and no ε_in the user can honestly declare helps.
- *Near each surface, and within 10 ε_in of the built one (the vertex row's proposal; today's closed-form edge).* Right idea with an extra limit that no principle gives. Its one honest use is as a guard where no uniqueness proof is built; then it is a limit of the kernel and should say so. This is the fallback if Ev wants the smaller step, and the easiest to widen later.
- *Move the surfaces to fit the printed points.* Every print would then be within ε_in of its cell, literally. But caches would flow back into descriptions (`[intent.stored]`), and every plane in every rounded file would tilt for no gain.

**For a corner of more than three**
- *Refuse, and tell the user to run at ε_in (today).* Honest, but permanent for a whole class of ordinary parts, and ε is the document's, so one coarse part would coarsen everything.
- *Split the corner into two joined by a short edge.* Each piece certifies at ε; but it is an edge the file does not state, and which two faces get it is decided by rounding. This is the wrong body "with nothing said".
- *Let that vertex carry a looser tolerance.* Against `[tolerance]` and `[tolerance.boundary]`: no native body has one.
- *Keep the earliest records, move the later.* Keeps round numbers such as z = 0 exactly, its real merit: least movement may leave such a plane tilted by 1e-8. Loses because import would depend on file order (above).

## Questions for Ev

1. Is a printed vertex or edge held to the surfaces that meet there, and not to the corner or curve built from them, with no limit on the reported move where the corner is proved the only one? *On "yes, with a cap": keep 10 ε_in, worded as the kernel's limit.*
2. Do surfaces that must move to meet as the topology states move together and least, in place of the earlier record staying?

Not asked, but it follows: least movement could later replace "the earlier record stays" for tangent and coaxial classes too, which would close `a-snap-class-whose-solve-moves-a-surface-twice-refuses`. I would do that only after rule 2 is built (unsure: it trades kept round numbers for order-independence in the commonest case).

## For the orchestrator

- **Confidence.** Premise correction on the exhibit: sure. Rule 1: sure; no cap: likely. Surfaces move for stated incidence: sure; least squares as the means: likely; scope of planes first: likely.
- **Could not check** (no build): any kernel run; cause C's real cause; whether the gate catches *every* corner that slides past a neighbour (I read that the checks exist, not that they are complete); the uniqueness proof on a spline wall, where F needs the wall's implicit distance or its chart. My corner draws used planes and one sphere.
- **Row to correct:** `work/importgate/a-corner-of-four-faces-printed-coarser-than-eps-has-no-point.md` claims cause C; split it into a row of its own. `a-seam-vertex-is-footed-by-the-files-order` may be related: a seam's two free ends are stated to lie on one generator, so they too should be placed together and not by record order.
- **Bears on this:** `is-eps-in-the-file-bands-zero-or-its-escalation` is open. I took ε_in as the band's zero, as the code does.
- **After rule 1**, the refusals that offer a larger ε_in from the distance to the *built* curve (`the-eps-in-a-refusal-offers-for-an-edge-between-nearly-tangent-walls-…`) should offer the distance to the surfaces.
- Answered before opening the two rows. The vertex row reached the same rule but for the cap. Scripts: `B/sim.py`, `B/corner.py`, `B/topo.py`, `B/cone.py`.
