---
id: a-tangent-past-the-shared-line-in-its-own-wall-ends-in-an-invariant
kind: issue
title: An edge whose tangent leans past the shared line in its own wall ends in an invariant failure
status: open
opened: 2026-12-26
priority: P2
cost: M
---

Found by the review of PR 10907, which neither causes nor cures it: the
reading is the same with and without that PR.

## What

`recl::resolve_edge_edge` takes an edge that bounds a wall at a shared line
to run on the wall's side of the line that its end tangent runs on. A fitted
edge's tangent errs inside its wall too. Where the edge stands closer to the
line than that error, the tangent can lie across the line, and the site then
reads the wall as its other half-plane.

`recl::laid_in_faces` takes what the tangent stands off the wall as an error,
and refuses where the edge stands no clearer of the line than that. It takes
the error inside the wall to be no more, and nothing measures it, so a
tangent that errs inside its wall alone passes.

The pose, in the wedges of `recl`'s row fixture (`recorded_wall_edge`): A's
wedge from 0 to 1 rad about the line and B's from 0 to 1.5 rad, both walls on
the plane y = 0 and glued one carrier, every tangent in its wall. B's wall's
edge stands 20 ε short of the line over a reach of 1, and its tangent 20 ε
past it. The true edge reads as a germ, and the tangent refuses as
`ClassificationInvariant`, "edge-edge membership disagreement between the two
solids".

Of 2,688 such poses at ε = 1e-9 (15 ε to 1e6 ε short, the same or twice that
past, 0 to 50 ε off the wall, with and without a held plane) none gave a wrong
side. In 541 the true edge reads and the leaned one refuses: 360 by that
invariant, and 181 by a margin in band.

## What a real corner would show

It takes a corner where a wall's edge leaves within some 10 to 30 ε of the
shared line, over the edge's own reach, and a fit whose tangent errs by that
much inside the wall. Nearer the line than about 10 ε the site refuses the
true edge as well, in band. A person would see a union refuse as a kernel
fault, with no recourse, where the honest answer is a result, or a refusal
that names the corner as too thin for the tolerance. No built body has shown
it. The error is not unheard of in size: the notch cuts of a lofted wall
leave tangents up to 29 ε off the wall, though at corners that are wide open.

What stops a wrong side is a cross-check of the two solids' readings, and not
a reading of the tangent's error, so no rule says that every such pose is
caught.

## Done when

The site reads an edge's side of the line from the edge, or from a tangent
that carries its fit's error inside the wall, and refuses typed where that
error reaches the line, with the pose above as a row.
