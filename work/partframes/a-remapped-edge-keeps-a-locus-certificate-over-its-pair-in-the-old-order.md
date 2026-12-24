---
id: a-remapped-edge-keeps-a-locus-certificate-over-its-pair-in-the-old-order
kind: issue
title: A remapped edge keeps a locus certificate over its pair in the old order, which no read of the edge reads again
status: closed
opened: 2026-12-06
closed: 2026-12-24
---


## Finding

`EdgeCurve::try_with_remapped_surfaces` (`crates/geom-brep/src/certify.rs`, near line 3789) carries the edge's locus certificate verbatim (`locus: self.locus.clone()`). The description's pair is re-sorted under the new keys there (`CurveSelector::try_remapped`, `SurfacePair::try_map`). A locus certificate's support holds its two surfaces in the order check 6 read them, and that order is part of the support: `LocusCertificate::reads` (`crates/geom-brep/src/locus_certificate.rs`) compares `[h1, h2]` with `[s1, s2]` in order, and its doc says so.

So where a remap swaps the order of an `Intersection`'s pair, the edge keeps a certificate that no later read accepts. Every re-certification at rest (`recertify_stated`, which hands `self.locus` in as kept) derives the limbs again, and the stored certificate stays as it was.

Measured by BOXFINISH's copy-out comparison (`topo::copy_out`, branch `boxfinish/body-scalar-map`): `corner_table`'s node 183, curves `26v17` and `31v19`. Each stores a locus over `[plane z = -1, plane y = 2.5]`, while its description's pair, sorted, reads `[plane y = 2.5, plane z = -1]`. A copy that derives the locus for the edge as it stands holds the other order. Across the dual corpus, 3590 per-edge locus differences of this kind and others (a locus kept from a certification before a move) separate a plain body from its own re-earned copy.

What to decide: drop the locus at a remap that reverses the pair (the next read derives it, as it does today), or carry it only where the order is kept.

## Closed (2026-12-24, tracker clean-up): merged into `a-moved-edge-derives-its-locus-certificate-again-at-every-finish`

Both rows are about a locus certificate whose stored support no later read accepts, after a move or after a remap, and one rule for carrying the support settles both. The remap and its measurement are carried there.
