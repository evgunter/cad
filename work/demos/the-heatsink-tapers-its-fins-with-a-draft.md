---
id: the-heatsink-tapers-its-fins-with-a-draft
kind: unit
title: No demo drafts a wall: the heatsink's fins are plain rectangular extrudes
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
pr: 11446
branch: demos/heatsink-impeller
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `Node::Draft` landed on 2026-12-23 and no scene uses it, nor `GeomPred::FaceLean`, the selector that picks walls to draft, nor any measure but `Distance`.

A cast or extruded heatsink has tapered fins, so `demos/tour/src/heatsink.rs` drafts its one fin before the pattern repeats it, picking the walls by their lean. Beside it the scene can ask its own document "is this one piece?" (`MeasurePrimitive::Solids` equal to 1) and what angle the fin's walls lean at (`MeasurePrimitive::Angle`).

## Read 2026-12-26 (nothing run)

What a draft would move in `demos/tour/src/heatsink.rs`, by reading `crates/topo/src/draft.rs`'s contract. A positive angle narrows a wall's section on the pull's side of the neutral plane and widens it on the other. So with the pull up and the fin's own bottom cap as the neutral plane, no section of the fin grows, and the foot clearances that the header argues for the base fillet (1/16 at the ninth fin's outer wall) do not shrink. A neutral plane higher up the fin widens the sunk part below it.
The fin is a rectangular extrude, so its walls are planes, which `DraftError::NotPlanar` asks, and none runs smoothly into a round, which `DraftError::NeighbourTangent` asks, as long as the draft comes before the fillet.
A drafted fin is no longer a box, so `FIN_GAIN`, the closed-form gain that the volumes are checked with, has to become a frustum's. `HEATSINK_NAMES_AT_5` is likely unmoved, since every drafted face keeps its key, but the node's own naming was not read.

## Closed (2026-12-26, PR 11446)

The one fin is seated on the plate and drafted by 3° before the row
repeats it. Its walls are the faces that stand parallel to the pull
(`GeomPred::FaceLean`), and the neutral plane is the plate's top face, so
a sunk fin and a flush one are both their drawn size where they leave the
plate, and add the same volume. The document asserts that the fin's four
walls lean at least 2° (`MeasurePrimitive::Angle`) and that the finished
part is one solid (`MeasurePrimitive::Solids`), and the scene edits the
draft to 1° once, where the first claim is violated. The volume is held to
the frustum's closed form at 5, 7 and 9 fins, and with flush fins at 5 and
7.
