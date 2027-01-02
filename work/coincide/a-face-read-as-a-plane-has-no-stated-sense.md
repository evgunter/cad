---
id: a-face-read-as-a-plane-has-no-stated-sense
kind: issue
title: "A face reads as a plane" does not fix the plane's sense: angle reads the chart normal, gap and FaceFrame the outward normal
status: open
opened: 2026-10-10
priority: P0
cost: M
---


Found off-question by the FORK-VTX designers. D10's "A face reads as a plane" (FORK-S3P round 10) does not say which sense the plane has, and two readers of a planar face disagree today:

- `angle` reads the chart normal (`crates/editor-core/src/eval/measure.rs`, `Carrier::Plane.normal`; `fn angle`), on the rule that a chart direction is not silently sense-corrected;
- `gap` reads the outward normal (`Carrier::Plane.outward`; `fn gap`), and so does DM1a's `FaceFrame`.

The stage 3 spec's `Plane { face }` reads "its carrier's plane with its outward normal" (`docs/INTENT-STAGE3-SPEC.md` §1), so an oriented `Plane` pose picks the outward sense, while a measure reading the face directly keeps the chart normal for `angle`. Whether the face-as-plane projection should state its sense in D10, and whether `angle` should then read the outward normal, is open. Stage 3 A (`poses-are-variables`) is where the projection is built.

The pose half is settled as outward in INTENT stage 3 A: `Plane { face }` reads the face's outward normal (its material side), and the other sense is `Flip`. The measure's `angle` stays as it is; this row stays open for it.

## Read 2026-12-26 (nothing run)

Both readings still stand in `eval/measure.rs`: `angle` takes
`Carrier::Plane { normal, .. }`, and a gap of two faces is read off
`geom_brep::Posed::Plane { origin, outward }` (`posed`, then `face_gap`).

The difference is visible in the number: `angle` is
`atan2(|u x v|, u . v)`, which is unsigned but runs to a half turn, so
reversing one face's normal turns `a` into `pi - a`. Two faces whose chart
senses differ from their outward ones in just one of the two therefore read
the supplement of the angle between the outward normals. Only parallel or
square faces read a value that looks right either way (0 or pi, and a
quarter turn). `Carrier::Line` has no outward sense, so a change would touch
the plane arm alone.

## What an author meets (DEMOS, PR 11446, 2026-12-26)

Neither public text for the measure says which sense it reads:
`MeasurePrimitive::Angle` in `crates/editor-core/src/measure.rs` and
`MeasurePrimitive.angle` in `crates/pncad-py/pncad.pyi` both say only that
it is the angle between two referenced entities. An author who asks a face's
angle has the outward normal in mind. On a face whose chart normal points
into the material the answer is π less the one meant, so a claim of least
draft, `turn/4 - angle(tip, wall) >= 2 deg`, holds on a wall that is
undercut by 2° or more, and fails on one that is drafted. This is by reading
the code (`Carrier::Plane.normal` in `fn angle`), and no such face was
measured.

`demos/tour/src/heatsink.rs` made that claim, and cited this row at it. Its
fin is an extrude, on which the two senses agree. `Node::least_draft` with
`Node::releases` has since replaced it there (PR 12535), and neither asks a
face's angle: the first reads a lean either way, and the second says which
way is an undercut. Until `angle` reads the
outward normal, the two texts should say what it does read.

## Measured on a washer (TOPO, 2026-12-26)

At `122462aba6b`, eps 1e-9, through `pncad-py`: one washer (radii 1 and 2, 1 thick, volume 9.424778 either way). The angle between its two flat faces reads **0 degrees when it is revolved and 180 when it is extruded and bored**. Their outward normals are opposite both times. The revolve stores its lower face's chart normal pointing into the material.

Raised to P0: a live wrong answer on a normal part, and by the reading above a claim of least draft can pass on an undercut wall. The cure is already in the design's other readers: a face's sense is its outward normal.
