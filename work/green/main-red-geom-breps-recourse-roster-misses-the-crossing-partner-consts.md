---
id: main-red-geom-breps-recourse-roster-misses-the-crossing-partner-consts
kind: issue
title: Main red: geom-brep's recourse roster does not list ssi/crossing.rs's ON_PARTNER and OFF_PARTNER
status: open
opened: 2026-12-18
priority: P0
cost: E
---


Found by `sectcone/plane-cone-on-the-value` (a local
`local-scripts/test-fast.sh -p geom-brep` run on its branch, before it
merged main at `3b6d3b6b3d`; the branch does not touch `ssi/` or the
roster). `crates/geom-brep/tests/recourse_roster.rs`
`every_decided_name_is_read` fails: `crates/geom-brep/src/ssi/crossing.rs`
decides on the consts `ON_PARTNER` (`ssi_crossing_on_partner`) and
`OFF_PARTNER` (`ssi_crossing_off_partner`), added by PR 9559
(`sectcone/crossing-tangency`), and the roster does not declare them.
The row is in the slow set, so PR 9559's gate did not run it
(`work/ciw/main-red-the-geom-brep-roster-trails-every-merge-that-adds-a-name-site.md`).

## Done when

The roster lists both names at their sites, and the row is green on main.
