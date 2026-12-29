---
id: the-other-region-arms-read-the-operations-region-not-the-pairs-own
kind: issue
title: Every pair traced in ℝ³ but plane × cone is still read over the operation's one region, not the region its own faces can share; handed that region's ball, a pair whose faces meet only at a touch escalates
status: dispatched
opened: 2026-12-24
priority: P2
cost: M
branch: sectcone/every-pair-own-region
---


Filed by the pair's-own-reach unit (`sectcone/pair-own-reach`), which built C3's per-pair region (`[ev]` PR 10628) and narrowed it to plane × cone.

## What

The glue door builds the region each surface pair's own faces can share, held as a cover (`topo` `glue::section_door`'s `pair_domains`), and hands it only to a pair that `geom_brep::reads_its_own_region` (`crates/geom-brep/src/pair_section.rs`): plane × cone, which reads its window along the cone's axis from its apex. Every other pair traced in ℝ³ (two cylinders, plane × cylinder, the cone pairs, filed apart at `the-cone-pairs-decide-their-apex-where-no-face-holds-it`, and the closed doors listed on the value, `ClosedDoor::on_the_value`) is read over the operation's one region (`SectionTable::region_for`), as before the unit. C3's rule reads each pair over its own region.

The unit first handed every such pair its own region's ball (`Reach::ball`, `pair_section.rs` `region_of`). CI run 51822071412 on `30877782ea` then turned one fast row red, `sweep` `a_cone_apex_on_a_plane_through_it::a_cylinder_resting_on_a_cone_apex_refuses_its_curved_wall` (45°, tipped, ρ 0.5, `c ∪ r`): a cylinder whose lowest ruling rests on a cone's apex. Its two faces' covers meet only near the apex, so the pair's region is a ball within the band of that point, and the ruling sweep's cut there escalates (`Escalated { Coincidence(Section, Moot), RulingRead::Cut, margin −1.0e-8 }` at the default ε), where over the operation's region the Boolean refuses `CurvedBooleanUnsupported` on the cylinder, as the row pins. Hence the narrowing.

Two readers outside the table read the operation's region as well: the guard's classifier for a pair the table does not hold (`crates/topo/src/boolean/ops.rs` `pair_verdict`, `sections.region_for`) and the sphere cut-in's second reading (`crates/topo/src/boolean/ops/interior_cuts.rs` `loop_cut_in`, a sphere pair, which reads no region).

## Done when

Each arm reads off the pair's own region the bound it needs (a cylinder pair its window along each axis, as `Reach::Region` already reads for an edge's cover in `replace_face`; a placement test its ball), a pair whose faces meet only within the band of a point reads that touch as it does over the operation's region (or refuses it by name), `reads_its_own_region` answers every traced pair, and `SectionTable::region_for` serves no reader of a held pair. Rows: the cylinder resting on a cone's apex keeps its named refusal, and every slow-set pose that builds on main still builds.
