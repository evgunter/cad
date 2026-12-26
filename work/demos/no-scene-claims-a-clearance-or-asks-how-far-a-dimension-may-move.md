---
id: no-scene-claims-a-clearance-or-asks-how-far-a-dimension-may-move
kind: unit
title: No scene claims a clearance (Claim::Clearance) or asks how far a dimension may move (certified_range)
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
branch: demos/clearance-and-range
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). Two questions a designer asks of a part, both answered by public doors that no scene uses:

- "does the pin clear its hole by at least this much?" is `Claim::Clearance`. `chain`'s pins and holes are where a person would ask it;
- "how far can this dimension move before the part stops being valid?" is `pncad::analysis::certified_range`. It fits beside `plate`'s tolerance study, under the `certified` command, since it costs several interval replays.

## Read 2026-12-26 (nothing run)

`chain` has no pin in a hole. Its module header (`demos/tour/src/chain.rs`) says that the pins are separate extrudes rather than bores, "since a boolean between a bar and its pin would add a subject the study does not have", so there is no gap there to claim a clearance on unless the bars are bored first.
`demos/tour/src/clevis.rs` has the hole and no pin: one bore of radius `BORE_R` through both ears and hubs (`Node::Subtract`). A pin extruded and seated on that bore would give the claim its two bodies.
`ClearanceBounds` (`crates/editor-core/src/measure.rs`) has `AtLeast`, `AtMost`, `Equal` and `Within`, so "at least this much" is `AtLeast`. The calls to copy are in `crates/viewer/src/nodes.rs` and `pane/properties.rs`.
`certified_range` (`crates/editor-core/src/range.rs`) takes one `RangeField`, a seed, a `RangeBudget` and a stop. When it is stopped it keeps what was proven, so the scene can bound its cost. It pins every other parameter that has a spread, so on `plate` it answers for one parameter with the others at nominal, which is not the study's question.

## Closed

- **The clearance** is `chain::joint` (`demos/tour/src/chain.rs`), run by
  `demo-tour certified`. The row was wrong that `chain` has holes: its pins
  stand inside solid bars. So the joint is drawn as it is made, a link plate
  with two bores and a pin through one, and claims at least 0.03 mm of
  radial play, as drawn and over every pair of radii within tolerance.
  `the_joint_holds_its_whole_gap_and_no_more` (`demos/tour/tests/chain.rs`)
  holds the claim to the difference of the radii, and shows that one past it
  is violated by a pair that far apart.
- **The range** is `tolerance::spacing_range`, over the plate with its holes
  cut (`RANGE_REPLAYS` says what it costs). Inward it stops at the web's floor
  (0.05 mm), before the web closes (0.3 mm), and outward at the plate's end
  (1.2 mm). Each side is proven to within a twentieth of its limit.

What the two met is filed: `work/doctail/a-certified-range-does-not-say-what-stops-it.md`,
and evidence on `work/clear/a-lower-bounds-box-dependent-refusal-gives-the-drive-no-cue.md`,
`work/borders/meridian-edge-has-no-minting-builder.md` and
`work/tally/a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound.md`.
