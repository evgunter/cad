---
id: main-red-topos-recourse-roster-misses-five-indirect-sites
kind: issue
title: Main red: topo's recourse roster reports five indirect sites not listed (boolean/join, section_cert, census, sheet_apex_rows)
status: closed
opened: 2026-11-24
priority: P1
cost: E
closed: 2026-12-03
pr: 8086
---


Filed by the SCALAR orchestrator, 2026-11-24, met while running the slow censuses for PR 7651 on its head `b803670e2c` (main merged in that day). `cargo nextest run -p topo -E 'test(recourse_roster)' --ignore-default-filter`: `topo::all recourse_roster::every_decided_name_has_its_door_and_every_site_is_read` fails at `crates/topo/tests/recourse_roster.rs:1024` with

- `an indirect site not listed: boolean/join.rs: conic_section_frame_at: sa`
- `an indirect site not listed: boolean/section_cert.rs: cone_torus: f`
- `an indirect site not listed: census.rs: meeting_point: a.p0 + a.dir.get() * s`
- `an indirect site not listed: census.rs: meeting_point: e.p0 + e.dir.get() * ((f.origin - e.p0).dot(f.normal) / along)`
- `an indirect site not listed: pcurves/sheet_apex_rows.rs: joint: DescribedChart::of(surface).unwrap()`

PR 7651's diff touches `topo` only in `replace_face.rs` and `offset_derive.rs`, so none of the five is its; not re-run on `origin/main` alone. The roster is a slow-set row no per-PR gate runs, the same shape as `work/ciw/main-red-the-geom-brep-roster-trails-every-merge-that-adds-a-name-site`. Asks: list or route each site, and say which merges added them.

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

Listed, not held (`crates/topo/tests/recourse_roster.rs`). Every edit has
its reason at the line.

The five indirect sites:

- `boolean/join.rs: conic_section_frame_at: sa` and
  `boolean/section_cert.rs: cone_torus: f` are NOT_A_NAME: `geom_brep`'s
  pose doors take the surfaces first.
- The two `census.rs: meeting_point` lines are re-spelled for
  `dir.get()`. They are still SAME_NAMED.
- `pcurves/sheet_apex_rows.rs: joint: DescribedChart::of(surface)` is
  NOT_A_NAME, like `collapsed_side_rows.rs`'s. The `.unwrap()` is gone
  on main.

What the roster met after those on main:

- ORBIT's `edge_join_far_a_turn_on` and `edge_join_far_short_of_a_turn`
  (`47629acd78`) go in EXCEPTIONS under BOOLEAN.
- `ellipse_frame` and `spiric_frame`, each decided by hand in a unit row
  (`boolean::join`, `offset_axial`), go under UNIT_TEST.
- `FACTORED_IN_BISECTOR` is a declared Const carrier beside
  `FACTORED_PLANE_SIDE`.
- `curve_face_window_piece_clear` and `curve_face_window_piece_off_axis`
  are no longer decided in topo's src, so their exceptions are deleted.

After all of these were listed, the roster's last assertion,
`roster_violations`, met a defect in the shared harness: it reads `live.rs`'s
string literal `"#[path = \""` as a mount it cannot follow. The test is now
pinned red at every ε row on that text, and the harness fix is filed on
CIW (P1, since the pin hides any later arrival):
`work/ciw/the-source-reader-takes-a-path-attribute-spelled-in-a-string-for-a-mount`.
`point_touch`'s `GAP`, `KAPPA` and `SIDE` and `face_reading`'s
`RUN_BOX_APART` are declared Const carriers.
`side_reader::SIDE` (`side_read`) goes in EXCEPTIONS under BOOLEAN.
