---
id: two-caps-one-off-the-station-desync-the-join
kind: issue
title: Two rods capped near the axes' meeting point, one cap at it and one off, end in a join desync
status: open
opened: 2026-11-30
priority: P2
---


Found by TANG U2c's fix pass (PR 7906) while extending the near-node
order row. Inherited: main `23192da3f` answers the same in every cell
below, and no node is minted in these poses, so U2c's code is not on
their path.

**What.** Two unit rods at right angles. A is over `[0, 4]`, capped at
the axes' meeting point. B is about the other axis over `[d, 4]`, capped
`d` off it, so the nodes lie beyond B's cap and off B's wall face. At
ε 1e-9, every operation in both orders answers alike within a cell:

| d | answer |
|---|---|
| 1.5e-8 | `Escalated(Coincidence(Sectors))` |
| 4e-8 | `CurvedBooleanUnsupported` |
| 1e-6 | **`JoinDesync`, a kernel fault** |
| 1e-4 | `Escalated(Containment)` |
| 2e-4, 4e-4, 1e-3 | **`JoinDesync`** |

At 75° between the rods the same poses refuse typed up to `1e-4` and
build from `2e-4`. The fault is at right angles alone in what was
measured.

**Measured again** at main `ed898495db` and at `48bb212c7b` (branch
`oneround/rim-near-a-node`), over the order row's twenty offsets in all
eight poses and six operations, 960 cells at each ε:

| ε | faults at `ed898495db` | faults at `48bb212c7b` |
|---|---|---|
| 1e-6 | 42 | 24 |
| 1e-9 | 42 | 24 |
| 1e-12 | 36 | 24 |

The 24 are `JoinDesync` in this pose alone, each a fault at the base too:
all six operations at `0.03`, `0.3`, `1.01·√2` and `2` times `√escalate`.
No cell is a wrong body on either.

A fault where a typed refusal or a body is owed. The order row
(`bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order`)
runs this pose at every offset and lets `JoinDesync` stand there past the
band, alike in all six, by this row's name.

**Done when** the right-angle cells past the band build at their closed
forms or refuse typed, and the order row no longer lets the fault stand.
