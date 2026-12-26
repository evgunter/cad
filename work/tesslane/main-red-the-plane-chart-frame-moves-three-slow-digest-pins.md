---
id: main-red-the-plane-chart-frame-moves-three-slow-digest-pins
kind: issue
title: main red: the plane chart frame moves three slow digest pins
status: closed
opened: 2026-12-13
priority: P1
cost: E
closed: 2026-12-13
---

Three slow digest pins in `crates/mesh` fail on main. Each one fails
only because its committed bytes are stale:

- `crates/mesh/tests/d9_mesh_goldens.rs:449`,
  `every_corpus_body_meshes_to_its_committed_digest`, fails on the
  `corner_pinned_through_three` entry of `GOLDEN` (`:366`, entry at
  `:431`) at both δ.
- `crates/mesh/tests/d9_mesh_goldens.rs:523`,
  `the_corpus_digests_the_same_bytes_at_one_and_four_threads`, fails on
  the same entry.
- `crates/mesh/src/trimmed_collapsed_rows.rs:552`,
  `the_class_meshes_to_one_digest_at_every_eps`, fails on six of its
  eleven `pinned` digests (`:556`).

The cause is PR 9073 (`chord/chart-frame-decided`, head `3e736f7b5`,
merged at `76b3cc63c`). It re-decided `planar::chart_frame`, and a
planar cap with cocircular points takes a different Delaunay choice
under the new frame. All three tests are in the ci slow set
(`.config/nextest.toml`), so 9073's `gate ok` never ran them.
`origin/main` at `99f007e84` fails all three, with byte-identical
digests on a clean worktree.

The PR body of 9073 claims that "every mesh position is bit-identical".
If that holds, a moved digest comes from triangle choice or order
alone, and the fix is a re-pin.

## Closed

Re-pinned in the PR `chord: re-pin three slow digests the plane chart
frame moved (main red)`, after checking each moved mesh against the
mesh before 9073.

The baseline is `76b3cc63c^1` (main just before the merge). It is not
`3e736f7b5^1`, because that commit already carries the frame change
`c2c42f99d`. Main at `231e87eb8` matches the merge `76b3cc63c` on all
65 rows: the 11 collapsed-class rows at δ 1e-2, plus the d9 corpus at
both δ.

8 rows moved. For every one of them:

- the position hash is identical;
- the vertex and triangle counts are identical;
- `check_mesh` passes.

| pin | body | δ | old | new | verts | tris |
|---|---|---|---|---|---|---|
| collapsed | one corner | 1e-2 | `a9fff939587071d4` | `8c29c3acf78d03d8` | 1284 | 2564 |
| collapsed | one corner, last slab of two | 1e-2 | `c4aaf59e712f29fa` | `79b512500c91ede6` | 1288 | 2572 |
| collapsed | corner through three, v-degree 1 | 1e-2 | `a81221f718fce776` | `01c7caeb70a1ab9a` | 1560 | 3116 |
| collapsed | corner through three, v-degree 2 | 1e-2 | `12c1ce7a18fff50d` | `5a194c219b1636bd` | 1839 | 3674 |
| collapsed | hinge, middle slab | 1e-2 | `4e72791fc1bbda04` | `ae226cab820ab8a4` | 590 | 1176 |
| collapsed | hinge, last slab | 1e-2 | `80259ad584ed5012` | `6d9e3276a89f4ba8` | 586 | 1168 |
| d9 golden | `corner_pinned_through_three` | 0.01 | `b40716fbb8f76c75` | `aaf685ab7476fc55` | 1839 | 3674 |
| d9 golden | `corner_pinned_through_three` | 0.03 | `ac62579558e13fb5` | `a8592956cecb63f5` | 688 | 1372 |

For all 8 rows, positions are identical: yes. The other 57 rows are
unchanged. Each re-pinned literal carries a one-line comment that names
PR 9073.

- 2026-12-26 — moved from CHORD to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
