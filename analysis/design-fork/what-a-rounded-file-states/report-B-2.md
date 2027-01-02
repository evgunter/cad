# Designer B, round 2

## What moved me, and what was not answered

- **C is right about the thin wedge, and my sentence was false** (sure). My argument was that between the printed edge and the built one each face stays within ε_in of the other. That holds where the two faces run on past each other (an edge nearly flat). Where they fold back on each other (a sharp wedge) there is no face beyond the print to be near. At a dihedral angle of 0.05 rad, a print 0.7 ε_in off both planes leaves the built tip 28 ε_in beyond the printed faces.
- **So one of my reasons for having no cap is gone; the others stand.** The cap tests the angle and not the file, and the file states the surfaces that put the tip there. I hold "no cap".
- **My own table shows that the one-corner proof never fails for planes**, however small the angle. So it is not enough alone: I change my answer to question 3.
- **A's wedges** (13 m moves when the earlier records stay) are stronger evidence than my 622 of 1000 orders, and settle that corners cannot keep that rule.
- **C's split**, file order for a *choice* among records and never for a *move*, is better than my "leave the pairs for later": I change my answer to question 1.
- **A's loop cut is a better account of cause C than my guess about the cone's seam.** It gives a number, 3.8e-9 m, that fits both readings. I defer to the trace.
- **A's guard that no second printed vertex names the same corner** was missing from mine, and so was the sentence on a vertex that the surfaces leave free. Both are below.
- **Not answered by either:** that an edge's end must be allowed to follow its vertex. `cover_each_other` still allows 10 ε_in there, so a well-crossing edge at a moved corner would refuse next. Also not taken up: a coarse part read at a run of fine ε loses exact *parallels*, below; A names this and accepts it.

## 1. How far "least, jointly" reaches: every move, with the planes held where they can be

**One solve for every class; file order only chooses among several records of one locus.** (likely)

- *Two rules cannot share a class.* A hole square to a face of a four-plane corner is ordinary. If corners move least and axes follow the earlier record, that plane has two masters, and a further rule must say who wins.
- *Numbering must not decide whether a part imports.* A user can neither see it nor change it, and the same part re-exported may flip. `[intrinsic.contingent]` names listing order outright.
- *"The earlier record stays" does not protect a level plane.* It keeps one only if the writer happened to print it first.

**But the tilt is a real loss, and I would limit it.** A plane turned by 1e-8 rad stands 1e-8 m off over a metre: ten times an ε of 1e-9. So a part later drawn level against it no longer meets it. Two conditions on "least", neither of them about order:

- **What already holds is kept.** Any relation that reads Zero at ε before the solve, two planes' being parallel included, is a condition of it. A plate's two sides stay parallel.
- **Planes are left as printed where the class can be made exact within ε_in without moving them**; only otherwise do they move. Today's catalogue does this for tangency (the planes stay, the cylinder moves), which is the commonest heal, a blend. Plain "least" would shift the walls of every blended part by nanometres. Reason: other parts and sketches are laid against planes. It cannot be the whole rule, because a long shaft turned to meet a small flat may need more than ε_in where turning the flat needs little. (unsure: this is a preference for a kind, and Ev may find plain "least" cleaner)

A four-plane corner must still move planes, by 1e-8 m or so, and report it. That is the price of the print: no answer leaves all four as printed.

## 2. What `[import]` may promise

C is right that it is not "the boundary lies within ε_in of the one printed". True instead:

> Each face lies on its printed surface, moved nowhere on the face by more than ε_in, and each edge and vertex is where those surfaces meet.

A tip may then stand ε_in over the sine from its print. That spread is the file's own: two planes printed to those digits place their edge no better. Near the tip the two walls are themselves within about ε_in of each other, so what is added or cut there is a sliver about that thin. I would say this in the PR and not in the clause.

## 3. The far side wants a reason of its own

Two planes at 1e-6 rad over a 1 m face, ε_in = 1e-6: the corner can be proved unique, and lies up to 2 m from the print. Yet over that face the two planes part by only 1e-6 m. The file, at its own precision, does not say that they are two planes at all.

