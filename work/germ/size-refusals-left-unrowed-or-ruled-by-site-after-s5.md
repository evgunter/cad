---
id: size-refusals-left-unrowed-or-ruled-by-site-after-s5
kind: issue
title: After S5: the region door's FamilyRefusal::Size arm is unrowed, plane x torus overflow still escalates at pt_axis_normal, and NaN is classed by site rather than by one rule
status: open
opened: 2026-12-03
priority: P3
cost: M
---


Filed by GERM's `[sizes]` S5 lane (`germ/sizes-s5`, PR 8072), from the
second review's notes.

## Measured

1. **The region door's `FamilyRefusal::Size` arm is unrowed.**
   `topo::region::built` (`crates/topo/src/region.rs:522`) folds
   `PointCircle`, `NoFrame` and `Size` into one `RayFault::Unread`
   (`:530`–`:534`). `Size` is reachable through a spindle sheet's
   parallel: decided negative past the sheet's apex, or past the range
   (`geom-brep` `on_surface::tests::a_sheets_parallel_at_its_apex_is_its_point`
   and `::each_doors_circle_past_the_range_refuses_at_its_size` reach it
   at the door). No row reaches it through the region door, and since
   it shares `Unread` with `PointCircle`, a mutant that swaps the two
   arms there survives.
2. **Plane × torus overflow still escalates.** An axis-normal torus
   whose `R + r` passes `MAX` escalates its pose at `pt_axis_normal`
   (`crates/geom-brep/src/intersect.rs:3243`, on a margin of no number),
   pinned in `geom-brep` `conic_sizes_are_decided::the_audits_open_sites_refuse_past_the_range`.
   Audit #17's coaxial sphere × torus escalates the same way at
   `st_coaxial_tube_floor`. DESIGN `[sizes]` Q6 makes an over-range
   offset a Limit. Whether an over-range pose read on a margin of no
   number should be a Limit (as S5 made the corner gap,
   `ReplaceFaceError::VertexBeyondRange`), or stay an escalation, is
   decided nowhere.
3. **NaN is classed by site, not by one visible rule.**
   - A section's size of no number is `Refusal::Limit`
     (`SectionError::refusal`, `crates/geom-brep/src/intersect.rs:841`).
   - An offset radius of no number, `OffsetError::RadiusBeyondRange { NaN }`,
     is a Limit (`ReplaceFaceError::refusal`).
   - A moved circle's radius of no number escalates at
     `offset_moved_radius` (`crate::replace_face::moved_radius`,
     `crates/topo/src/replace_face.rs:1325`), and so does
     `offset_axial::latitude_circle` (`crates/topo/src/offset_axial.rs:2871`),
     which defers to it.
   - A corner gap of no number escalates (`gap_within_eps_along`, which replaced `bound_within_eps`), while one
     past the range from finite points is `VertexBeyondRange`.

   Each choice is argued at its site, but no rule states which of
   "poison input" (an escalation, or an abort) and "an overflow's
   quotient" (a Limit) a NaN is read as.

## The fix's shape

Row (1) through a region door on a spindle sheet, and split `Size` from
`PointCircle` if the ray reading should tell them apart. Decide (2) and
(3) together as one rule for a quantity of no number, written where
DESIGN `[sizes]` states Q6, then bring each site to it.

