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

## Read 2026-12-26 (nothing run)

`chain` has no pin in a hole. Its module header (`demos/tour/src/chain.rs`) says that the pins are separate extrudes rather than bores, "since a boolean between a bar and its pin would add a subject the study does not have", so there is no gap there to claim a clearance on unless the bars are bored first.
`demos/tour/src/clevis.rs` has the hole and no pin: one bore of radius `BORE_R` through both ears and hubs (`Node::Subtract`). A pin extruded and seated on that bore would give the claim its two bodies.
`ClearanceBounds` (`crates/editor-core/src/measure.rs`) has `AtLeast`, `AtMost`, `Equal` and `Within`, so "at least this much" is `AtLeast`. The calls to copy are in `crates/viewer/src/nodes.rs` and `pane/properties.rs`.
`certified_range` (`crates/editor-core/src/range.rs`) takes one `RangeField`, a seed, a `RangeBudget` and a stop. When it is stopped it keeps what was proven, so the scene can bound its cost. It pins every other parameter that has a spread, so on `plate` it answers for one parameter with the others at nominal, which is not the study's question.
