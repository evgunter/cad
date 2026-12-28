---
id: an-arc-along-a-spline-wall-a-band-off-it-spends-its-budget
kind: issue
title: An arc that runs along a curved spline face a band or so off it is refused at the budget of its reading, having gained by every cut
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding

A quarter of the unit cylinder as a rational spline
(`clearance/part_distance/spline_rows.rs`'s `quarter`) and an arc concentric
with it, 0.9 rad long, at half its height. `read_to_face`
(`crates/topo/src/clearance/part_distance.rs`), ε 1e-9, `f64` lifted, at rest
and turned alike:

| the arc's distance | answer | cuts |
|---|---|---:|
| 100 bands outside | clear | 2,022 |
| 100 bands inside | clear | 2,208 |
| 1.1 bands outside | undecided at its budget | 4,096 |

At 1.1 bands it is still undecided at 60,000 cuts.

**Why.** Both sides bend along the direction they are parted in, and each
hull, or mean value, falls short by the square of its length. To gain the
tenth of a band that the gap has to spare, a piece and its cell may turn by
about 6e-5 rad each, so the arc is some fourteen thousand pieces. Every cut
pays on the way there, so the reading does not stall
(`STALL_CUTS`): the budget is what ends it.

**What would read it.** Both follow one circle, so their difference is flat:
a reading of the distance along the piece, over the foot's own path on the
patch, has no such term. The head already reads one from above
(`path_beside`).

**How ordinary it is** was not measured. No tour body meets it.

**Done when** a part that runs along a spline face at any distance past the
band clears at a cost that does not grow with its length over its gap.
