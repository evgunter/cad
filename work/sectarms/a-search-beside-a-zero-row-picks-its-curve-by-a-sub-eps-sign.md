---
id: a-search-beside-a-zero-row-picks-its-curve-by-a-sub-eps-sign
kind: issue
title: Beside a spline wall's row within ε of its partner, which curve the search returns, and how many, turns on a difference below ε
status: open
opened: 2026-12-23
priority: P2
cost: H
design: true
---

Found by PR 9975's design (three designers, 2026-12-23).

Take a spline wall whose row is within ε of the partner, leaving it with a
slope of one sign. PR 9975 lets a certificate accept the row, or a curve
beside it in which the stored surfaces exactly meet, since the wall
between them is itself within ε of the partner. The search (C3 of
`crates/geom-brep/README.md`; the boundary pass, `ssi/boundary.rs`) still
chooses between them by the sign of the row's distance.

Measured at ε 1e-9, on a wall of slope 20 ε whose row dips 0.45 ε below
the partner twice: the exact section is two arcs, up to 22.5 mm up the
wall, and the search answers them. With the same row lifted by 0.45 ε in
place of the dips, the exact section is three points, and only the row can
be the edge. So one shape can build as one edge or as two, with slivers
thinner than ε beside the row, by a difference below ε.

Where the search cannot tell the two apart it refuses
(`SsiError::SideCoincidence`), and that stays right.

**Tried and dropped:** reporting a `Side` region wherever the row is Zero
and the slope one-signed. A prototype turned three rows red, one of them a
true diagonal section across a 5 cm wall. So what is owed is a rule for
which curve is returned, and not a wider region alone.

**To test first:** whether a later operation that cuts through the strip
succeeds on one of the two bodies and fails untyped on the other. If it
does, this is P1.
