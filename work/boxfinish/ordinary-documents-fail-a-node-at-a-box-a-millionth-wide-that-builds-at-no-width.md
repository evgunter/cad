---
id: ordinary-documents-fail-a-node-at-a-box-a-millionth-wide-that-builds-at-no-width
kind: issue
title: Four of ten ordinary documents fail a node over a box of half-width 1e-6 that builds at no width: the die's and the slot's Subtract, the chamfered plate's Chamfer
<<<<<<< HEAD
status: dispatched
=======
status: closed
>>>>>>> origin/main
opened: 2026-12-06
closed: 2026-12-20
priority: P1
cost: M
<<<<<<< HEAD
branch: boxfinish/ordinary-docs-at-a-millionth
=======
pr: 9645
>>>>>>> origin/main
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

## 2026-12-20: closed, each stop read at members across the box

**12 of the 16 stops read wide, 4 straddle.** The wide ones are filed
at their sites; the straddles' refusal is right.

Read on main `3cee88e99a`+ with an instrument on the never-merged
branch `boxfinish/ordinary-docs-at-a-millionth-probe` (`0846bcb305`:
`crates/editor-core/src/member_probe.rs`, hooked in `eval::evaluate`;
`probe/ordinary-docs-at-a-millionth/run2.sh`, `table.py`, and the
measurement in `table.txt`). Every top-level `f64` build of the four
tests whose nodes still fail at width was replayed at `Sym<Interval>`
over the box of half-width `1e-6` on its first continuous parameter,
ε 1e-9. Where a node the `f64` build built failed there (a stop), the
build was replayed again over point boxes `[m, m]` at
`m ∈ {±1e-6, ±5e-7, ±1e-8, ±1e-9, 0}`. A point box is a certified
reading at the member, which is tighter than an `f64` one: enclosures
about 1e-16 wide. The shape report was installed throughout. A
member's reading of a stop is every decision of the stop's predicate in
that member's build with `|margin| < 1e-4`. The wide margin encloses
the site's value at every member and is under `1e-4`, so the site's
member value is in that set wherever the member reaches the site.
Ordinal alignment of the site is not available. The members' decision
paths part from the wide run's at `topo::props::first_by_coordinates`,
a NO-DECISION tie-break whose margin is the offset itself, and at the
first decision the box leaves open.

| document · test | stop (node, predicate) | wide margin | margin at the members | verdict | row filed |
|---|---|---|---|---|---|
| die's composed selection · `lib_sel1_geoselect` (2 builds) | `Subtract`, `curve_carrier_gap` | `[0, 5.66e-6]` | `NumericZero`, ≤ 4.4e-15 at every member; every node builds | wide | `conic/a-placed-copys-on-carrier-gap-reads-a-millionth-wide-where-every-member-reads-zero` |
| slot across a sunk boss · `emit_union_borders` (2 builds) | `Subtract`, `ssi_hull_sup` | `[0, 8.0e-6]` | `NumericZero` / `Symbolic`, ≤ 6.3e-14 at every member; every node builds | wide | `isotail/a-slot-subtracts-ssi-hull-sup-reads-a-millionth-wide-where-every-member-reads-zero` |
| covered pair · `emit_boolean_vertex_keys` (1 build each) | `Union`, `Intersect`, `curve_carrier_gap` (`HoldingsUnread`) | `[0, 4.0e-6]`, `[0, 2.0e-6]` | `NumericZero`, ≤ 1.9e-14 at every member; every node builds | wide | the `conic` row above |
| covered pair · `emit_boolean_vertex_keys` (2 builds) | `Union`, `Intersect` (2 each), `bool_contact_vertex` (`Containment(Loop(Boundary))`, first `plane_eq_parallel`) | `[0, 1.0e-6]` | `|m|`: 0 at the nominal (builds), `1e-9` and `1e-8` at `±1e-9`, `±1e-8` (the node fails at the member itself, in the band), `5e-7` and `1e-6` decided positive (builds). `plane_eq_parallel` reads `0.707·|m|` | straddle | none |
| member inside two others · `emit_shared_rim_several` (6 builds) | `Union`, `curve_carrier_gap` (`HoldingsUnread`; first escalation `curve_pair_pose_parallel` in 4) | `[0, 1.1e-5]`, one `[0, 4.67e-6]` | `NumericZero`, ≤ 2.8e-14 at every member; every node builds | wide | the `conic` row above |

**The straddle.** The covered pair's contact vertex is as far from the
boundary as the offset moves it: zero at the nominal, inside the band
at `|m| ≤ 1e-8`, decided at `5e-7`. The box holds members on both sides
of the band, and its refusal is the box's, not a defect. It is not
pinned by a test: the margin is not exposed short of the shape report,
so a row asserting the members' signs differ would need the
instrument. The table is the record.

**What the re-take guessed, and what the members show.** The re-take
read every stop as a likely straddle, from the margins' shape
(`[0, k·1e-6]`). The members show that shape twice over. A margin that
varies as `|m|` reads it (the contact vertex). So does a margin that is
zero at every member and read up to eleven widths off zero (the gaps
and the hull bound). Only reading the members tells them apart.

The `curve_carrier_gap` stops read `NumericZero`, not `Symbolic`, even
at a point. The identity test does not see the gap's zero, so the loss
sits before the gap's own form, likely where the point and its foot
are enclosed apart. Not traced further (the `conic` row).
