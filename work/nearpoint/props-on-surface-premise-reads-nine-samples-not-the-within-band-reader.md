---
id: props-on-surface-premise-reads-nine-samples-not-the-within-band-reader
kind: issue
title: props' boundary-on-surface premise (props_carrier_on_surface) reads a carrier on its face at nine samples, not through the within-band reader
status: open
opened: 2026-11-30
---

Filed by SPLICE's `the-curve-face-poses-lies-and-c2-limb-2-certify-one-claim-twice` from its sweep for the shape "a carrier read within the band of an analytic surface" (2026-11-30). Not measured: no fixture was run against it.

## Finding

`crates/geom-brep/src/props/curved.rs`, the `Self::distance` fold before `require_zero("props_carrier_on_surface", …, Premise::OnSurface)`, accepts a boundary edge as lying on its face where nine points of the span (`t0` and eight steps) read in the zero band. That is the claim the within-band reader answers (`crates/geom-brep/src/within_band.rs`, C5 and C2's limbs 1 and 2), read at samples: a carrier off its surface between samples passes the premise, and a carrier within the band whose samples read in the gap escalates where the reader would answer. `cylinder_boundary`'s line arm (`props_meridian_on_surface`, `segment_off_cylinder`) reads a segment's sag in closed form and is not this.

## What would close it

The premise reads the reader (`ScalarLanes::within_band` at a deciding scalar, or `within_band::read` at a certifying one), its *off* a refusal, its gap an escalation, and its kernel limit the premise's own refusal; or the premise is argued to need only the samples (an edge reaching props is certified by C2 already) and says so where it reads them.
