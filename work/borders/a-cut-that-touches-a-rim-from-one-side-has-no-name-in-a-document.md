---
id: a-cut-that-touches-a-rim-from-one-side-has-no-name-in-a-document
kind: issue
title: A split whose plane touches a cylinder's rim and does not cross it builds, and a document refuses it at name emission as a kernel bug
status: closed
opened: 2026-12-25
closed: 2026-12-25
priority: P1
cost: M
---

Measured on main `f485a5d12b8`, at `f64`, eps 1e-9 (BOXFINISH's foot-reading lane).

**What a user meets.** A document: the disc of radius 1 in two arcs, extruded
by 1, and a `Split` by the plane that touches the bottom rim at azimuth phi and
leans psi off the wall's tangent plane there. It refuses, at every pose tried:
(psi, phi) = (1e-3, 0.4), (1e-3, 2.2), (0.1, 0.4), (0.3, 2.2), (0.7, 0.4),
(0.3, 1.0). The message calls it a kernel bug: "name emission found a kernel bug
[...] a split's crossing vertex does not hold exactly one piece of the edge it
crosses". Below the document, `topo::splitting::split` answers all six.

**Why** (read, not traced). The plane touches the rim at one point, so the split
divides the rim there and both pieces lie on one side.
`editor-core/src/names/emit_topo.rs` `crossing_sense` takes the vertex
for a crossing, whose half holds one piece that enters or leaves it. This half
holds two.

**Done** when the six poses build in a document, or refuse as what they are.
The rim's touch has no sense: it neither enters nor leaves.

It blocks `work/boxfinish/an-edge-join-over-a-box-walks-where-its-witness-carries-so-a-cut-that-touches-a-rim-is-left-open.md`
from being seen in a document: no such cut has a witness there.

## Closed

PR 11096. The six poses build and are named
(`a_split_that_touches_a_rim_is_named`). A bore's rim still refuses:
`a-cut-that-touches-a-bores-rim-refuses-its-names-as-a-kernel-bug`.
