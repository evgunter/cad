---
id: an-elliptic-edge-beside-a-glued-torus-circle-refuses-as-a-classification-invariant
kind: issue
title: An elliptic edge passing within the band of a glued torus circle refuses ClassificationInvariant: an On run after Eq. 15.3 lumping, and a declared-Tangent germ with no closed-form locus
status: closed
opened: 2026-12-01
priority: P3
cost: M
closed: 2026-12-01
pr: 7987
branch: tang/circle-locus-arm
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

## 2026-12-01 — a regression, fixed in the PR that made it (delta check on PR 7987)

TANG's delta check measured this as a regression, not a P3. Main
answers these poses typed (`CurvedPierceEscalated { ArcTorusRoots }`),
and the branch turned them into a kernel fault (`refusal()` reads
`Aborts`). The checker's poses also showed two more problems: a
minor-vertex pose at `d = 0` whose union escalated its census while
∩ and ∖ shipped, and a build at `d = 1e-2` that nothing had checked.

**The cause.** The no-crossings guard sat at the section passes, but
the fault is earlier. The glue's one-sided cover vouches for every edge
of the plate's top face, so the curved lane's covered-arc rung read the
in-band ellipse as no crossing, and classification then met it.

**The fix.** The glue door (`boolean/glue.rs`, `decided_glue`) glues no
coaxial circle where a torus face of the pair has an edge of the other
operand that is not a circle within reach. The reading is the one the
guard made for lines, read for every edge but a circle. Such a pair is
met as main meets it. `boolean/insert.rs` `record_germ_dir` now refuses
a germ on a glued circle `TangencyUnsupported` (typed), where it raised
`ClassificationInvariant`.

**Pinned.** Three rows in `crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`
(`beside_the_circle`):
- the plate's elliptic hole at its major vertex and at its minor vertex;
- the ball's bore under a 15° tilted top, its elliptic rim `d` above the
  equator.

Each runs `d ∈ {0, 1e-6, 1e-5, 1e-4, 1e-2}`, every op, both orders. Every
refusal reads `Ok(Refusal)`. Every build is at its closed form, tier 3
and 3′ valid on its records, its union's records across the two solids.
The rows pass at ε default, 1e-6 and 1e-12.

Measured at the default ε:

| pose | 0 | 1e-6, 1e-5 | 1e-4 | 1e-2 |
|---|---|---|---|---|
| major vertex | `CurvedPierceEscalated` | `CurvedPierceEscalated` | `Escalated { VertexOnCurvedFace }` | builds: ∪ two solids, 2 records; ∩ empty; ∖ operand |
| minor vertex | `CurvedPierceEscalated` | `CurvedPierceEscalated` | `CurvedPierceEscalated` | `CurvedBooleanUnsupported { Torus }` (main's) |
| ball's equator | builds, 4 records (a `VertexFace` at the bore seam's top) | builds, 4 records | `Escalated` | builds, 4 records (an `EdgeFace`) |

What is left of the first finding, why the sectors lump to two `On`
entries, no longer has a pose that reaches it. Taking a germ's direction
off a glued circle stays with
`a-ball-with-its-poles-on-a-coaxial-touch-circle-refuses`.
