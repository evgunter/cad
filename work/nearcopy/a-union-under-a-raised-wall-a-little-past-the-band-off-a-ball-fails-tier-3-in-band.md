---
id: a-union-under-a-raised-wall-a-little-past-the-band-off-a-ball-fails-tier-3-in-band
kind: issue
title: A union of a ball and a rod with a wall raised 14 ε off the ball fails its own tier 3′, with a vertex containment in band
status: open
opened: 2026-12-26
priority: P2
cost: M
---

**Found by the review of PR 11685, on main too** (ε 1e-9, Kε 1e-8). A rod has a sector
of its wall raised past the rim, so that the raised wall ends 14 ε off a ball that sits
on the rim, and the ball's radius is 0.5 or 0.9 ε larger than the rod's. The union
builds with the right volume and `validate_pseudomanifold` refuses it: the census leaves
`ContainRead::Vertex` in band (6.75e-9 in the second pose).

**Poses:** `elbow_box step 129`, `step 1085` and `step 1221`, of
`probes/review-edges-end-on-the-rim/elbow_box.rs` on `review/edges-end-on-the-rim`.

**Not read:** which vertex and which face the reading is of, and whether the body or the
check is wrong. `a-ball-a-little-over-the-band-larger-than-its-rod-unions-to-a-body-the-checks-refuse.md`
is refused by the same tier just past the band. Whether the two have one cause was not
looked at.
