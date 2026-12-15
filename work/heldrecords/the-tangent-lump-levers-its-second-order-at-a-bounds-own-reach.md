---
id: the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach
kind: issue
title: The tangent lump levers its second order at a bound's own reach, not where both faces are
status: open
opened: 2026-12-15
---

Found in the delta review of PR 9314 (style item S5), which capped the
at-rest tangent table's second-order arms at the reach of the region both
faces occupy, read from the locus (`geom_brep::cover_reach_about`, capped
by the meet's box in axes aimed along the locus,
`crates/geom-brep/src/extent.rs:626`).

`sectors::tangent_lump` (`crates/topo/src/boolean/sectors.rs:1041`)
reads a declared-`Tangent` sector pair's side at second order through
`tangent_relative_side` (`crates/topo/src/boolean/sectors.rs:1303`)
along each of the sector's two `bounds`, "levered at that bound's own
reach" (its doc, `sectors.rs:1012`). A bound is an edge of the sector's
own face. Nothing caps its reach at where the other face is. A second
order levered at it is permissive from above: a longer arm reads a
sagitta definite sooner, so a bound that runs past the other face can
decide a side whose departure, over the region both faces hold, is
inside the band. The honest answer there is the sliver escalation (F6).
This is the class MAJOR-1 named for the table's `across` arm.

The callers are `recl.rs:1763`, `recl.rs:2135` and `vtxfac.rs:1138`.

By contrast, the injective second-order arm
(`crates/topo/src/injective.rs:1796`, levered at `extent_of`,
`injective.rs:18472`) takes the lesser of the two faces' runs from the
shared edge. That is the shared reach, so it is not in this class.

Not measured: no witness has been built where a bound outruns the other
face and reads a definite side the shared region holds in band. A first
step is to build one: a sector pair whose bound is far longer than the
other face's extent across it, at a relative curvature whose sagitta at
the shared reach is inside the band. Then pin which way it reads.

## NOTE (PR 9314, 2026-12-15)

PR 9314 builds the reading this row's fix should lever at:
`geom_brep::shared_run`, how far two faces both run off a shared locus,
decided as a margin (`crates/topo/README.md`, tier 3′, as `[ev]` PR 9384
states it). The injective second-order arm (`injective::extent_of`) moves
to the same reading on its own row, if one is filed. Neither moves in
PR 9314.
