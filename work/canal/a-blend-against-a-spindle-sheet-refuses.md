---
id: a-blend-against-a-spindle-sheet-refuses
kind: issue
title: A blend against a torus whose circle crosses the axis (a horn or a spindle) refuses, though its closed form is the ring torus's
status: open
opened: 2026-12-24
---

Found while the coaxial arms were built
(`a-blend-whose-closed-form-is-coaxial-and-unbuilt-refuses`).

An arc whose centre stands nearer the axis than its own radius, turned
about that axis, is one sheet of a spindle or horn torus
(`geom::Surface::Spindle`). Its section by the half-plane is a circle, as
the ring torus's is, so the ball's path and the chamfer's two feet are the
same closed forms. A crowned shoulder on a turned post makes one.

Both verbs refuse it on kind. `Meridian::trace`
(`crates/sweep/src/blend/arms.rs`) has no row for it. Adding one is not
enough: `geom_brep::min_radius_of_curvature_toward`
(`crates/geom-brep/src/implicit.rs`) answers zero on both of a sheet's
sides, a bound taken at its points on the axis, so predicate 1 then
refuses every fillet as `RadiusHeadroom` and tells the caller to use a
smaller radius, which never helps. `reach.rs`'s strip levels have no
sheet either.

The twin on the band's side is
`work/band/a-blend-whose-spine-is-inside-its-ball-could-mint-a-spindle-sheet.md`.

## Done when

A rim between a spindle sheet and a coaxial support fillets and chamfers
where the band clears the sheet's points on the axis. The refusal is held
today by `crates/sweep/tests/coaxial_blends.rs`
(`a_spindle_sheets_rims_refuse_on_kind`), on
`test_support::crowned_post`.
