---
id: a-sphere-cut-in-refuses-where-its-meridian-runs-between-two-loops-of-the-face
kind: issue
title: A sphere cut-in refuses where its meridian runs from one loop of the face to another, so a ball drilled through refuses a cut whose meridian meets a mouth clear of the seam
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found while building the cut-in's spline edges
(`a-sphere-cut-in-refuses-a-sphere-face-with-a-boundary-edge-that-is-not-a-circle`),
by the probe that
`work/cleavetail/cut-in-refusals-no-probe-reaches.md` asks for ("ends on
two loops").

## What

`apply_cut_ins` (`crates/topo/src/boolean/ops.rs`) cuts a sphere face
along a meridian from the nearest boundary below the section to the
nearest above, with `mef`, which wants both ends on one loop. Where one is
on a ring of the face, it refuses `FallbackExtentUnsupported { what: "the
cut's meridian joins two loops of the sphere face" }`.

A full revolve's ball is one face with one seam, so a hole whose mouth
misses the seam is a ring of it, and any section above or below that mouth
in azimuth refuses. The kind of the ring's edges does not matter.

## Measured (2026-12-26, ε 1e-9)

The unit ball poled on `y` with its seam on `z = 0, x > 0`, less the
radius-0.3 cylinder about the line `y = −0.4, z = 0`, which builds. Its
mouth at `−x` is a ring. Against the brick past the plane `p·d = cos 0.12`
(or up to it), `d` at latitude 0.35 and azimuth 2.9 rad from the seam: ∪,
∩ and both differences refuse so, in both orders. With `d` at azimuth 0.2,
above the mouth that crosses the seam, all of them build at their volumes
(`a_cut_in_runs_to_a_spline_edge_of_its_sphere_face`).

## Direction

Any cut that the section crosses is enough: the crossing layer needs an
edge there, and not a divided face. `mekr` along the same meridian joins
the ring to the other loop and divides nothing. To check: `ChartCuts`
pairs each cut's edge with a division (`ChartCuts::input_cell` reads
`divisions[i]` by an edge's index), a later cut's choice of a piece, and
that `slit::close_cuts` deletes a cut whose two sides were one face from
the start, giving the ring back.
