---
id: an-edge-blend-stores-each-band-fact-twice
kind: issue
title: A minted EdgeBlend stores each band fact twice: once as its surface and trims, once in the record it was minted from
status: open
opened: 2026-12-01
priority: P3
cost: E
---


Filed by GERM's S2 lane (`germ/sizes-s2`), from the S2 review (R1).

## Measured

`sweep::blend::arms::EdgeBlend` (`arms.rs`, the struct) holds its
`surface`, `trim_a` and `trim_b`, and beside them the `record:
ArmRecord<T>` they were minted from (`Regulated::mint`). The record is
kept so a reader of numbers (`arms::Banded`, `chain::Link::trim_record`,
`BallSection::of`) reads the same values on either side of the battery.
That puts every band fact in two places, and a writer that edits one
copy leaves the other stale: the in-crate row
`surgery::tests::trim_selection_is_by_support_kind` swapped `trim_a` and
`trim_b` and left the record unswapped, until S2's fix pass swapped both.
No production path writes an `EdgeBlend` after the mint.

## What a fix has to supply

One copy: the entity readers reading through the record (a minted view
over it), or the number readers reading the minted entity, or the
fields private, with the mint as their only writer.

## Evidence from the spine token (BOXFINISH `boxfinish/spine-token`, PR 8474)

Before the mint, a torus band now has one holder of its spine and tube:
`sweep::blend::arms::Regulated` holds predicate 3's `SpineRegular` in
their place, and `Regulated::mint` makes the ring from it. The mint then
rebuilds the `ArmRecord` it stores in `EdgeBlend::record`, reading the
spine and tube back off the token, so after the mint the torus's radii
are again held twice: the ring (`Surface::Torus`) and the record. The
unit did not widen to this row's fix; it is the same two-copy shape, one
stage later.

A cylinder band has the same shape since `boxfinish/spine-mint`: a
regulated cylinder holds its radius as predicate 3 decided it
(`geom::Radius`), and after the mint that radius is held by
`Surface::Cylinder` and again by the record.
