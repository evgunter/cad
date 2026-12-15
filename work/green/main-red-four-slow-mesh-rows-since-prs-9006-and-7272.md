---
id: main-red-four-slow-mesh-rows-since-prs-9006-and-7272
kind: issue
title: main red: four slow mesh rows since PRs 9006 and 7272 (three digest pins, one reach probe)
status: open
opened: 2026-12-15
priority: P1
cost: M
---


Filed by the TESSLANE orchestrator, 2026-12-15. Found on PR 9351 (the
one division of the turn), whose hosted `slow set` job is red on the
first three rows below; its implementer then showed the same rows red
on that PR's base. All four are in the ci slow set
(`.config/nextest.toml`), so no PR gate ran them on the merges that
moved them, and every one of those merges' final heads shows `slow set`
as `skipped`.

## The rows, on main

Run here in one container, `cargo nextest run -p mesh`, default ε: the
first and third at main `d1737acf69`, the second and fourth at main
`e3fe7d7602` (later; one geom-brep test file and tracker text between them).

- `mesh::all d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest`:
  2 of 46 body/δ pairs moved. `pinned_wedge` at δ 0.01 reads
  `fba5609fdc2b9c4a`, committed `6698efdff7afcdc0`;
  `corner_pinned_through_three` at δ 0.03 reads `ac62579558e13fb5`,
  committed `a8592956cecb63f5`.
- `mesh::all d9_mesh_goldens::the_corpus_digests_the_same_bytes_at_one_and_four_threads`:
  the same two pairs against the committed digests; its one-thread
  digests equal the row above's, so this is the same move and not a
  thread dependence.
- `mesh trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps`
  (`trimmed_collapsed_rows.rs`): at δ 1e-2, five of the eleven digests in
  `the_class` order differ from the pinned list (positions 0, 1, 3, 4, 8).
- `mesh::all reach_probes::a_cone_face_through_its_apex_meshes_at_every_scale_and_pose`:
  the case "the funnel ×1e3" panics, "the revolve refuses at ε 1e-9 other
  than at the cone certificate's kernel limit below the default ε", with
  `DescriptionUncertified { edge: Minted, error: OutsideSessionBox { .. } }`.

The hosted run on PR 9351's head `8e9a7f810e` reads the same digests for
the first three (job 152536491883), so this is not a difference between
machines.

## Which merge

Each point below is one build and run of the rows at that first-parent
commit of main, in the same container.

| commit | what it is | the three digest rows | the reach probe |
|---|---|---|---|
| `9c161d2556` | merge of PR 9026 | pass | not run |
| `70373b0766` | merge of PR 9375 | pass | not run |
| `1750091ffe` | merge of PR 9006 (`oneround/squaring-cross-form`) | **fail** | not run |
| `7a2c72627b` | merge of PR 9377 | not run | pass |
| `ea29150a58` | merge of PR 7272 (`oneround/box-certify-ask`) | fail | **fail** |
| `d1737acf69` | main | fail | not run |
| `e3fe7d7602` | main | fail (the thread row) | fail |

Between `70373b0766` and `1750091ffe` main's first-parent history holds
only a STATUS render, and between `7a2c72627b` and `ea29150a58` nothing.
So the digest rows move at **PR 9006** and the reach probe at **PR 7272**.
Both are ONEROUND's.

PR 9006's merge re-pins `crates/mesh/tests/route_rows.rs` and three STEP
fixtures and touches neither `d9_mesh_goldens.rs` nor
`trimmed_collapsed_rows.rs`.

## What is owed, and by whom

The lane that moved a row owes its fix (`memories/agent-lane-operations.md`,
Merging), so both halves are ONEROUND's, and a note is on its log.

- **The digest rows.** Not measured here: whether the moved meshes are
  the same points with another triangle choice, or moved points. That
  decides between a re-pin and a defect, so it is read before any pin is
  touched (the 2026-12-13 row
  `work/chord/main-red-the-plane-chart-frame-moves-three-slow-digest-pins.md`
  is the same three rows and shows the check).
- **The reach probe.** Whether a funnel a thousand times larger should
  now stop at the session box, or the box ask is wrong for it, is PR
  7272's question. ONEROUND's note on TESSLANE's rows (main `9aea969869`)
  says one other default-ε witness "now stops at the session box"; this
  row was not named there.

PR 9351 leaves all four rows as they are.

## The digest rows: re-pinned

Re-pinned in the PR `mesh: re-pin the slow digests PR 9006's cross form
moved (main red)`. Each moved mesh was checked against the mesh at
`70373b0766` (the merge before PR 9006), with both built in one
container under the slow job's settings. Seven body/δ meshes moved. In
every one of them the positions are bit-identical, the vertex and
triangle counts are the same, and `check_mesh` passes. Only the
triangles differ: 14 to 28 are re-chosen at cocircular ties, and in
`corner_pinned_through_three` at δ 0.03 none are, only their order. The
three rows pass at the default ε, 1e-6 and 1e-12. The reach probe,
PR 7272's, is not touched there.
