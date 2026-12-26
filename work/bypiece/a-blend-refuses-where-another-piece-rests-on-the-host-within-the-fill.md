---
id: a-blend-refuses-where-another-piece-rests-on-the-host-within-the-fill
kind: issue
title: A blend refuses where another piece of the assembly rests on the blended one within the fill
status: open
opened: 2026-12-25
priority: P1
cost: H
---


## Finding

An operation acts on an assembly piece by piece, and what its added material
does to another piece refuses nothing (`docs/DESIGN.md` `[topology.tiers]`,
`[operations.operators]`). A blend holds that where the other piece stands off
the blended one, and not where the two were already in contact within the
fill: `fillet(p ⊔ q)` refuses, and `fillet(p) ⊔ q` builds and says the
overlap.

- The two are recorded touching over a face, an edge or a point that lies in
  the material the band adds. The fill covers that part of the support, so the
  carry of the record finds the touch no longer standing, or cannot read it:
  `BlendError::Carry` with `Stale` or `Unread`.
- Where the carry passes, the gate finds the two in each other at that contact:
  `BlendError::NotFinished` with a `TouchInterference`.

The record's contact is now part of the overlap that the fill makes. The
overlap answers for it, as an old overlap answers for a wall cut inside it.

Found by both reviews of PR 11151, on its branch and before it. The probes are
on `bypiece/review-11151-kx7q` (`crates/editor-core/review-11151/probes.rs`)
and `bypiece/review-11151-295fb1c4`
(`crates/editor-core/tests/review_11151_probes.rs`).

## Owed

The blend builds, the record that the fill swallows is retired with the overlap
as its cause, and the part of the contact outside the fill keeps its record. The
carry and the records are HELDRECORDS's and the gate is EMBEDGATE's, so the row
is worked with them. A row with a block standing on the floor of the L in the
fill, one whose foot is half in it, and one that only meets the fill's edge.
