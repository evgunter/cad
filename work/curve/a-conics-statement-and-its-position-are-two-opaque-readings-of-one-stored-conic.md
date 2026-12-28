---
id: a-conics-statement-and-its-position-are-two-opaque-readings-of-one-stored-conic
kind: issue
title: A conic's Statement (three-doors) and its Position (the polynomial) are two opaque readings of one stored conic, and pairing_gap is a comparison the three-doors text does not list
status: open
opened: 2026-12-14
priority: P2
cost: M
---


Filed by the CONIC orchestrator at PR 9157's merge (2026-12-14), from
that PR's review (its style lane's Q1, `work/conic/log.md` 2026-12-13
08:58Z).

## The site

Two opaque types now state one stored conic, each for its own readers:

- `geom` `curves/conic/locus.rs` `Statement` (PR 9157): the stored
  placement, an anchor's phase and the semi-axes. It is read only by the
  comparisons of that module: `same_locus`, `restates`, and the banded
  gap `Conic::pairing_gap`.
- `Position` (PR 9150, `conic/polynomial`): the conic's position as
  heights about the point it stores. It is read by the polynomial along
  a conic.

PR 7523's agreed texts name three doors by which code compares two
conics: the same content, the same locus in either sense, and one's
level along the other. `pairing_gap` is a fourth: a banded one-curve
gap the conic states bare, which each reader charges and decides. It
was built where `one_curve_gap` read two centres, and PR 9157's body
gives the argument for it.

`Conic::plane()` (PR 9157) hands out the stored point and stored axis.
It is a gated centre door (it is in `clippy.toml`'s disallowed methods,
and the census counts it). The opaque, heights-only plane it stands in
for is this row's.

## Owed

Once PR 9150 lands:
- say whether `Statement` and `Position` are one reading of the stored
  conic, and if so keep one;
- state `pairing_gap` in the three-doors text, or re-pose it as door
  two's banded case or door three's zero case (one of the PR 7523
  designers reads it as the level door's zero case);
- give `plane()`'s readers an opaque plane, so the gated door's census
  count falls.

P2: no wrong verdict follows. The two types are each sound for their
readers, and `plane()`'s point is exact for every holding.

