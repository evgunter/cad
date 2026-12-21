---
id: the-boolean-holds-another-cells-point-on-a-carrier-by-construction
kind: issue
title: Four Boolean sites hold a point on a carrier it was only read near, so the held check panics in debug where the re-read lands past the band's zero
status: open
opened: 2026-12-21
priority: P2
cost: E
refs: [9742, the-census-panics-where-a-confirmed-pairs-touch-reads-in-band-of-its-own-carrier]
---

Found by the sweep of `boxfinish/census-held-panic`, which cured the
census's instance (`census::in_overlap_closure`). Read from the code; no
case that panics is known. Measured at ε = 1e-9: 600 unions of a posed rod
or box with a brick whose floor stands within 1.7e-16 of `ε` from its cap,
either side, none panicked. Most refused at a coincidence, so the held
sites past that refusal were asked less often than 600 times.

`Held::constructed` says the point's offset from the carrier is its
construction's rounding, and `Held::check` panics in debug where an `f64`
offset reads in band. These sites hold a point whose offset is as large as
the zero band, because a reading of something else decided it:

- `boolean/reduce.rs` `vertex_on_face`, `on_plane: None`: a vertex of an
  edge `curve_face::cross` read lying in the plane (`Pose::Lies`), a
  bound on the conic, not on the stored vertex;
- `boolean/reduce.rs` `vertex_on_curved_face_at`, `on_carrier: None`: an
  end of an arc read lying on the carrier (`lying_on`'s `ends`);
- `boolean/fate.rs` `lies`: a vertex of the other operand, which touches
  the divided face;
- `boolean/fate.rs`, the ring-vertex ladder: a vertex of the face, on its
  carrier as closely as tier 3 reads one.

`Held::decided` has the same edge at `reduce`'s planar arm, which
`Held::check`'s own doc states: the margin decided by `geom::plane_offset`
and re-read by `implicit_residual` can land just past the zero.
`splitting/finish.rs` `one_run_vertices` (the margin decided against the
cut plane, re-read against a section face's) and
`boolean/factored_crossing.rs`'s end on the partner wall (the margin
decided on a levered offset) are to be read for the same.

**What closes it.** For each, the premise that is true: `Held::in_band`
where the offset is only bounded by the band, as `census::meets_at` and
`census::in_overlap_closure` state it; or a reason the offset is rounding
alone, at the call. A release build runs no check, so no outcome moves.
