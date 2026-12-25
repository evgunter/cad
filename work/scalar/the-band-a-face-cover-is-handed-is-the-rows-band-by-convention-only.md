---
id: the-band-a-face-cover-is-handed-is-the-rows-band-by-convention-only
kind: issue
title: The band a face cover is handed is the band its rows were certified on by convention only
status: open
opened: 2026-12-04
priority: P2
cost: M
---


## Finding

Read off the code; no failing case is known.

`crates/topo/src/cover.rs` `face_cover_in`'s torus arm widens the
face's chart window by `band.zero_width()` (`cover::RowAllowance::decided_within`),
on the argument that the boundary's stored rows were certified on that
band: check 4 (`geom-brep`'s `pcurve_cache.rs` `envelope_verdict`)
decided each row's envelope `Zero` against the band its mint was handed,
`Band::linear(tol)` (`topo/src/pcurves/mint.rs`, `pcurves/complete.rs`).
The allowance is a bound only where the band the cover is handed has a
zero width at least the mint's ε. A finer one (an angular band at a
lever above one metre, `Band::least()`, `Band::a_step_finer`) would
under-widen the window, and a window that is not a superset of the face
is a wrong prune.

Nothing in the types says so. `face_cover`, `face_cover_toward` and
`Body::face_cover` are public and take any `Band`; a harmonic row does
not store the band it was certified on (`RowSupport`: "A harmonic row
records none"); `Body` carries no tolerance.

**Swept at the unit that made the change** (merge base `7c1cfe55d8`):
every production call of the family (`face_cover`, `face_cover_toward`,
`Body::face_cover`, `face_ball_about`, `face_reach_from`,
`face_range_along`, `face_axial_range`, `cone_face_reach`,
`boxes::face_box`, `FaceBoxes::of`) is handed the run's
`Band::linear(tol)` unchanged, and each derived band constructed in
production code (`geom_core::solved`'s `bands`, `chart_region`'s
`in_band_premise`, `census::span_clear_as`, `point_touch::clearance`,
`section_cert`'s padded band, `held::zero_edge`, `validate::resolved_as`,
`pcurves/decision.rs` `joint_has_room`, `splitting/order.rs`
`exact_band`, the `Band::least()` and `Band::enclosure_sign()` reads,
`step-import`'s `file_band`) goes to a decision or a containment read
that reaches no cover. The sweep's list is in that unit's PR body. Part
of it rests on a name-resolved call graph and not on a hop-by-hop read.

**The doors, by what they sanction.** The ten named above are handed
the run's band at every production call, and the review of that unit
traced the same set in-tree and found no other. Three public doors
state that their band is NOT the run's: `clearance::embedded` ("`band`
is the question's own"), `Sweep::run` and `ClearanceLane::sweep`, which
carry it to `parted_in_depth` and so to a face's cover. For those the
hole is closed: the clearance engine hands its cover the envelope its
rows measured (`clearance::measured_allowance`, through
`cover::face_cover_within` and `census::depth_gap::face_read_within`),
which bounds the rows at any band, and
`the_depth_gaps_cover_holds_a_torus_face_whose_rows_sit_half_an_eps_off`
holds it. The ten remain open to a caller that hands them a finer band.

## What would close it

The run's ε has a type with one inhabitant, `geom_core::Tol`, and
`BandWidth::of_eps(tol)` is its width. A cover that took a `Tol` for
the allowance could not be handed a finer band. Cost: `face_cover` and
the nine doors above it take a `Tol` beside (or in place of) their
`Band`, about 70 production call sites across `topo`, `sweep` and
`editor-core`, and their rows. The alternative is a row that states the
width it was certified within, which is a change to what a row stores.

## Since `boxes/one-chart-window` (2026-12-23)

The premise now carries sphere and spindle faces too: `face_cover_in`'s
three windowed arms widen by the same `band_allowance`. The sphere arm
used to decide its reading at the band and rested on no stored row. The
list of doors is unchanged, and no new production call hands one a finer
band; the reach of the finding is wider, since every sphere face with a
window now rests on it.