**So the surfaces must definitely part, at the file's band, over the run of the faces and edges that meet there.** C's first report has this condition, and the code reads it for two planes (`PlanesCross`: the sine times the faces' run).

- *It is not the cap again.* The cap measures the move in ε_in, and so fixes an angle. This is an angle at its lever, as `[tolerance.epsilon]` asks: 1e-3 rad is fine over 0.1 m at ε_in = 1e-7, and not over 0.1 mm.
- *It bounds the move by the part's own size*: at most 2 ε_in/sin θ, so under 2/K of the run (a fifth, today).
- *A vertex needs it too.* Three planes that nearly share a line cross well in pairs and still fix no corner. So the third surface must definitely leave the edge of the other two, over that edge's length. *Not yet* in the code, as far as I read.
- *Its refusal speaks for itself*: these faces do not part enough, over their size, for a file of this precision to say where they meet. The way out is a file with more digits that declares a smaller ε_in. "No proof" stays a second, different ending: a limit of the kernel.

## 4. One `[ev]` PR, two questions

One principle heads both, and either can be answered alone.

1. **Is a printed vertex or edge held to the surfaces that the file puts it on, and not to the corner or curve that import builds from them?** What is built may then stand farther than ε_in from the print, which is reported and refuses nothing. *On no:* today's test stays, and sound files refuse wherever faces meet at a small angle.
2. **Where surfaces must move for the file's relations to hold, "these faces meet at one vertex" now among them, do they move together and least, with planes left alone where they can be, in place of "the earlier record stays"?** This changes your answer on PR 7074 (decision 3, "sure") for moves, and keeps it for which of several records of one surface stays. *On no to the second half:* corners move least, and symmetric pairs keep the earlier record.

**The clause text, whole.** In "Two tolerances, two roles", replacing "Healing may move geometry by up to O(ε_in) to make the chosen interpretation true":

> **A file states its topology exactly and its numbers to ε_in.** Which faces meet at an edge or a vertex is not rounded; where each lies is. So import builds the body of the file's topology on the file's surfaces: each face lies on its printed surface, moved nowhere on the face by more than ε_in, and each edge and vertex is where those surfaces meet. Healing makes such a move only for a relation that the file states or that reads Zero at its band.

Step 2, replacing "having verified that the file's curve lies within ε_in of it", and adding the vertex:

> having verified that the file's curve lies within ε_in of each surface that the file puts it on, and names one piece of their intersection. A vertex is read the same way: its point lies within ε_in of each surface around it, and names one corner of theirs, which no other vertex names. How far the built one stands from the print is reported and decides nothing, since it is the surfaces' miss over the sine of their angle. Where the surfaces do not definitely part at the file's band, over the run of the faces and edges that meet there, or where the print names no one piece, the file does not say where they meet, and import refuses. Where the surfaces leave a vertex free along a curve, the print alone places it, and holds it to ε_in. *Today's means* of naming one: a tube about the printed curve that holds one arc, and a ball about the printed point that holds one corner.

Step 3, first sentence, and the first half of its first bullet:

> **Healing**: a relation between surfaces that the topology states (those around a vertex share a point), or that reads Zero at the file's band (tangent, coaxial, axis-normal, two records of one locus), is made exact, each connected class of such relations solved jointly. The surfaces move least, every relation that already held still holds, and planes stay as printed where the class can be made exact within ε_in without moving them. Each move is reported. *Today's means* of "least": the sum of squares of each surface's movement at its faces' vertices.
> - No move depends on the file's order. Of several records of one locus, which nothing in the geometry tells apart, the earliest that holds the class of faces moving onto it stays (`[topo.one-record.kept]`).

*Not yet*, each with its row: a class with a corner and a surface other than a plane that must move; pairs still anchored at the earlier record; the corner's own parting test and one-corner proof, until which the 10 ε_in limit stands as the kernel's.

**Not checked:** nothing was run in a kernel. That planes can be held in most blend classes is from reading the catalogue. I drew no class that mixes corners with round surfaces.
