---
id: a-vertex-near-every-surface-refuses-past-the-files-band-from-their-corner
kind: issue
title: A vertex printed within the file's uncertainty of every surface around it refuses where they meet at a small angle
status: open
opened: 2026-12-27
priority: P2
cost: M
design: true
---

Found by PR 11743's draw of files cut to few digits: a loft's wall with a
countersunk hole near the end of a straight side, 12 sizes, each printed to 7, 8
and 9 digits with its last digit as its uncertainty. 17 of the 36 refuse for this
at ε 1e-9. None of the review's 90 files of 7 to 9 digits does.

> entity #124: the file's statements miss each other by 1.628e-7 m
> (step_import::Reading::VertexBuilt), in the band it is read at (… ε_in = 1e-7 m)

The printed vertex stands 0.97e-8, 2.98e-8 and 0.74e-8 m from the wall, the plane
and the cone around it: within the file's 1e-7 of each. The three meet at a small
angle (the wall and the plane at a sine of 0.24, the three unit normals'
determinant 0.16), so a point within 1e-7 of each can stand six times that from
their corner. The corner is right and the file is sound; the vertex is held
to a distance that neither states.

It is the vertex's form of what
`a-flat-spline-walls-section-refuses-against-the-closed-form-it-is-read-as` is
for an edge.

## The rule proposed

**What the file states** is that the point lies on each surface around it, to
within ε_in. The rule: a printed vertex certified within ε_in of every surface
around it is the corner built there, if that corner is proved on every surface at
the run's ε, no second corner of theirs lies within the reach read, and the move is
below the escalation of the file's band (10 ε_in today). The vertex built is the
corner, and the move is reported.

**DESIGN.** `[import]` has vertex points built from the description and lets
healing move geometry "by up to O(ε_in)". It says "within ε_in" of an edge's curve
and has **no sentence for how near a printed vertex must be**. So this wants one:
"a printed vertex is held to the surfaces around it, each to ε_in, and not to
their corner".

**What wrong body it could let in:** a vertex at another corner of the same
surfaces, where two stand within 10 ε_in. The crossing table already answers
those as the file's ambiguity (`crossing_on`); a corner that a root gives is not
asked for a second one today, and would have to be. `cover_each_other` still holds
each edge to its print, ends included.

**Tried** in the same throwaway build, without the guard on a second corner: 16 of
the 17 files come back, all with one set of counts and with volumes that agree
across the digit counts, and none of the 90 changes. The moves were 1.1 to 5.2 ε_in. A vertex
moved off a surface by 1.5 uncertainties still refuses. One moved 1.5 along an
edge imports in one of four bodies, at the right corner: it is still within the
uncertainty of every surface.

**How common it is.** With the edge's rule built
(`a-flat-spline-walls-section-refuses-against-the-closed-form-it-is-read-as`), 26 of
48 files of a flat loft wall drilled at 0.12 to 0.3 rad, cut to 7 to 10 digits,
refuse for this and nothing earlier, by 1.05 to 4.5 ε_in.

## Done when

The sentence is ratified, and the rule built with a test for each guard: the second
corner, a surface missed, and the cap on the move.
