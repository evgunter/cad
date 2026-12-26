---
id: no-scene-extrudes-at-a-lean
kind: unit
title: No scene extrudes along a leaning direction (Node::Extrude's slide)
status: open
opened: 2026-12-26
priority: P2
cost: E
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). Every document extrude in the tour writes `straight()`. A raked fin, a skewed web or a splayed leg would lean. A leaning disc refused at the time of the audit, so the outline is straight-sided unless PR 10812 has landed.
