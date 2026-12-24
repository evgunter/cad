---
id: the-boolean-holds-another-cells-point-on-a-carrier-by-construction
kind: issue
title: Eight Boolean and split sites hold a point on a carrier it was only read near, so the held check panics where the re-read lands past the band's zero
status: closed
opened: 2026-12-21
priority: P1
cost: E
refs: [9742, 9982, the-census-panics-where-a-confirmed-pairs-touch-reads-in-band-of-its-own-carrier, a-point-held-on-a-carrier-is-placed-without-reading-its-offset]
closed: 2026-12-24
pr: 10354
branch: onecopy/held-points
---

Found by the sweep of `boxfinish/census-held-panic`, which cured the
census's instance (`census::in_overlap_closure`). Eight sites, read from the
code.

**The first of them panics on main** (`ab88b5d90f`, measured by PR 9982's
review). `topo::union` of a cylinder cut obliquely (radius 1, the cut turned
0.02 about `x`) with a block turned as the cut is, its lower face 1e-9 over
the cut's, at ε = 1e-9: `vertex_on_face` (`boolean/reduce.rs`) reads the held
point 1.0000002e-9 off its face's plane, in the band, and panics. Seven of
the review's 2,880 such unions panic, over an ellipse's edge, with margins
from 1.0000000000072e-9 to 1.0000006564e-9. The rows are
`crates/sweep/tests/review_9982_union_held_panic.rs` at
`39a9db0c9f3a3e19989660e0b2e224db6d7644c2` (branch
`review/whole-conic-cover-1`), which apply to main as they stand:
`RUST_MIN_STACK=8388608 cargo test -p sweep --test all review_9982 -- --ignored`.
The panics hang on last bits, so keep the fixture's spellings.

An earlier search met none: 600 unions of a posed rod or box with a brick
whose floor stands within 1.7e-16 of `ε` from its cap, either side. Most
refused at a coincidence, so the held sites past that refusal were asked less
often than 600 times.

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

## Closed

Every `Held::constructed` and `Held::decided` outside a test was read. The
list was longer than eight, and one of the eight was already true.

- **`Held::in_band` now**: the five `constructed` sites above
  (`vertex_on_face`'s takes a spline edge lying in the plane too); the factored
  crossing's end on a bisector plane, at both its doors (the node landing and
  `vertex_on_curved_face_at`); `reduce`'s `landing`, with the factored
  crossing on a plane, which held a root of the curve as constructed on the
  face.
- **Decided now, with no premise**: `one_run_vertices`. A merge picks the key
  it keeps and the plane it keeps apart, so either arm could hold a vertex
  against a plane it was never read on, and `topo::split` panicked at both.
  `contain::placement_region_first` reads the face's region, then the offset
  from its plane for a vertex the region holds. In band refuses typed.
- **Unchanged, the margin being the residual the check re-reads**: `reduce`'s
  planar `decided` arm. `implicit_residual` of a plane has been
  `geom::plane_offset` since `4762608626a`, so the row's "just past the zero"
  cannot arise, and `Held::check`'s doc no longer says that it can. Also
  `vtxfac`'s two arms and the curved `decided` arm.
- **Unchanged, rounding alone**: the feet of `stretch_reading::run_side` and
  `face_reading::ball_off_face`, and `cell_region::place`'s station.

Rows, each red by the held panic under its site's old premise:
`a_block_an_epsilon_over_an_oblique_cut_refuses_the_union` and
`a_spline_seams_end_in_band_of_the_face_it_lies_in_refuses_typed`
(`vertex_on_face`, a conic and a spline),
`a_pair_equal_to_within_the_band_escalates_on_the_partner_wall` (`landing`,
the factored crossing's end, `lying_in_bisector`),
`a_sector_with_its_corner_off_the_rim_refuses_a_half_ball_off_it_the_other_way`
(a covered arc's ends),
`a_point_a_hair_past_the_band_off_a_divided_face_is_placed` (`lies`, `rehome`),
`a_strut_a_hair_past_the_band_off_its_carrier_is_read`, and for
`one_run_vertices` the two of
`crates/sweep/tests/a_split_corner_off_a_merged_faces_plane.rs`.
`a_planes_offset_is_read_only_of_a_point_its_region_holds` pins the door.

`census::placement` is gone. `placed` asks `contain::placement_on_carrier`
and `in_overlap_closure` asks `contain::placement_unheld`.

What is left, deciding every held point and not only trusting it, is
`a-point-held-on-a-carrier-is-placed-without-reading-its-offset`.
