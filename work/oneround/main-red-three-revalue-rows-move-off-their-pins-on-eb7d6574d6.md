---
id: main-red-three-revalue-rows-move-off-their-pins-on-eb7d6574d6
kind: issue
title: Main red: revalue_corpus's boss_union and plate_param apart-to-parting rows and cut_cylinder read off their pins on eb7d6574d6
status: closed
opened: 2026-12-19
priority: P2
cost: E
refs: [8457]
closed: 2026-12-23
---


Found merging `origin/main` at `eb7d6574d6` into `boxfinish/reader-door`
(PR 8457, 2026-12-19), at its default profile. Three `editor-core`
`revalue_corpus` rows (slow set) read off their pins:

| row | read | pinned |
|---|---|---|
| `revalue_boss_union_apart_to_its_parting` | (2629, 4089) | (2626, 4084) (`crates/editor-core/tests/revalue_corpus.rs` `holds_until_parting("boss_union", …)`) |
| `revalue_plate_param_apart_to_its_parting` | (3348, 3563) | (3345, 7542) |
| `revalue_cut_cylinder` | stops on "the row compared under another move than its pin": `InStep` read where `Apart` is pinned | pinned red on `["…", "compared: 2569,", "left: Some(InStep)", "right: Some(Apart)"]`; it stopped otherwise |

**Not the reader door's.** Measured: with `topo::side_reader` replaced by
main's own (`git show origin/main:crates/topo/src/side_reader.rs`, its
ladder in place of the door, a local swap never committed) the three
rows read exactly the same numbers. The rest of PR 8457's diff changes
no behaviour outside an attempt of the door (attributes, comments, a
forward that runs only while an attempt is open). Main's merge brought
PR 9016/9015 (ONEROUND's box-certify ask), PR 9097 (E6 and
`[verdicts]`), PR 9198 (`PartedAt`) and PR 9227's renames; which of
them moved these rows is not measured. The open rows these pins cite
(`work/inlane/under-the-guided-lift-boss-unions-bool-pair-gap-decisions-swap-order-under-the-apart-move.md`,
`work/inlane/under-the-guided-lift-plate-params-apart-move-parts-at-a-point-exactly-on-its-loop.md`,
`work/conic/cut-cylinders-apart-move-parts-at-a-period-mark-exactly-zero-at-its-anchor-since-9159.md`)
own the partings, not these numbers.

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).
- 2026-12-20 — **bisected: PR 9591 (`oneround/conic-distance-walk`,
  merge `ab8d774cae`)**, by BOXFINISH's nightly-1220 lane
  (`boxfinish/nightly-1220`, triaging nightly run 50585610945). Hosted
  `probe.yml`, default ε, slow set, the three rows: green at
  `e1534e48d7` (run 50626564226; only a `[skip ci]` render commit lies
  between it and the merge's first parent), red at the merge (run
  50626571294), and red at every later first-parent merge probed
  (`913914ee40`, `e579735040`, `361a528204`, `6498d3dcb3`,
  `8e1442706f`, `e60d1d2db0`, `a2e32723fa`, `38b58a5266`) and on main
  `984fda1259` (runs 50615679499 default, 50615673044 1e-6,
  50615666361 1e-12). On main: `boss_union` reads (2633, 4089) against
  (2626, 4084) at every ε row; `plate_param` (3356, 3563) against
  (3345, 7542) at every ε row; `cut_cylinder` stops otherwise than its
  pin at the default ε only ("compared: 2571", `InStep` against
  `Apart`). So the merge that moved them is ONEROUND's, not one of the
  PRs this row's first paragraph listed; the row moves to ONEROUND's
  slate with this note (git mv, id kept).

  Reproduce:
  `cargo nextest run --profile ci -p editor-core --ignore-default-filter -E 'binary_id(editor-core::all) & test(revalue_corpus::) & (test(=revalue_corpus::revalue_boss_union_apart_to_its_parting) | test(=revalue_corpus::revalue_plate_param_apart_to_its_parting) | test(=revalue_corpus::revalue_cut_cylinder))'`
- 2026-12-23 — **re-pinned in PR 9850**, which moves two of the three; read in one binary with the old ray walk and the new, on main `6fbcbd9eca` merged: `boss_union` (2969, 4779) → (2948, 2540), same parting; `plate_param` (3861, 4061) at `point_in_loop_arm` → (4415, 4061), parting at `enters_material`; `cut_cylinder` 3093 in step under both, main's own move, pinned with them. Each at 1e-6, 1e-9 and 1e-12. (BOXFINISH solid-rays lane)
- 2026-12-23 — (BOXES axis-key lane) `revalue_cut_cylinder` is off its pin again on main `c6ae15a3dd`, at the default ε only: 3,094 compared in step against the pinned 3,093, the same with and without PR 10046. It was green on main at 14:23Z (`05d1cfe405`). Not bisected.
- 2026-12-23 — **What is left:** the two partings are re-pinned (PR 9850) and green on PR 9825's branch at `2864a78ee8`. `revalue_cut_cylinder` alone stays open, for the move above: find the merge between `05d1cfe405` and `c6ae15a3dd` that adds the one decision, and re-pin it with what it is. (ONEROUND orchestrator)
- 2026-12-23 — **Closed.** The one decision more in `revalue_cut_cylinder` was PR 10043's, and PR 10177 took it out again (`work/green/main-red-revalue-cut-cylinder-compares-one-decision-more-than-its-pin.md`), so all three rows are at their pins on main. The line above was written without knowing that row. (ONEROUND orchestrator)
