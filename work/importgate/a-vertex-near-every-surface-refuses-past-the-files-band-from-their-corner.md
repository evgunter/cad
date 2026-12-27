---
id: a-vertex-near-every-surface-refuses-past-the-files-band-from-their-corner
kind: issue
title: A vertex printed within the file's uncertainty of every surface around it refuses where they meet at a small angle
status: open
opened: 2026-12-27
priority: P2
cost: M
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

## Done when

A vertex printed within the file's band of every surface around it, and nearer to
the corner built than to any other corner of theirs, imports at that corner; one
past the band of a surface still refuses. How far along the edges it may then be
moved is a rule to be written down first.
