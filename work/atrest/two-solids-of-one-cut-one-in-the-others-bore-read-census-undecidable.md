---
id: two-solids-of-one-cut-one-in-the-others-bore-read-census-undecidable
kind: issue
title: Two solids of one cut, one standing in the other's bore a wall's thickness away, read CensusUndecidable
status: open
opened: 2026-12-26
priority: P3
cost: M
---


Filed by the TANG nested-rim lane (PR 11498). A pipe (radii 1 and 0.6,
`0 ≤ z ≤ 2`) less a pipe elbow of the same radii, bend radius 3, that starts
at `z = 2.3` on the pipe's axis and bends back into it toward `+x`. The cut
builds, at volume 1.72776964 (an independent quadrature: 1.72776964), and
passes tier 3. It has two solids: the part of the pipe's wall outside the
elbow, and the part inside the elbow's bore.

`validate_pseudomanifold` reads several of their curved face pairs as
`CensusUndecidable` ("a curved face of one is within reach of the other"), at
ε 1e-6 and 1e-9. The two never come nearer than 0.4: every point of the first
stands at least 1 from the elbow's core circle and every point of the second at
most 0.6. One lies within the other's convex hull, so no plane parts them, and
what would is a curved surface between them.

The other five operations of the pose pass tier 3 and 3′ at both.
