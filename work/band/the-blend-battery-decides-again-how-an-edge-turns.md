---
id: the-blend-battery-decides-again-how-an-edge-turns
kind: issue
title: The blend battery takes a finished body and reads each picked edge's wedge again, though the body keeps the answer
status: open
opened: 2026-12-26
priority: P3
cost: M
---

`resolve_link` (`crates/sweep/src/blend/battery.rs`) asks
`topo::edge_wedge` for the verdict of each edge it is given. Its operand
is a finished body, so tier 3 has asked that already, and the body keeps
the answer: `Tier3Facts::class` (`crates/topo/src/rest_facts.rs`) holds
the crease and its side, the seam, or the cusp or slit. `EdgeClass::turn`
says which side of a half turn each is, and the battery's own arm for a
cusp or a slit takes its side from the same place (`WedgeEnd::side`).

The two agree today because both are the one door over the one body. The
cost is the fold run again for every picked edge, and a second place that
could come to disagree with what a selection by `GeomPred::EdgeTurn` says
of the same edge.

**What a kept class does not hold** is what the battery also reads off the
verdict: the margin of the sign (`decided_as`), which the link records and
a refusal prints, and the seam's own margin (`Resolved::Smooth`). So the
class can pick the arm and the side, but a body would have to keep the
margins too, or the link stop recording one, before the call goes. An edge
with no kept class still has to refuse with the verdict that says why
(`UnsettledWedge`).

## Owed

Whether the battery reads the class and gives up its margin, or the facts
keep the margin beside the class. Then one reading, in tier 3.
