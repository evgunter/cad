---
id: main-red-fifteen-mesh-digests-of-prisms-and-turned-bodies-moved-on-2026-12-24
kind: issue
title: Main red: fifteen body and δ pairs of the mesh goldens moved on 2026-12-24, prisms among them
status: open
opened: 2026-12-25
priority: P1
cost: E
---

`mesh::all d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest`
(`crates/mesh/tests/d9_mesh_goldens.rs:447`) is red on plain main at
`0573aa68e2`, default ε, in a cloud container: 21 of 46 body and δ pairs moved.
`the_corpus_digests_the_same_bytes_at_one_and_four_threads` is red on the
same digests at one thread (run on the PR's branch). Found in SECTARMS'
PR for a loft's flat walls. The row passed on plain main at `d27a14b18f`, on
2026-12-24 at 07:48Z.

Six of the pairs are lofts whose flat walls that PR stores as planes, and it
re-takes them. The other fifteen read the same on main and on the PR:

| body | δ | now | committed |
|---|---|---|---|
| `l_prism` | 0.05, 0.15 | `8da6dbde092437f4` | `56fe6d857e52407c` |
| `holed_prism` | 0.05, 0.15 | `2704779bce329597` | `7f0838266bd75197` |
| `rounded_prism` | 0.05, 0.15 | `75f26dcd0fdf7228` | `a2392176ce3bd2a9` |
| `washer` | 0.05 | `e61a1e9bea84cac5` | `4c2c5629bad02b45` |
| `wide_tilted_above` | 0.0393 | `904274fcc1f8ef09` | `92024bf579cf0cd2` |
| `wide_tilted_above` | 1 | `9e84cd3544c4b95a` | `f7bf3ffc3d099d94` |
| `corner_pinned_through_three` | 0.01 | `e0c13c3a13e42749` | `aaf685ab7476fc55` |
| `corner_pinned_through_three` | 0.03 | `45d086888b9cc155` | `ac62579558e13fb5` |
| `filleted_hole_three_arcs` | 0.001 | `f154fb0f8aa8d160` | `6634e156aefe5160` |
| `filleted_hole_three_arcs` | 0.0003 | `696acbd6761c3e85` | `f5f708c8e0f1be85` |
| `filleted_hole_five_arcs` | 0.003 | `7b8af3422551c3bd` | `f78fe8df8bc6ae3d` |
| `filleted_hole_five_arcs` | 0.001 | `bf341a29fc1686f8` | `dbe638041cabb6d8` |

## Not known

Which merge moved them, and what in the meshes moved (positions, triangles or
their order). Look at that before the digests are taken again.

**On plain main at `da49fa7410` (2026-12-25)** nineteen pairs of bodies that are not re-taken lofts are off. The table's
stand but for `wide_tilted_above`, which moved again, and the two `tilted` bodies joined:

| body | δ | now | committed |
|---|---|---|---|
| `tilted_above` | 0.1 | `892f8bc019d132d2` | `469c91a01a6fea5a` |
| `tilted_above` | 0.01 | `2082326ee73f1280` | `36fed5b3683a54f8` |
| `tilted_below` | 0.1 | `97271c5faf1455c0` | `8c4ab323baac74d0` |
| `tilted_below` | 0.01 | `be83fb6cd7891a98` | `677271a2b4520588` |
| `wide_tilted_above` | 0.0393 | `20a503cbdb7ad812` | `92024bf579cf0cd2` |
| `wide_tilted_above` | 1 | `5385884ca13ab1fe` | `f7bf3ffc3d099d94` |
