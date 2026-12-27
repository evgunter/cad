---
id: value-discards-read-a-refusal-as-nothing-found
kind: issue
title: About two dozen arms read a refusal as nothing found (Ok(Zero) | Err(_) => None / false), outside the escalation-discards gate
status: open
priority: P2
cost: M
opened: 2026-11-03
---


Found by the dual review of PR 6454 (`onecopy/ladder-climb`), at the
blind spot its gate `scripts/gates/escalation-discards.sh` names. That
gate counts the arms a search moves on by (`Err(_) => continue | break |
{} | ()`). It does not count a **value discard**: an arm that returns a
refusal as "nothing found" (`Ok(Sign::Zero) | Err(_) => None`, `=> false`).
A caller that then reads `None` as "not this candidate" refuses, where
nothing else decides, with a cause that is not the reading that stopped it.
That is the `whole_body_side` defect in another spelling.

Each arm below needs one of two dispositions. Either it is a search's kept
reading (port the search to `geom_brep::ladder::climb`, `Rung::of_reading`
being the adapter for a `Result<Option<_>, Indeterminate>` reading), or its
caller is right to read the refusal as absence (a detector's posture, a UI
probe, a predicate whose `false` is a conservative answer). Say which, in
place. Then either register the shape in the gate, or extend the gate's
register with these dispositions.

Production hits at the time of filing (the gate's code view, `#[cfg(test)]`
items excluded):

- `crates/editor-core/src/mate/unobservable.rs` `pose_move` (line 155): `Ok(None) | Err(_) => false,`
- `crates/editor-core/src/stackup.rs` `stackup` (line 1869): `Ok((_, Chamber::LocalOnly)) | Err(_) => None,`
- `crates/geom-brep/src/certify.rs` `named_by_parallelism` (line 3566): `Ok(_) | Err(_) => None,`
- `crates/geom-brep/src/locus.rs` `plane_cylinder_locus` (line 347): `Ok((Sign::Zero, _)) | Err(_) => None,`
- `crates/geom-brep/src/locus.rs` `cylinders_locus` (line 411): `Ok(CylinderGap::External(_) | CylinderGap::Internal(_)) | Err(_) => None,`
- `crates/geom-brep/src/pair_section/gap.rs` `turn` (line 433): `Ok(Sign::Zero) | Err(_) => None,`
- `crates/geom-brep/src/pair_section/spline_implicit/sweep/critical.rs` `decide` (line 321): `Ok((Magnitude::Positive, _)) | Err(_) => None,`
- `crates/geom-brep/src/pcurve_cache.rs` `derive_class` (line 10053): `Ok(Sign::Zero) | Err(_) => None,`
- `crates/geom-brep/src/props/curved.rs` `sphere_region_cover` (line 4196): `Ok(Sign::Zero) | Err(_) => None,`
- `crates/profile/src/seg.rs` `arc_clear_of_carrier` (line 1769): `Ok(Sign::Zero) | Err(_) => false,`
- `crates/test-utils/src/fuzz.rs` `parse_env` (line 165): `Err(_) => None,`
- `crates/topo/src/boolean/carrier_touch.rs` `clusters` (line 280): `Ok(Some(Unlocalized)) | Err(_) => None,`
- `crates/topo/src/boolean/join.rs` `germ_side` (line 5775): `Ok(Sign::Zero) | Err(_) => None,`
- `crates/topo/src/boolean/mod.rs` `boundary_cuts` (line 8176): `Err(_) => None,`
- `crates/topo/src/boolean/plane_eq.rs` `senses` (line 214): `Ok(Sign::Zero) | Err(_) => None,`
- `crates/topo/src/solid_contain.rs` `ray_crossings` (line 4488): `Err(_) => false,`
- `crates/topo/src/chart_region.rs` `interior_witness` (line 2057): `Err(_) => false,`
- `crates/topo/src/link.rs` `off` (line 221): `Err(_) => None,`
- `crates/topo/src/link.rs` `at` (line 232): `Err(_) => None,`
- `crates/topo/src/splitting/rules.rs` `cone_axial_window` (line 846): `Err(_) => None,`
- `crates/topo/src/validate.rs` `census_finding` (line 6448): `Ok(SeamCover::Once | SeamCover::MixedSense) | Err(_) => None,`
- `crates/viewer/src/pane/properties.rs` `reading_notes` (line 1638): `Ok(props::Reading::One(_)) | Err(_) => None,`
- `crates/viewer/src/session/probe.rs` `probe_bounds` (line 129): `Err(_) => false,`
- `crates/viewer/src/sketch.rs` `tip_state_at` (line 2167): `Err(_) => None,`

