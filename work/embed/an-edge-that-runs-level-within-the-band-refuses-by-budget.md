---
id: an-edge-that-runs-level-within-the-band-refuses-by-budget
kind: issue
title: An edge that leaves the other face and then runs exactly level within the band refuses by the pair budget, not by naming the reading the question lacks
status: open
opened: 2026-12-23
priority: P2
cost: M
---

## Finding (EMBEDGATE, 2026-12-23)

Found while reviewing `embedgate/pinned-two-face-pair`, measured on main
at 85873af3ef9 by calling `embedded` on tier 3's facts, ε = 1e-9.

The body is a six-faced horn (4 by 2 by 1 m). One edge of its roof
leaves the shared vertex over the floor at a slope of 1e-2, turns level
within 6e-8 m, runs at a constant height to 3 m, then lifts by
(x − 3)²/10.

| height of the level run | verdict |
|---|---|
| 0.3 ε | `Budget`, 65,536 pairs, roof against floor |
| 30 ε | `Embedded`, 0.5 s |

The edge never meets the floor. On the level run every derivative of its
offset from the floor's plane is zero, so the pair's proof has no sign to
read at order one or two, and the run is inside the band, so no distance
clears it. No smaller cell changes either. `crates/topo/README.md`,
"The embedding question": where no smaller cell could show either, the
pair "refuses at once, and names the reading that it lacks". Today it is split to the budget.

## What would close it

The pair refuses at once, naming the edge, the face and that no order of
contact is read there. It is a refusal to decide, not a finding against
the body.

No kernel construction is known to make such a run; an import can.

An edge that keeps rising, however faintly, is not this: a body whose
edge reaches 0.30 ε at 3 m on a slope of 1e-10 is a thin wedge, and its
signs decide.
