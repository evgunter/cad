---
id: violated-witness-can-sit-off-the-trimmed-face
kind: issue
title: A clearance's Violated witness can sit a box-width past its face's edge, at a station read OnEdge within the band
status: open
opened: 2026-09-14
priority: P3
cost: E
---

The verifier is offered only stations that the faces' point doors place
on their faces (`Candidate::on_face_stations`), so a witness off the
trimmed face, as first filed, no longer comes back. One case is left.

A station the point door places `OnEdge` at the lane's enclosure can, at
one realization, lie a box-width past the edge. Measured in the review of
PR 6292 on m10_5's facing blocks over the ε/64 box, with
`CAD_AMBIGUITY_K=1.01`: `≥ 0.4 + 0.998ε` returns `Violated` with a pair
reading `0.39999999996874935 = 0.4 − 2·half`. At the pair's own `param`,
the box's midpoint, the faces are exactly 0.4 apart, so the pair does not
violate the bound at its own point, though the verdict is true elsewhere
in the box. At the default `K = 10` the band absorbs it.

A fix decides membership from the face's boundary, and adds no tolerance.