## Added by PR 6606's review (`onecopy/refusal-standing`)

`boolean::join`'s seam germ reader, where `ladder::climb_agreeing` now
keeps what the old loop dropped, but the function boundary still reads
a refusal as nothing found:

- `crates/topo/src/boolean/join.rs` `seam_germ_side`:
  `Ok(Climb::Passed | Climb::Undecided(_)) => Ok(None)`. The ladder's
  ranked refusal (a region normal kept in band or at a limit) is
  dropped. `Ok(None)` leaves the loop to `loop_roles`, which refuses
  `SectionLoopUndecided { face }`, a refusal with no payload. So
  carrying it means giving that variant the kept reading: an error-type
  change, owed here rather than made in the port.
- `crates/topo/src/boolean/join.rs` `holding_face_normal`:
  `Ok(CurvedPlacement::Trim(_)) | Err(_) => return Ok(None)` (a
  placement refused in band reads as "no face holds the point") and the
  final `Err(_) => Ok(None)` (a holding face's normal refused in band
  reads as "no normal"). Both are value discards of the same kind: the
  chord then passes rather than being kept.

- `crates/topo/src/boolean/factored_crossing.rs`, the conic lane's
  `ConicPlaneMeet::Parallel` arm: `Ok(Sign::Zero) | Err(_) => return
  Ok(None)` on `bool_conic_face_plane_offset`, a decide folded into
  "no factored crossing" (named by `two-boolean-normal-readers-absorb-a-normals-refusal-as-no-normal`,
  added here by `onecopy/normal-refusals`).

**2026-12-23, `chart_region::interior_witness`, measured** (PR 10004, at
`f64`, ε = 1e-6). A trial point read in band is passed over by its
`Err(_) => false`, and a later point certifies the overlap. The first
one's escalation stays in the witness's frame, and the reader door records
it beside the answer, so the pair answers `PositiveArea` with one
escalation. One of the 12 ways of asking
`lane_rows::a_needle_hides_no_lap_of_some_member`'s member does so. Over a
box a leaf would not certify on it. A certificate does not rest on the
points before it, so the escalation is superseded by it.

## 2026-12-23 (SECTARMS): `pair_section::gap`

`turn` is gone. `Sweep::turn_in` reads a slope with no proved sign as no
turn found, and that loses no refusal: the cell stays open, is halved, and
escalates at the floor.

## Read 2026-12-26 (nothing run)

Some of the listed arms, by what the caller does with the `None` or `false`:

- **Right to discard:** `locus.rs` `plane_cylinder_locus` and `cylinders_locus`: `None` goes to `definite_over_in_band`, which then raises the first in-band reading, so no refusal is lost. `certify.rs` `named_by_parallelism`: it only names a refusal already made. `link.rs` `off` and `at`: the `Err` is `AtTheAxis` (no value there), not a band reading. `stackup.rs` `stackup`: the same `derivative` error is pushed to `blockers` a few lines on.
- **Refuses, but without its reading:** `props/curved.rs` `sphere_region_cover` turns a band reading into `SeamCover::Unresolved`, which `validate.rs` `census_finding` raises as `SeamRegionCoverUnresolved { face }`, with no margin.
- **Still a loss:** `join.rs` `germ_side` (`Ok(Sign::Zero) | Err(_) => None`). `seam_germ_side` maps that `None` to `Rung::Passes`, so a germ in band is not even kept, and `Climb::Undecided` is then dropped as recorded above. **Fixed 2026-12-27**: a chord in band is a kept rung (`material_beside`); the `Climb::Undecided` is still dropped.
- **Fixed or gone:** `join.rs` `holding_face_normal` now carries its refusal as `HoldingUnread`, and `seam_germ_side` ranks it. `census_finding` has no `Err` arm. `boolean/plane_eq.rs` is gone, and no `fn senses` or `fn cone_axial_window` is under `crates/topo/src`.
- The other listed arms were not read.
