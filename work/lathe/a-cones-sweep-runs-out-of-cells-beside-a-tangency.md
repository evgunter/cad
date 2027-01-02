---
id: a-cones-sweep-runs-out-of-cells-beside-a-tangency
kind: issue
title: A cone and a rod a few nanometres off a tangency refuse, since the sweep's cells run out beside the tangent ruling
status: closed
opened: 2026-12-28
closed: 2027-01-02
priority: P2
cost: E
---

Found by the review of PR 10976.

A cone whose generators fall one in two, and a round rod of radius 0.05 beside
it, `30 ε` off touching one generator, turned 0.6 rad out of square to it in the
tangent plane, over a region of radius 1.5: the pose of
`pair_section::wiring::a_thin_rod_beside_a_cones_tangency_carries`
(`crates/geom-brep/src/pair_section.rs`), with its gap let down to `30 ε` at any ε.
The pair refuses `Spent`, `ruling_cells` at 32 769:

| ε | gap | section |
|---|---|---|
| 1e-13, 1e-12, 1.36e-12 | 3e-12 to 4.1e-11 | two loops |
| 1.37e-12 to 2e-10 | 4.1e-11 to 6e-9 | refuses |
| 3e-10 | 9e-9 | refuses on main at 68e3d227de6, two loops on PR 10976 |
| 1e-9 to 1e-6 | 3e-8 to 3e-5 | two loops |

Main refuses alike but for the one line, so the elliptic wall is no part of it.
The two loops are right wherever they are given. The row keeps its gap at 3e-8 or
more, and so holds at every ε.

**Likely why** (read, not traced): `RuledCone::axis_distance`
(`crates/geom-brep/src/pair_section/ruling.rs`) reads a ruling's distance from the
rod's axis by enclosures of its two terms, wide in proportion to the cell. Beside the
tangent ruling the clearance is the gap and a square of the angle, so cells are
halved to about the gap and square there, and their number grows as `1/√gap`. The
clearance read by its mean value about the cell's middle too, `δ(φ₀) + δ′·w/2`,
from the slope that the sweep already has, is wide as the square of the cell, and
would take a number that grows as the gap's logarithm. `form_ceiling` and the
coverage (`ruling::coverage`) read theirs so.

Why the least three pass is not known.

**Done when** the pose is answered at each ε above, and the row's gap is `30 ε` at
all of them.

## Closed

The likely cause was the cause. The ruling's distance from the rod's axis is read by
its mean value about the cell's middle too (`RuledCone::centred_axis_distance`), and
the sweep takes 46 cells at a gap of 4e-3 and 102 at 4e-11, where it took over 32,769
(`a_sweep_beside_a_tangency_takes_cells_by_its_gaps_logarithm`). The pose is answered,
two loops, from 30 ε up at the least ε.

Its march is another matter: at the least ε it refuses from a gap of 1e-9 down
(`work/ssi/a-section-a-hair-off-a-tangency-refuses-its-marchs-tube.md`), so the gap in
`a_thin_rod_beside_a_cones_tangency_carries` is still 3e-8 at the least.
