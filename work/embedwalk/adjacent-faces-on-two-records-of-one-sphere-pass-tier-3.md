---
id: adjacent-faces-on-two-records-of-one-sphere-pass-tier-3
kind: issue
title: Tier 3 passes two adjacent faces on two records of one sphere, and the embedding walk spends the pair budget on them where the faces are thin
status: open
opened: 2026-12-22
priority: P3
cost: M
---

Found by a review of PR 9774 (`embedwalk/sphere-key`), 2026-12-22.

## Finding

A unit ball built as two lunes through `mvfs`, `mev` and `mef`, its second
face given `FaceSurface::New` with the first face's sphere, finishes: its
two faces wear two records of one sphere and share both meridians. Tier 3
has no check that refuses the pair. Its mergeable-face check (check 12 in
`validate`'s docs, `crates/topo/src/validate.rs:7151`) reads planar pairs
only.

DESIGN `[coincidence.door]` says two distinct records at rest are two
surfaces, so the walk's one-chart reading (`clearance::one_sphere`), which
asks for one record since PR 9774, is not asked of the pair, and the
ordinary arms have it alone. The review measured `clearance::embedded` on
the ball by the first lune's width, default ε:

| width | one record asked (PR 9774, run 51233711442) | values compared (before it, run 51233715390) |
|---|---|---|
| 1.6 | Embedded, 220 splits | not measured (Embedded, 0 splits, at 3 and at 1) |
| 0.1 | Embedded, 1,962 splits | Embedded, 0 splits |
| 0.01 | Embedded, 26,832 splits | Embedded, 0 splits |
| 1e-3 and below | `Budget(Pairs)` | Embedded, 0 splits |

The refusal is typed and nothing is certified wrongly. The cost is a
valid point set refused for how its records were minted.

## Why P3

No operation in the tree is known to leave two adjacent faces on two
records of one sphere: a boolean leaves a decided pair on one record, and
import joins them (`two-records-of-one-non-planar-surface-stay-two-at-import`).
Only a caller of the Euler operators does. A producer found to leave
the state raises this.

`split-and-chord-coincidences-leave-two-records` is not this: it is about
two producers of a second plane record, and no such pair survives to rest.

## Owed

Decide which it is: a finished body may not hold the pair, so tier 3
refuses it typed as it does two coplanar faces (or the finishing door
joins the records), or it may, and the refusal above is the walk's to
answer. A value comparison in the walk is not the fix
(`[coincidence.door]`, `[one-way.readings]`).
