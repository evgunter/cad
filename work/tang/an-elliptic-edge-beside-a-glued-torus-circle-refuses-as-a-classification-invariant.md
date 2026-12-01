---
id: an-elliptic-edge-beside-a-glued-torus-circle-refuses-as-a-classification-invariant
kind: issue
title: An elliptic edge passing within the band of a glued torus circle refuses ClassificationInvariant: an On run after Eq. 15.3 lumping, and a declared-Tangent germ with no closed-form locus
status: open
opened: 2026-12-01
priority: P3
cost: M
---


## What

Review 1 of PR 7987 asked whether a non-line edge beside a glued torus
circle can ship unrecorded. The no-crossings guard beside a torus reads
straight edges only (`boolean/ops.rs`, `fallback_section_pairs`). The
probe answered no: nothing ships. But two offsets refuse with a
kernel-fault class.

The probe: the torus `R = 2, r = 0.5` at `z = 0.5` on the plate
`[−3, 3]² × [−1, 0]`, the plate holed by a rod of radius 0.5 tilted 30°
about `y`. The hole's rim in the plate's top is an ellipse whose near
vertex stands `d` outside the touch circle, on the circle's tangent
there, so the edge passes the torus at about `d²/(2r)` without meeting
the circle. Every op, both orders, at rest, default ε:

| `d` | every op |
|---|---|
| 0 | `FallbackExtentUnsupported` (the hole's rulings within reach of the torus: the guard) |
| 1e-6, 1e-5 | `ClassificationInvariant`: "consecutive On entries after Eq. 15.3 lumping" with the torus first; "declared-Tangent germ without a closed-form locus" with the plate first |
| 1e-4 | `CurvedPierceEscalated { BoundaryMeeting }` |
| 1e-2 | `FallbackExtentUnsupported` (the guard) |

No body ships.

## Why it matters

`ClassificationInvariant` is a kernel fault's class, not a limit. The
second refusal is `boolean/insert.rs` `record_germ_dir`, which derives a
glued tangency's germ direction as a line, as
`a-ball-with-its-poles-on-a-coaxial-touch-circle-refuses` records. Here
the elliptic rim's vertex beside the circle reaches it. The first is a
sector run the lump reads `On` twice beside the circle.

## The work

Read the germ direction off the glued locus (`GluedPairs::tangent_locus`,
the circle's tangent at the vertex), and find why the sectors at the
ellipse's vertex lump to two `On` entries. The edge stands within the
band of the torus beside the circle, so the honest answer is the
strip's typed refusal (`CurvedPierceEscalated`, as at `d = 1e-4`).
