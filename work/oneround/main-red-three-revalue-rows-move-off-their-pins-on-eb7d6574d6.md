---
id: main-red-three-revalue-rows-move-off-their-pins-on-eb7d6574d6
kind: issue
title: Main red: revalue_corpus's boss_union and plate_param apart-to-parting rows and cut_cylinder read off their pins on eb7d6574d6
status: open
opened: 2026-12-19
priority: P2
cost: M
refs: [8457]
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
