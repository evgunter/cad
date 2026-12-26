---
id: a-face-past-a-clamped-splines-domain-end-reads-its-distance-to-the-curves-end
kind: issue
title: a face past a clamped spline's domain end reads its distance to the curve's end as run
status: closed
opened: 2026-12-06
closed: 2026-12-24
pr: 8634
priority: P3
cost: M
design: true
refs: [a-spline-shared-edge-is-read-from-its-own-arc-so-a-run-along-it-counts]
---


A shared edge's locus is its carrier whole (`geom_brep::extent`'s
`Locus::of`): a line is read as the whole line, so a face running on
along it past the edge's end reads no run there. A clamped spline is
read over its domain, and the curve ends where the domain does. A face
whose boundary runs on past that end, along the tangent the two faces'
surfaces still meet on, reads each station there at its distance to
the curve's END, where a line in its place would read none: the same
over-read `a-spline-shared-edge-is-read-from-its-own-arc-so-a-run-along-it-counts`
retired inside the domain, left where the kernel holds no carrier to
read against.

It is permissive (a longer lever). Not measured: no body in the sweep
file or the tour's walk is known to have such a face; the populations
of that row (932 and 768 spline readings) were not probed for stations
past a domain end. What the locus should be there (the tangent ray,
the surfaces' own meeting, or a station barred from the run) is a
design question.

## Parked (2026-12-24, tracker clean-up)

On `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`: it deletes the locus that this row reads past its end. Read this row again when that lands, and close it if nothing is left of it.

## Closed (2026-12-24)

The embedding question reads no run, so nothing it decides stands on this
locus. What still reads it is tier 3's kept runs, which
`tier-3-keeps-no-run-for-the-embedding-question` deletes with the locus.
