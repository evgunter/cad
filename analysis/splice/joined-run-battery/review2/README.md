# The second review's probes for the narrow confirmation (PR 10816 at `741e7e6c0`)

Not built by the workspace. `rv3_bars.rs` and `rv4_plate.rs` go in
`crates/topo/src/boolean/` as modules of `reduce.rs`, `rv5_run.rs` there as a
module of `face_reading.rs`, `rv3_census.rs` in `crates/topo/src/census/` as a
module of `census.rs`. `CAD_TOLERANCE_EPS` is the `ε`.

- `rv5_run`: `on_the_run` asked directly, its root known, of quartics that leave
  their end's side and come back once, twice or three times, touch it, graze it
  or stay near it.
- `rv3_census` (`rv4_census` in it): edge-in-face records, false and true.
- `rv4_plate`: a thin bar that rests on one arm of a plate and passes under the
  other.
- `rv3_bars`: the bar families, as before.

Two rows in `planar_lane_rows.rs` on this branch are red at `741e7e6c0`: the dive
beside a side at ε 1e-6, 1e-9 and 1.37e-12, the bar under a plate's arm at 1e-9
and 1.37e-12. Main `7f737785e` is green on both, but at 1.37e-12 it refuses the
bar under the arm in band.

`rv6_skirt.rs` (a module of `census.rs` too): the overlap pass's pieces, and with
`RV_TILT` an edge on the plane over a run alone, against plane geometry. `RV_NEAR`
passes the corner within 3ε.

`rv7_dive.rs` (a module of `census.rs`, run at `e3768aff4`): `rv7_dive` holds the
confirmation of an edge that leaves the plane to plane geometry, at every scale
up to the face's; `rv7_sweep` moves the depth at which a side is passed, or the
edge ends, over the deciding place. It takes `state_as_cubics_of` of
`rv3_bars.rs` through a `rv7_cubics` in `boolean`.
