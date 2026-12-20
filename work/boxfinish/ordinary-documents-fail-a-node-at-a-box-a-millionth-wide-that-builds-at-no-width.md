---
id: ordinary-documents-fail-a-node-at-a-box-a-millionth-wide-that-builds-at-no-width
kind: issue
title: Four of ten ordinary documents fail a node over a box of half-width 1e-6 that builds at no width: the die's and the slot's Subtract, the chamfered plate's Chamfer
status: dispatched
opened: 2026-12-06
priority: P1
cost: M
branch: boxfinish/ordinary-docs-at-a-millionth
---


Found by M30, item 5 (`probe/briefs/M30-report.md` on
`boxfinish/briefs`; `probe/m30/out/item5.txt` on `boxfinish/probe-5` at
`d4ea6ad47`), main `13a8c849f`.

Ten documents that escalate at the nominal at `Sym<Interval>` and are
decided at `f64` with every node built were replayed at `Sym<Interval>`
over a box of half-width 1e-6 on their first continuous parameter (a
placement offset; not chosen for its relevance to the escalating site).
The same parameter as an axis of no width reproduces the zero-width
replay in 10 of 10, so what changes below is the width.

- Nothing decides at 1e-6 that escalated at no width.
- 3 keep the same escalations (the `gap` measure twice, the fillet-arc
  profile); 3 unions add predicates (`curve_pair_meet_same`; one also
  `curve_pair_pose_gap`, `bool_overlap_cut_order` and
  `curve_pair_span_end_chord`).
- **4 fail a node that built at no width:** the die's composed
  selection, twice (its `Subtract` fails `CrossingInsertion` /
  `DescriptionUncertified` on `pcurve_closed_bound` and
  `pcurve_closed_miss`); the slot across a sunk boss (its `Subtract`
  fails `EdgeOnFaces`, escalated); the holed plate chamfered all round
  (its `Chamfer` fails `DescriptionUncertified` on
  `carrier_on_surface_2`).

Not traced. The failing margins read like incidences (a pcurve closed,
a carrier on its surface), which is the population the read door reads
through its expression, so this row is parked on the read door: the
first step is the same ten replays on its head, and a trace of whatever
still fails.
(BOXFINISH orchestrator)

## 2026-12-20: re-taken after the two doors

**MOVED.** One of the three documents no longer fails at width, two
still do, each at a different stop. Several unions in the same tests
now fail a node at width that M30 recorded only as adding predicates.

Re-taken as M30 took it: M30's probe (`crates/editor-core/src/m30_probe.rs`
and its hook in `eval::evaluate`, from `boxfinish/probe-5` at
`d4ea6ad47`) was ported onto main `3cee88e99a` (the hook's seed check
re-spelled for `EvalOptions::seeding`; the shape report dropped). It was
run uncommitted and reverted, with no production code left. Every
top-level `f64` build of the eight tests M30's item 5 ran
(`probe/m30/run-wide.sh`) was replayed at `Sym<Interval>` over the
zero-width box and over a box of half-width `1e-6` on its first
continuous parameter, ε 1e-9.

The documents' content pins have moved since M30 (the tests' fixtures
changed), so they are matched by test:

| document (test) | M30 (main `13a8c849f`) | main now |
|---|---|---|
| the die's composed selection (`lib_sel1_geoselect::the_geometric_selector_materializes_the_authored_die_composed_selection`) | `Subtract` fails `CrossingInsertion` / `DescriptionUncertified` on `pcurve_closed_bound`, `pcurve_closed_miss` | `Subtract` fails `Escalated { Coincidence(Section, Moot) }` on `curve_carrier_gap` `[0, 5.66e-6]` (first escalation `curve_pair_span_end_chord` `[0, 1.27e-9]`), in 2 of its 3 builds; its `Fillet` and `Place` poisoned |
| the slot across a sunk boss (`emit_union_borders::a_slot_across_a_sunk_boss_divides_its_merged_wall_by_the_slot_walls`) | `Subtract` fails `EdgeOnFaces`, escalated (`carrier_on_surface_2`, `curve_carrier_clear`) | `Subtract` fails `EdgeUndescribed` / `DescriptionUncertified`, `AnalyticRung3(Stalled { Plane })` on `ssi_hull_sup` `[0, 8.0e-6]`, in 2 of its 4 builds |
| the holed plate chamfered all round (`edit_bore_chamfer::a_holed_plate_chamfered_all_round_names_every_entity_once`) | `Chamfer` fails `DescriptionUncertified` on `carrier_on_surface_2` | **builds** in both its builds, no escalation at either width |
| the unions (`emit_boolean_vertex_keys`, `emit_shared_rim_several`, `emit_crossing_sense`) | add predicates, build | 4 of 11 builds of `emit_boolean_vertex_keys` and 5 of 7 of `emit_shared_rim_several` fail a `Union`/`Intersect` at width: `Naming(HoldingsUnread … Meeting … curve_carrier_gap [0, 2e-6 .. 1.1e-5])`, or `Containment(Loop(Boundary))` on `bool_contact_vertex` `[0, 1e-6]` (first `plane_eq_parallel`); `emit_crossing_sense` adds predicates in 1 of 3 and builds |
| the `gap` measure, the fillet-arc profile | the same escalations at both widths | the same (`link_offset_tie`, `path_corner_reach_arc`) |

At zero width every build of these tests now decides except the
`gap` measure and the fillet-arc profile, which escalate as M30 had
them.

**What the stops look like, not measured at members:** every margin
that fails at width encloses `[0, k·1e-6]` with `k` from 1 to 11, on a
box of half-width `1e-6` on a placement offset. That is the shape of a
gap that does vary with the offset, so the box straddles the band
`[1e-9, 1e-8]`: no reading decides it, and the drive's answer is to
bisect. It would not be a read losing the dependence. Neither door
reads a margin that varies, so if that is what these are, the row's
finding ("fails a node that builds at no width") is the box's and
not a defect.

**The smallest unit that would close it:** read each of the four
stops (`curve_carrier_gap` at the die's section,
`ssi_hull_sup` at the slot, `curve_carrier_gap` in `HoldingsUnread`,
`bool_contact_vertex`) at `f64` at the offset's two ends and its
middle. A stop whose margin crosses the band across the members is the
box's, and the row closes on it. One whose margin stays on one side at
every member is a read that loses what the members share, and is filed
as its own row at its site. No design fork.
