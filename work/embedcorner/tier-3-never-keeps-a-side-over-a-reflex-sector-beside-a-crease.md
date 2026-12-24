---
id: tier-3-never-keeps-a-side-over-a-reflex-sector-beside-a-crease
kind: issue
title: Tier 3 never keeps a side over a sector past half a turn beside a crease
status: open
opened: 2026-12-23
priority: P1
cost: M
---

## Finding

Found by PR 10175's two reviews. `crates/topo/src/tied_faces.rs` reads which
side two tangent faces stand on over the sector their corners share. A sector
past half a turn beside a shared crease, or of half a turn exactly between a
crease and its own direction turned round, never keeps one, whatever the body.
Both faces hold the crease, so their relative curvature is zero along it, and
along the opposite direction too, which such a sector holds inside. A Zero
inside a sector beside a crease keeps no side.

Such a pair is left `topo::NoSide::SideUndecided`, and the embedding question
refuses it at the vertex. No body that reaches it is known.

## Why P1

A pair with no side kept is refused by the embedding question once the
at-rest gate asks it (`work/embedgate/the-at-rest-gate-certifies-embedding.md`),
and until then nothing refuses it. Ev, on PR 10175 (2026-12-23), accepted that
silence as a transitional state "as long as actually fixing it is at least
P1".

## Repair shape

The side along the opposite direction from past second order, or a body's own
reason that the faces part there.
