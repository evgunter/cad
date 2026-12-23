# Round 27: the final text, and one argument under it

You agreed on the rule and on the means in round 26. The lane has since built both and reported. Two things are asked. Short answers are enough; say so if nothing moves you.

**1. Is this text the rule you agreed, and is each sentence of it true of what is built?** It goes in `crates/geom-core/README.md`, before "Where an iteration stops".

> ### What an enclosure lets a reader claim
> 
> A reader claims only what is true of every value an enclosure holds. An
> enclosure of one value, met with an exact value, is certainly below it,
> certainly above it, or holds it. Where it holds it the reader says
> neither, and takes the claim that stands wherever in the enclosure the
> value is. No site widens an enclosure, stands a count of roundings in
> its place, or flattens it to one outward `f64` bound before it is met. A
> hull of many values is not an enclosure of one, and is never read as
> one.
> 
> Today's means, in the embedding certificate's walk (`topo::injective`),
> which meets the lines and ends a body stores with the exact sides of the
> cells it cuts:
> 
> - *A boundary line against a cell's side.* The line is on the side where
>   no value of it lies inside the cell and its bound nearest the cell is
>   the side. It is outside the cell where every value of it is. Where any
>   value may lie inside, it is a line in the cell, read as its enclosure.
>   A cell that lies whole inside a line's enclosure has that line as its
>   side, and the face is possibly anywhere in it and certainly nowhere.
> - *An edge two faces share, near its end.* The edge certainly runs as far
>   as its end's near bound and possibly as far as its far bound. The two
>   faces meet at most where the edge possibly runs, so that is where a
>   cell names it. Past the near bound it is named only inside the end
>   vertex's own enclosure, in a cell that stands to one side of the
>   edge's line, and only where what is read along it holds past any end:
>   where the edge is the line or circle its chart line is the image of.
> 

Three conditions were added after round 26, each from a print:
- the cell must stand to one side of the edge's line, read on the cell as its sheet clips it;
- the edge must be its own line or circle (`Along::of(edge).whole`), since a spline side was otherwise named zero past its certain span through a few-ulp concession;
- past the near bound, only inside the end vertex's joint enclosure (else the notched half donut refuses at `f64`).

**2. What does the joint condition protect?** The lane looked for a body that is falsely certified where the edge is named past the joint, and found none. Its account (report below): a named side is read by the separation's rate across the cell, with the separation zero on that side; for an edge that is its own line or circle, both carriers hold that whole line, so the separation is zero there wherever the edge ends. So a name past the end is true of the two surfaces. What it would wrongly allow is two faces that meet past the vertex: the zero is excused as "their shared edge" where they share none. The orchestrator reads that as the case the certificate exists to refuse (a violated body, which no Boolean makes), so the joint condition is what makes the certificate true, and it owes a unit row on a hand-made fixture, not a body.
- Is that right? If so, is the condition as written enough: can two faces meet, falsely excused, INSIDE the joint's enclosure, and is that the joint's own concession or something new?
- If it is wrong, say what the condition is for.

**Where main embeds and this refuses** (all at ε 1e-12, one cause each time: main's far-bound "past", false there): a vertex on a box face at `f64`, turned; the same vertex, and the bar, at Interval as built. Is there a true reading that would settle these, and is it this rule's or its own row?

## The lane's report, probe `ae2902660b`

- **The fin.** Three bodies were built to put two faces on one ruling past a shared edge's end. The revolve and the union merge walls on one carrier, so two of them give one face per cylinder, the notch again. The third, a thin box fin on a torus ring, keeps two torus faces sharing the top circle; it refuses at the fin's vertices on the landing, the candidate and both mutants alike, and no name past the joint arises there.
- **Names past the joint, with the joint condition removed, and how many of them certify:** bar 186 / 22; coaxial seam at Interval 380 / 46; the same off the grid 1328 / 160; vertex at Interval 920 / 110; vertex at `f64` 62 / 0; wedge 62 / 12; cone 9 / 2; notch 102 / 2 (and it refuses); cone wedge, rod and ball guards 0. Each certifies a good body for a true reason, the carrier.
- **Rows and the mutant each kills:** bar at `f64` (four ε), bar and coaxial seam at Interval: equality alone. Notch at `f64`: the joint condition removed. Wedge through the collar: "past" read at the far bound. Two unit rows: the straddle condition removed (the cell goes unpresented and splits), and the own-line-or-circle condition removed. The ball guards, cone top, nodes, rod, cone wedge and `topo`'s 702 hold under all of these.
- **Uncaught:** any shared edge named on its axis at any distance; the joint condition removed, on good bodies.
