# Long-term ideas

Things that the kernel could do one day. **Nothing here is scheduled or
binding.** Where an idea needs something first, it says so, and whoever
builds that can see that the idea has become cheap. An idea leaves this
page when it goes into a plan with Ev's sign-off.

## I1 — Custom checks for parts

A part could carry checks of its own, which run beside the kernel's. A
check is certified where the geometry allows it. One that rests on a
rule of thumb says so, and the two are never mixed. The checks registry
is their home (DISCIPLINES-DESIGN DS6, `editor_core::checks`,
`crates/editor-core/CHECKS.md`).

- **(0) Slivers.** Warn about a step that the kernel can tell from zero
  but a person looking at the part cannot, since it is probably a
  mistake. It never refuses, because the step may be meant. The kernel's
  own threshold, K (`docs/K-REPORT.md`), cannot do this job: it guards
  what the kernel may certify, and says nothing about what was intended.
  The margins are already recorded, so this is a comparison with a
  length taken from the size of the model, or of a pixel at the current
  zoom. It is the easiest one.
- **(0b) Connectedness.** Built: the registry's first check. It counts
  the separate pieces of a body, and warns when there are more than the
  document states. A count that is meant is an assertion,
  `solids(x) = n`.
- **(a) Whether a part sticks in its mould.** That a part has a way out
  of its mould, and that its walls lean by an asked angle, are claims that
  its author makes (DRAFT-DESIGN DR6). How much upright wall is too much
  depends on friction. If the angle alone turns out too strict, model the
  friction, and do not add an allowance to the claim (Ev, PR 11373). It
  needs materials on parts.
- **(b) Heat.** Do the fits still hold at another temperature, with each
  part scaled by its material's expansion? It needs materials on parts,
  and clearances.
- **(c) Tool access.** Can a hand with a screwdriver reach each screw?
  It needs swept volumes and a library of tools.
- **(d) Machinability**, for each way of making a part. We do not know
  the rules of thumb yet.

## I2 — Design for measurement

- **(a)** Ask what tolerance is needed at the places that will be
  measured, and not only over a whole feature. It needs interval
  tolerancing (M10).
- **(b)** A machinist measures a width at one or two points, while the
  design needs it to hold everywhere. Given an assumption about how much
  a surface can vary, find the tolerance at those points that is enough.
  The assumption is written in the document, so that it is not a guess
  of ours.

## I3 — Fits from a handbook

Write a fit as `H7/p6` for steel at 12 mm, and look its numbers up in a
published table. It needs a way to state an interference fit, which no
contact class does today (CONTACT-DESIGN C6), and a way to record which
version of the table was used, since that is an input like any other. It
goes well with I1(b) and I2.

## I4 — Drawings as SVG

- **(0) Faces in their own coordinates.** Built: the `uv` lane
  (`demos/README.md`).
- **(a) Wireframes.** Draw the edges of a part from a given side. A flat
  view of a line, a circle, an ellipse or a rational spline is again a
  curve that can be written exactly, and SVG has lines and elliptic
  arcs. It is fast, and does not replace the shaded pictures: a cylinder
  would be two circles with nothing between them.
- **(b) Engineering drawings**, with hidden lines. This is in
  `docs/DESIGN.md`'s Band 3. It needs the outline of a curved surface as
  seen from one side, and that is as hard as intersecting two surfaces.
  (a) is not a step towards it. Doing only the simple surfaces is not
  worth it alone: the picture would be wrong wherever one meets a NURBS
  face, and hidden lines would still be to do.

## GUI ideas

The rules that these build on are the witness rules W1–W9 in
`crates/editor-core/README.md`, and the naming rules in
`crates/editor-core/src/names/README.md`. A *witness* is the solved
position of a sketch, which the document stores so that a rebuild picks
the same solution.

- **Dragging stops at a wall** (W2, W4). Some drags reach a point where
  a sketch has to jump to another solution. There the dragged point
  would stick, and a modifier key would take it across. So an ordinary
  drag never changes which solution is meant, and never has to ask.
- **Refreshing many witnesses at once** (W4). Where it is certain that
  the solution is the same one, nothing changes for the user. So do it
  silently, and ask only where it is not certain.
- **Showing how close a wall is** (W3), while dragging, so that a
  question does not come as a surprise.
- **Paint through a boolean.** Paint stays on the body that was painted.
  When a painted body goes into a boolean, offer to move its paint to
  the result with one click. Guessing which new face an old one became
  is banned (N5).
- **Undo as a tree.** An edit after an undo starts a new branch, and the
  old one stays reachable. The state is already kept that way
  (`viewer::history`). A way to pick a branch is what is missing. The
  folder's store keeps the history (`crates/editor-core/ASSEMBLY.md`
  AQ1), so a document does not grow with its past.
