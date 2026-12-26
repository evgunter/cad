---
id: a-pocket-beside-a-spline-walls-point-touch-leaves-the-census-undecidable
kind: issue
title: A slab with a pocket a few centimetres from a barrel's touch unions right, and the census of the result is undecidable
status: open
opened: 2026-12-26
---


Found by the review of PR 10998, at ε = 1e-9. The barrel of
`crates/sweep/tests/a_barrel_standing_on_a_slanted_plane.rs` stands on a slab
with a pocket in its near face, 5 cm from the touch. The union is right: two
solids, one record, volume 82.13038. `validate_pseudomanifold` over its record
then answers `CensusUndecidable`, for the barrel's wall against a face of the
pocket.

It is not that PR's: with the pocket over the touch, so that there is none,
main answers the same. The wall's cover with its net cut finer clears the plain
slab and not the pocket's faces, which stand inside that cover.
