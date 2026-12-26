---
id: a-moved-edge-derives-its-locus-certificate-again-at-every-finish
kind: issue
title: "A moved or remapped edge's locus certificate keeps a support no later read accepts, so every finish derives its limbs again"
status: open
opened: 2026-11-24
priority: P2
cost: M
---


Found by the gather-carries lane (2026-11-24), measuring what check 2's
"locus certificate read where its support is unchanged" compares.

A move drops an edge's locus certificate:
`geom_brep::EdgeCurve::carried` (`crates/geom-brep/src/certify.rs`),
`topo::transform::map_isometry`'s one caller, builds the image with
`locus: None`. So every later certification of a moved edge
(`policy_lane::certifying_reattach` at a finish's check 2, and
`certify_stated` at a door that keeps the edge) derives C2's limbs 2-3
again over the image, at every scalar. DESIGN `[one-way.places]`' at-rest
row says an edge's certificate is "carried by every door that keeps its
support"; a move keeps it up to an isometry, and the certificate's own
`reads` compares by value (`LocusCertificate::reads`), which a moved
support never matches even if it were kept, because it holds the
pre-image's carrier and surfaces.

The gather no longer meets this (PR on `boxfinish/gather-carries`: a
gather of finished members carries their verdicts and re-certifies no
edge). It remains wherever a door re-certifies a moved operand's edges:
a Boolean over a placed operand (`topo::nary_placed`,
`topo::boolean_placed`) finishes its result, whose check 2 derives limbs
2-3 again on every edge it kept from the moved operand. At `Sym` that is
the derivation the tier records anyway (`Sym::same_value` is false); at
`f64` and `Interval` it is repeated work, and at `Interval` over a boxed
motion it is two enclosures of one curve compared. Not measured: how
much of a finish's check 2 time it is. A carry would move the
certificate's support with the map, or key the read on "the same support
up to this isometry" rather than on values. (gather-carries lane)

## Merged from a-remapped-edge-keeps-a-locus-certificate-over-its-pair-in-the-old-order

### Finding

`EdgeCurve::try_with_remapped_surfaces` (`crates/geom-brep/src/certify.rs`, near line 3789) carries the edge's locus certificate verbatim (`locus: self.locus.clone()`). The description's pair is re-sorted under the new keys there (`CurveSelector::try_remapped`, `SurfacePair::try_map`). A locus certificate's support holds its two surfaces in the order check 6 read them, and that order is part of the support: `LocusCertificate::reads` (`crates/geom-brep/src/locus_certificate.rs`) compares `[h1, h2]` with `[s1, s2]` in order, and its doc says so.

So where a remap swaps the order of an `Intersection`'s pair, the edge keeps a certificate that no later read accepts. Every re-certification at rest (`recertify_stated`, which hands `self.locus` in as kept) derives the limbs again, and the stored certificate stays as it was.

Measured by BOXFINISH's copy-out comparison (`topo::copy_out`, branch `boxfinish/body-scalar-map`): `corner_table`'s node 183, curves `26v17` and `31v19`. Each stores a locus over `[plane z = -1, plane y = 2.5]`, while its description's pair, sorted, reads `[plane y = 2.5, plane z = -1]`. A copy that derives the locus for the edge as it stands holds the other order. Across the dual corpus, 3590 per-edge locus differences of this kind and others (a locus kept from a certification before a move) separate a plain body from its own re-earned copy.

What to decide: drop the locus at a remap that reverses the pair (the next read derives it, as it does today), or carry it only where the order is kept.

`EdgeCurve::carried` clones the certificate now, locus included, rather than writing `locus: None` (2026-12-24). The locus still holds the support it was derived over, so a moved edge's next read derives it again, as this row says.

## Read 2026-12-26 (nothing run)


The merged finding (a remap that reverses the pair keeps a certificate no read
accepts) no longer holds. `LocusCertificate::reads` is gone;
`LocusCertificate::covers` (`crates/geom-brep/src/locus_certificate.rs`) takes
the two surfaces "in either order", and `EdgeCurve::recertify`'s doc says check
6 reads the kept locus where it covers the edge. So
`EdgeCurve::try_with_remapped_surfaces`, which clones the certificate, keeps one
that is still read, and "What to decide" there has nothing left to decide.
The first finding stands: `EdgeCurve::carried` clones the certificate over the
mapped carrier, and `covers` compares carrier and surfaces by value, so a moved
edge's certificate still does not cover it. What is left is the move alone.
