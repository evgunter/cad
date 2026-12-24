---
id: an-extrudes-cap-carrier-is-minted-by-newell-not-by-its-frame
kind: issue
title: An extrude's cap carrier is minted by Newell's method, not as the frame's plane D10 describes
status: closed
opened: 2026-10-23
priority: P1
cost: M
closed: 2026-12-24
---

Found by the designer pair on MSOLVE's `a-plane-poses-foot-outgrows-the-coincidence-doors-budget` (record on `analysis/design-fork/msolve-plane-foot-sym-budget`), and filed by its implementer on PR 5624.

D10 `[coincidence.structural]` (`docs/DESIGN.md`) says an extrude's end cap "comes out as `plane(frame, direction, depth)` with no profile variable in it". The code does not do that.
- An extrude's cap carrier is minted by Newell's method over the cap's placed loop: `sweep::swept::cap_plane` (`crates/sweep/src/swept.rs`) calls `geom_brep::newell_plane(&ordered, place.linear.c0, band)` and keeps that plane's origin and normal.
- Its callers are in `crates/sweep/src/extrude.rs`: the cap at `cap_plane(…)` and the top plane `cap_plane(&far_loop, …)`. A wall plane there is `newell_plane(&corners, …)` too.

So in the `Sym` replay the cap's normal is a normalised Newell sum over the profile's vertices. That is a function of every profile variable, and its `x` and `y` are computed forms rather than literal zeros, even for a profile on its own xy. The coincidence door's replay then reads a document normal the tier cannot reduce (see `work/sym/a-plane-poses-normal-read-off-a-face-is-opaque-to-the-unit-relation-at-sym.md`).

**What it costs, measured** (PR 10004's lane, 2026-12-23). On a face turned by full-precision numbers, the Newell normal's `n·n − 1` doesn't fold to zero in the symbolic tier, whichever vertex the sum starts from: at ±1e-4 it reads ±3.7e-7. Its coefficients outgrow the tier's 256-bit cap (`rational::COEFF_BITS`); at 2048 bits every case folds. So over a box, any reading on a turned face that needs its normal to be a unit keeps an enclosure of zero. P1, since D10 promises what the code does not do.

**Done when** the cap carrier is the frame's plane at the extrude's depth, as D10 describes, or D10's sentence is corrected to what the code does. The latter would be a change to ratified text, so it goes to Ev.

## Closed (2026-12-24): done by PR 6972

`sweep::swept::cap_plane` is the station's frame, run back where the
normal is negated: nothing is fitted to the vertices, for the extrude,
the partial revolve, the loft and the path sweep alike, and
`newell_plane` has no caller left in `crates/sweep/src`. The row
`a_sweep_keeps_the_frame_it_is_handed::a_slab_over_a_depth_box_stores_exact_caps_and_walls`
holds it at `Sym<Interval>`. The cost quoted above was measured on
`topo`'s `prism_ops` test bodies, which still take their planes from
Newell's method, and on no extrude. What it says of a Newell normal
stays with `work/sym/a-plane-poses-normal-read-off-a-face-is-opaque-to-the-unit-relation-at-sym.md`.

### Re-measured on an extrude (PR 10334, `lathe/extrude-cap-is-the-frames-plane`)

The far cap is `cap_plane(ctx.top_place, …)`, `top_place` the frame
with its origin moved by the extrusion vector `w`: `plane(frame,
direction, depth)`, the frame's normal kept for a vector extrusion too.
A line wall is the frame turned onto its segment
(`extrude::side_surface`), not a Newell fit.

A scratch probe at the default ε (the kept row below holds at the
default ε, 1e-6 and 1e-12): a slab on a sketch plane turned about `x`
or `z` by 0.7 rad or by atan2(0.6, 0.8) (sine and cosine full-precision
`f64`), corner boxed ±1e-4.

- `Sym<Interval>`, eager: every cap's normal and `u_ref` reads
  `n·n − 1` within ±2e-15, `n·u` exactly 0. A Newell plane fitted to the
  same cap rim reads `n·n − 1` at ±8e-4: it stores the box.
- `Sym<f64>`, deferring session at 256 terms (the replay's setting): on
  every cap and wall, `n·n − 1`, `u·u − 1` and `n·u` decide Zero and
  `discharge_or_why` answers `Ok`.

Pinned by `a_sweep_keeps_the_frame_it_is_handed::a_turned_slabs_planes_keep_their_unit_relations_as_identities`
(new: the turned slab's caps exact over the ±1e-4 corner box, and the
unit relations discharging on every plane at the door's budget), beside
`a_slab_over_a_width_box_stores_its_fixed_faces_exact_and_holds_the_moving_walls`
and `a_slab_over_a_depth_box_stores_exact_caps_and_walls`.

Sweep (the shape: a sweep door's plane fitted to vertices it placed):
`grep newell crates/sweep/src` has no hit. Every `Surface::Plane` minted
in `crates/sweep/src` outside `blend/` is a frame: `swept::cap_plane`,
`extrude::side_surface`'s line wall, `revolve/surfaces.rs` `wall_surface`.
`blend/` (BAND's) was not read. `newell_plane`'s other non-test callers
(`topo` `held.rs`, `near_run_bodies/rows.rs`, `test_support_fixtures.rs`;
`mesh` `planar.rs`; `step-import` `recognize.rs`) fit points that no
sweep placed, and are out of this row. One stale doc sentence found,
filed on EMBEDWALK:
`work/embedwalk/clearance-window-doc-says-a-plane-u-ref-is-handed-to-newell.md`.
