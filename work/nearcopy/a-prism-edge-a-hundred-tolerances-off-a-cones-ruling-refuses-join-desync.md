---
id: a-prism-edge-a-hundred-tolerances-off-a-cones-ruling-refuses-join-desync
kind: issue
title: A prism whose edge stands a hundred to a thousand tolerances off a cone's ruling refuses JoinDesync, where a cylinder's builds
status: open
opened: 2026-12-28
priority: P2
cost: M
---

**Found** once a line parallel to a cone's generator had its root. Before, every pose here refused
`CurvedPierceUnsupported` at the prism's opposite corner edge. `f64`, ε 1e-9.

**The document.** A frustum about `y` from radius `1 + d` at `y = 0` to `0.5 + d` at `y = 2`, and a square prism of side 1.5
whose corner edge is the ruling of the frustum with `d = 0` from `y = 1.5` down to 0.5, opening into it at 45° to each side.

| `d` | the frustum and the prism | a cylinder of radius `1 + d` and its prism |
|---|---|---|
| 0, 0.5 ε | builds, but the frustum less the prism | builds |
| 1e-7, 1e-6, -1e-6 | `JoinDesync`, "two distinct sites have one foot on their carrier" | builds |
| ±1e-4 | escalates, `Coincidence(Join)` | builds |
| 1e-2 | builds | builds |
| -1e-2 | `CurvedSectorSideUnsupported` | builds |

It comes nearer than the table's least too: at 30 ε off the ruling, 3 of 6 drawn documents (the review of PR 11982).
With the code of PR 12440 five drawn documents refuse so in all six operations, at 30 ε (3) and 300 ε (2) off.

Alike for the union, the meet and the prism less the frustum. A desync is a kernel fault's name, and the bodies are
sound.

**Done when** each `d` builds, or refuses by a name that is not a fault's.
