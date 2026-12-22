---
id: main-red-geom-brep-and-topo-recourse-rosters-at-d141a178a
kind: issue
title: geom-brep's and topo's recourse rosters are red on main at d141a178a (sites and consts not listed)
status: closed
opened: 2026-11-30
priority: P2
cost: E
closed: 2026-12-15
---


Found by `oneround/sector-departure` (PR 7942), run on a clean checkout of `d141a178a` (main as merged into `oneround/ev-sector-bound`), slow-set rows:

- `geom-brep` `recourse_roster::every_decided_name_is_read`: consts named at decide sites and not declared carriers (`curve_face/composite/walk.rs`: `AT_CREASE`, `ROOT_ON`, `STRETCH`; `curve_face/line_patch.rs`: `NARROW`, `WINDING`; `props/curved.rs`: `LOBES`, `LOBE_VERTEX`, `SIDE`; `tangent.rs`: `TANGENT_DRIFT_COAXIAL`) and an undeclared forwarder (`curve_face/line_patch.rs`: `past_band: name`).
- `topo` `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`: `edge_join_far_a_turn_on` and `edge_join_far_short_of_a_turn` under no door (`work/orbit/main-red-recourse-roster-reads-edge-join-far-a-turn-on-under-no-door.md` holds the first), and about 28 site violations in files the departure unit did not touch: listed sites the census no longer finds (`boolean/ops.rs`, `census.rs` `meeting_point`, `contain.rs`, `pcurves/collapsed_side_rows.rs`, `pcurves/mint.rs`, `ring_path.rs`), consts not declared carriers (`torus_region.rs` `FRAME_RADIUS`, `boolean/point_touch.rs` `GAP`/`KAPPA`/`SIDE`, `replace_face.rs` `MOVED_RADIUS`), indirect sites not listed (`boolean/join.rs`, `boolean/ops/interior_cuts.rs`, `boolean/section_cert.rs`, `boolean/torus_frame_rows.rs`, `contain.rs`, `pcurves/sheet_apex_rows.rs`, `props.rs`, `torus_region.rs`), and a `#[path]` reader gap in `live.rs`. The departure unit's own sites are listed in its diff and read clean.

## Closed

2026-12-15, by PICKUP: green on main. A hosted probe on main `80508e943a` (slow set, run 49569272899) passes both rows: `geom-brep` `recourse_roster::every_decided_name_is_read` and `topo` `recourse_roster::every_decided_name_has_its_door_and_every_site_is_read`. Later merges re-pinned the rosters, as they do on every merge that adds a name site (CIW's `main-red-the-geom-brep-roster-trails-every-merge-that-adds-a-name-site` holds that class).
