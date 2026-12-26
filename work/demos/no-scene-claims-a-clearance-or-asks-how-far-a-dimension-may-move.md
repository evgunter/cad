---
id: no-scene-claims-a-clearance-or-asks-how-far-a-dimension-may-move
kind: unit
title: No scene claims a clearance (Claim::Clearance) or asks how far a dimension may move (certified_range)
status: open
opened: 2026-12-26
priority: P1
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). Two questions a designer asks of a part, both answered by public doors that no scene uses:

- "does the pin clear its hole by at least this much?" is `Claim::Clearance`. `chain`'s pins and holes are where a person would ask it;
- "how far can this dimension move before the part stops being valid?" is `pncad::analysis::certified_range`. It fits beside `plate`'s tolerance study, under the `certified` command, since it costs several interval replays.
