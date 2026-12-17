---
id: a-dual-pierces-a-spline-face-on-the-value-channel
kind: issue
title: For a dual to pierce a spline face, the pierce's lever goes on the value channel and PierceDatum, GermBend, RingPlan and HalfGerm's direction are retyped to T::Value
status: closed
opened: 2026-12-04
priority: P1
parent: the-value-view-audit-left-four-reader-chains-untraced
closed: 2026-12-13
pr: 9148
branch: scalar/a-dual-pierces-on-the-value-channel
---



Filed by PR 8165's fix pass, 2026-12-04, on its review's ruling: the
lane shape `vtxfac` reads a spline face's pierce normal through merges
as an **interim**, and this row schedules what replaces it.

## Where it stands

A pierce of a spline face reads its normal at a chart point the sweep
placed, an `f64` (a place: DL5.2). PR 8165 made that reading exist only
where the scalar holds a NURBS lane
(`face_normal::spline_pierce_normal` taking
`Option<impl geom_brep::NurbsLaneOf<T>>`, reading through
`NurbsLaneOf::chart_point_normal`), so at a dual no normal is built on
a frozen foot. A dual's pierce of a spline face therefore refuses, as
it did on main (main computed the normal, then refused at the lever:
`T::nurbs_lane()` is `None`).

That is a refusal where a dual could answer. Every reader of the normal
decides; none reads its tangent (the lists below). So the normal, and
what is built on it, belongs on the value channel
(`crates/geom-core/README.md` DL5.3), as `slit.rs` `spline_floor` and
`join.rs` `spline_held_normal` already are.

## What is owed

1. **The lever on the value channel.** `vtxfac.rs` `pierced_lever`
   reads a spline face's arm through the lane (`chart_arm`) and enters
   it `PierceLever::Within(T::from_computed(arm))` (`owed` on
   `from-computed-sites.tsv`). An arm is a bound to decide against: it
   is read on the chart's value view and held at `T::Value`.
2. **`PierceDatum`, `PierceRead`'s normal, `GermBend`, `RingPlan` and
   `HalfGerm { dir }` retyped to `T::Value`.** The sites, by the
   compiler, at `1feb055ad3` (a scratch retyping, errors read, edit
   reverted).

   The normal (`PierceDatum.normal`, `PierceRead.normal`, `n_pierced`),
   17 lines:
   `boolean/vtxfac.rs` 308 (`PierceDatum::side` → `pierce_side`), 357
   (`given_as` → `FaceDatum::of_face`), 840 (the read itself), 925
   (`build_sectors(Datum::Plane)`), 949 (`bisector_datum` →
   `wall_sense`), 961 (wall datum → `pierce_side`), 1087
   (`tangent_lump`), 1324 and 1327 (`pierce_apex_germ`,
   `pierce_germ_dir`), 1407 (`implicit_section_acceleration` →
   `GermBend::bend`, read by `tied_germ_turn` and `is_bounded`), 1595
   (`RingPlan.normal` → `ring_struts`, `germ_order`, `held_reads`);
   `boolean/mod.rs` 7595 (`cone_classes`, `Touched`);
   `boolean/recl.rs` 1418 (`Folded::of`), 1691 (`Cone::gathered`);
   `boolean/join.rs` 5780 and `boolean/slit.rs` 2534 (done in PR 8165);
   `face_normal.rs` 727 (done in PR 8165).

   `HalfGerm.dir`, 31 lines:
   `boolean/insert.rs` 2959 (producer); `boolean/vtxfac.rs` 3797
   (`half_germ`); `boolean/join.rs` 1049, 1050 (`rotational_sense`),
   1567 (`cone_apex_plane`'s `turned_toward`), 1655, 1656, 1661, 1662,
   1679, 1686, 1696, 1704, 1713, 1723, 1726, 1735, 1755, 1763, 1776,
   1777, 1780, 1781 (`Leave`, into `chord_join`'s `Departure` and
   `arc_leaving_as`; `bool_join_on_ruling`; `section.ray_along`), 2646,
   3757 (`bool_join_foot_heading`, `bool_join_facing`), 4414, 4436,
   4437, 4555, 4556, 4567 (`Turn::facing`, which stores directions and
   feeds `PartnerDistance`).

   Each ends in a decision. The compiler stops at the first layer, so
   the count grows as each is retyped (PR 8165's body counted 18 and 33
   sites; the lines above are the distinct ones its two error lists
   name).
3. **Then delete** `NurbsLaneOf::chart_point_normal` and
   `face_normal::spline_pierce_normal` (and `PierceNormalRefusal`): the
   pierce reads `spline_outward_normal_at`, the one door.

## Already done, and what it dropped

`join.rs` `germ_side` and `slit.rs` `walls_inside` decide at
`T::Value` since PR 8165, and they take the **analytic** arms' normals
there too (`without_tangent`): those normals are `T` arithmetic on the
point and carry a true tangent, which nothing reads today. A later
reader that wants a `T` from either gets none.

## Notes

- 2026-12-04: at a dual the interim answers
  `BooleanError::PierceLeverUnread { cause: NoLane }` for what is the
  **normal's** refusal: the kind names the lever stage. Not renamed in
  PR 8165 (matchers on the kind: `pncad-py`'s tags, `site.rs`
  `each_cited`, `offer_rows`' no-margin set, `mod.rs`'s grouping,
  `Display`). The refusal goes away with item 2; if it outlives it, it
  wants its own kind.
- 2026-12-04: the interim's early refusal precedes `build_sectors`, the
  cone-apex `CurvedBooleanUnsupported` and the lever at a dual, each of
  which main reached first.

## Measured at 3220734c9, 2026-12-13

The premise held: at a dual the pierce of a spline face refused
`PierceLeverUnread { cause: NoLane }` before `build_sectors`
(`vtxfac_spline_rows::at_a_dual_a_pierce_of_a_spline_face_holds_no_normal`
pinned it on the bump and the crease). A second producer of the same
refusal at a dual stood outside the row's list: `bound_side.rs`
`ChartLever`, the charge lever a bound's side of another sector's spline
face is read at (`sectors.rs` `charge_lever`), read its arm through
`T::nurbs_lane()` too.

## Closed, 2026-12-13 (PR 9148)

A dual pierces a spline face on the value channel. The pierce's lever is read there, and `PierceDatum`, `GermBend`, `RingPlan` and `HalfGerm`'s direction are typed `T::Value`. The single full review asked for nine fixes, all taken in the fix pass. Among them:

- An undecided nappe in `cone_apex_plane` turns its axis by the hull and escalates as a precision limit, as main did. The review's 36-case table is identical at base and head, and is now the enumeration row `cone_apex_plane_interval_rows`.
- The arm's entries are owed at every scalar.
- The dual rows compare what the base reads at germs and charges.

Two follow-ups are filed:

- `the-pierces-spline-lever-value-is-pinned-by-no-row` (P2);
- `four-spellings-of-an-aggregate-on-the-value-channel` (P3).
