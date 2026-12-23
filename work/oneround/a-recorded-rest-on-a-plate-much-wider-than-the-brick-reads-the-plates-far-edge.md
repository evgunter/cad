---
id: a-recorded-rest-on-a-plate-much-wider-than-the-brick-reads-the-plates-far-edge
kind: issue
title: a recorded rest on a plate much wider than what stands on it is read over the whole plate, and refused off its far edge
status: open
opened: 2026-12-23
priority: P2
---


Found while building the face-pair door's fix pass (U1b, PR 9767,
rule A8), measured only. It belongs on LEVER's slate. LEVER has no
program folder on this branch's base yet, so it is filed here, and it
moves with the other items when `work/lever/` lands.

## What

A recorded rest claims the area where its two faces touch. The readers
of a recorded rest read the whole of each face:
- `rest_pair_verdict` (`crates/topo/src/boolean/contact_verify.rs:98`),
  the `Rest` contact door, through `carrier_pair_decided`;
- the census's `one_carrier` (`crates/topo/src/census.rs:2470`), through
  `carrier_pair_relation`.

So a plate much wider than what stands on it can be decided two
carriers off its own far edge, when over the contact the two faces are
one plane within the zero band. The census's planar pair arm asks the
narrower question since A8 (`carrier_pair_faces_parted`: two carriers
answer for the shared area only where each face holds a point past the
band). These two readers do not ask it.

## The print

A unit brick (`[-½, ½]² × [0, 1]`) on a plate `[-50, 50]² × [-1, 0]`,
turned 5e-10 about the y axis through the brick's centre. Over the
brick the stand-off is below the zero band (at most 2.5e-10); at the
plate's far edge it is past the band. Witness band, 1e-9.

| reading | main (`b0a400f7a6`) | branch (U1b fix pass) |
|---|---|---|
| `carrier_pair_decided` | `Two` (Distinct) | `Two` (Distinct) |
| `rest_pair_verdict` | `Ruled { TwoCarriers, by: Positive, margin 3.54e-8 }` | `Ruled { TwoCarriers, by: Positive, margin 2.5e-8 }` |
| `one_carrier` | `Distinct` | `Distinct` |
| whole census | 9 findings: `VertexOnFace` ×4, `EdgeFaceOverlap` ×4, the solids' `MayOverlap` | the same 9 |

Main and the branch refuse the same recorded rest. (The margins differ
because the two doors quote a different first point past the band.)
The case is old, and a plate a hundred times wider than its brick and
turned below the zero band is unlikely to be drawn, so P2.

## Done when

Each of the two readers asks about the area the faces share, as the
planar pair arm does, or a row records why it should not. A row holds
this body as a recorded rest.
