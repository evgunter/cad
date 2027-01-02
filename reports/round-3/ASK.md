# Round 3: Ev's comment

`[ev]` PR 12490 put your agreed answer (its body is `PR-BODY.md` here; your
round-2 answers are beside it). Ev answered on question 1:

> idk, if we're doing this then it seems like we ought to go fully 3D, instead of
> this half measure, but maybe that is too complex?

and asked on question 2 what the flat outline is (answered; leave it).

Ev's question probes the reasons; it is not a ruling. But the PR argued only
against corner points with a bend radius at each. So first **make the strongest
case you can for a path that is fully 3D**, as a complete design, and then say
which final state you recommend and why. Cost of getting there argues neither
way. A design too complex for its author to use, or for a reader to follow, does.

"Fully 3D" here: the path is one chain in one 3-D coordinate system of its own,
and its steps take points and directions of that space. Work out at least:

1. **The steps.** Which of today's PATHS steps (`line`, `line_to`, `.tangent()`,
   `.turn(δ)`, `.angle(θ)`, `.toward(p)`, the arcs by centre, by bulge, by
   radius and by tangency, `fillet`) have one meaning in space, which need one more
   number, and which have none? An arc that leaves along a known direction and
   ends at a written point is fixed by those two; say what fixes the others. Does
   every state that can be written mean something, as well as today's do?
2. **Written by places and written by turns.** A tube is described in shops both
   by points in space (XYZ) and by length, rotation and bend (LRA). The flat
   stretches are the second. Can one design hold both as forms of one step
   (`[recipe.forms]`), and is that better than either?
3. **The promises of §1b**, for a point or direction that two steps share.
4. **What joins later**: a helix leg, a spline through points in space, an arc that
   leaves a sharp corner out of its plane, a path read off a body's edges or
   through `Point` poses. Which design takes them without changing what it says now?
5. **A flat path in it**: written as it is today, or as a case with a zero in it?
   Is it then one way to write each thing (`[one-way]`, LQ3)?
6. **What the document and the viewer need**: `heading`, how a person draws and edits
   a path in space, and what a refusal has to name.
7. **Is the flat-stretch answer a half measure**, in the sense that it would have to be
   taken back or doubled when 3-D comes? Or a part of the full one, or the
   full one under another name?

The kernel facts: with its flatness check out, `path_sweep` builds every line-and-arc
chain that was tried in three planes, exactly. So the kernel prefers neither.

Write `round-3.md` in your own directory, at most 900 words: the fully 3-D design in
brief, your recommendation with its confidence, the one argument that decides it, what
is lost, and what you would put to Ev. Change only on an argument or a fact that
you can name. Read only.
