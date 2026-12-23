---
id: a-reading-refused-on-a-cones-other-nappe-refuses-the-faces-trace
kind: issue
title: A crossing reading refused on a cone's other nappe refuses the face's trace, which holds nothing there
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found while closing `a-line-past-a-cones-apex-crosses-its-phantom-nappe` (branch `trace/cone-face-nappe`). The trace door (`crates/topo/src/boolean/trace.rs`, `meetings`) now drops every meeting decided on the nappe of a cone the face does not hold (`on_nappe`, row `trace_cone_nappe`), and a solved touch there grazes nothing. Three readings of the other nappe still refuse the face's whole read, though the face holds nothing there; each is an over-refusal, never a wrong crossing:

- **A refusal of the crossing reading itself** (`cross`, mapped by `refused`): a pose or a meeting in the sliver band, a tangency the method cannot settle, a meter refused. `cross` reads the carrier whole and refuses for the whole span, so the door has no meeting to drop. A line grazing the mirror nappe within the band refuses `Escalated` for a face on the opening nappe.
- **A searched touch** (`Place::Proposed`) on the other nappe: `meetings` places a touch by its solved point only, so a proposed one still grazes. A line against a cone is solved in closed form, so this needs a circle (`circle_crossings_to`) whose touch is searched.
- **`plane_misses` never shows a plane misses a cone** (its docs): a plane that misses the face's nappe and meets the other reads no crossing, so a step refuses `NoSuchCrossing { found: 0 }` where `NoTrace` would name the cause.

**Done when** a reading of the other nappe alone refuses nothing the face holds, or each such refusal is shown unreachable, with a row for each case reached.
