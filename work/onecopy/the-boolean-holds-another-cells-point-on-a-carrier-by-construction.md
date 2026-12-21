---
id: the-boolean-holds-another-cells-point-on-a-carrier-by-construction
kind: issue
title: Eight Boolean and split sites hold a point on a carrier it was only read near, so the held check panics where the re-read lands past the band's zero
status: open
opened: 2026-12-21
priority: P2
cost: E
refs: [9742, the-census-panics-where-a-confirmed-pairs-touch-reads-in-band-of-its-own-carrier]
---

Found by the sweep of `boxfinish/census-held-panic`, which cured the
census's instance (`census::in_overlap_closure`). Eight sites, read from the code; no
case that panics is known. Measured at ε = 1e-9: 600 unions of a posed rod
or box with a brick whose floor stands within 1.7e-16 of `ε` from its cap,
either side, none panicked. Most refused at a coincidence, so the held
sites past that refusal were asked less often than 600 times.

`Held::constructed` says the point's offset from the carrier is its
construction's rounding, and `Held::check` panics where an `f64` offset
reads in band (the release profile too: root `Cargo.toml` sets
`debug-assertions = true`). Five sites hold a point whose offset is as large as
the zero band, because a reading of something else decided it:

- `boolean/reduce.rs` `vertex_on_face`, `on_plane: None`: a vertex of an
  edge `curve_face::cross` read lying in the plane (`Pose::Lies`), a
  bound on the conic, not on the stored vertex;
- `boolean/reduce.rs` `vertex_on_curved_face_at`, `on_carrier: None`: an
  end of an arc read lying on the carrier (`lying_on`'s `ends`);
- `boolean/fate.rs` `lies`: a vertex of the other operand, which touches
  the divided face;
- `boolean/fate.rs`, the ring-vertex ladder: a vertex of the face, on its
  carrier as closely as tier 3 reads one;
- `chord_join.rs` `strut_in_run`: the strut ring's stored vertex
  (`ring_representative`), held on the face it is re-homed against.

`Held::decided` has the same edge at three. `reduce`'s planar arm, which
`Held::check`'s own doc states it: the margin decided by `geom::plane_offset`
and re-read by `implicit_residual` can land just past the zero.
`splitting/finish.rs` `one_run_vertices` (the margin decided against the
cut plane, re-read against a section face's) and
`boolean/factored_crossing.rs`'s end on the partner wall (the margin
decided on a levered offset) are to be read for the same.

**What closes it.** For each, the premise that is true: `Held::in_band`
where a reading decided the point near the carrier, as `census::placed`
states it; `placement_unheld` where that reading may itself be in band, as
`census::in_overlap_closure` places its touch; or a reason the offset is
rounding alone, at the call. The panic is the only outcome that moves.

**Beside it.** `census::placement` and `contain::placement_unheld` are
near-copies: each dispatches a plane to its containment door and a curved
face to its region, with nothing said of the carrier.
