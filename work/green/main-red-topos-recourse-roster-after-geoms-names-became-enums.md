---
id: main-red-topos-recourse-roster-after-geoms-names-became-enums
kind: issue
title: Main red: topo's recourse roster trails geom's decision enums (PR 9852), two stale entries and two unlisted sites
status: open
priority: P1
cost: E
opened: 2026-12-23
---

Met by BOXFINISH's lane on PR 10041, whose diff touches none of the four,
on its merge with main at `d21f3d54a0`. `topo::all
recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`
stops at the first stale entry; made to list them all, it reports:

- stale in `EXCEPTIONS` (`crates/topo/tests/recourse_roster.rs`):
  `curve_carrier_clear` and `spiric_frame`, which nothing in `topo`'s
  `src` decides by a literal any more;
- indirect sites not listed:
  `offset_axial.rs: a_moved_rims_frame_escalation_is_the_edges_escalation: geom::SpiricFrame::Basis`
  and `solid_contain/curved_edges.rs: passes: geom::CarrierRead::Clear`.

All four are names that PR 9852 made variants of `geom`'s decision enums
(read, not run on main alone). Nothing else was behind them on that tree.

**Ask.** Drop the two entries and list the two sites with their reason. The
row is in the slow set, so no per-PR gate runs it, and its first stale entry
hides every site behind it: reporting all of them at once would have shown
the sites too.
