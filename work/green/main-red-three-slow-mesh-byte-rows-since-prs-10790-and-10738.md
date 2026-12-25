---
id: main-red-three-slow-mesh-byte-rows-since-prs-10790-and-10738
kind: issue
title: Main red: three slow mesh byte rows since PRs 10790 and 10738 (the D9 goldens and the tilted pipe)
status: closed
closed: 2026-12-25
pr: 11173
opened: 2026-12-24
priority: P1
cost: E
refs: [main-red-the-collapsed-class-digest-moved-on-2026-12-24]
---

## The rows

All in the ci slow set of `mesh::all`, at the default ε, read on main at
`15dcfae8ff8`:

- `d9_mesh_goldens::every_corpus_body_meshes_to_its_committed_digest`: 21 of 46
  body/δ pairs moved (`l_prism`, `holed_prism`, `rounded_prism`, `washer`,
  `wide_tilted_above`, `loft_prism`, `pinned_wedge`,
  `corner_pinned_through_three`, `swept_elbow` and both filleted holes).
- `d9_mesh_goldens::the_corpus_digests_the_same_bytes_at_one_and_four_threads`:
  the same pairs against the committed digests, so no thread dependence.
- `route_rows::a_body_that_meshes_records_its_pinned_k_stream_and_bytes`: "pipe
  cut on a tilt" reads `4a312b9521607ee9`, pinned `2434bbbc7caa4194`.

## Which merges

**The goldens: PR 10790** (`be97e3ab4e8`). They pass on its first parent
`a7896e1c6a2` and fail at it, on the same 21 pairs with the same digests as at
`15dcfae8ff8`. It builds every frame as a rotation, re-pins four rows of
`route_rows.rs`, and does not touch `d9_mesh_goldens.rs`.

**The pipe: PR 10738** (`0845273507e`), by reading and not by a bisect. The row
passes at `be97e3ab4e8` with `4a312b9521607ee9` pinned. PR 10738 re-pins it to
`2434bbbc7caa4194`, and main reads the older value.

## Also moved

The eleven digests of the collapsed class (the row in `refs`) are other values
again at `15dcfae8ff8` than the ones that row lists; ten of the eleven differ.

    c9768ddfbbb2055a 60c186c71ed84884 31936cc1ae44d2bb 83bdf2fa2ba6b96a
    21abfe1c2f563876 6d11fecabac68c01 549f68c8643c73e5 4e72791fc1bbda04
    4db344ad494b6452 54384b688a264cce 31432e8a5817395f

## Done when

Someone shows what moved (positions within rounding, the same triangles or a
tie broken the other way) and the pins follow, or it is a defect and is fixed.
None of that is checked here.

## Closed (GREEN, lane C, 2026-12-25, PR 11173)

- **The goldens**: re-cut at PR 10790 and PR 10682, judged by the meshes on both sides of each
  (`main-red-the-d9-mesh-goldens-moved-with-pr-10790`, closed in the same PR).
- **The pipe**: PR 10738's parent `1f366e5a71e` (a hosted probe) and its merge `0845273507e` both
  read `0x4a312b9521607ee9`, PR 10790's value. PR 10738 took `0x2434bbbc7caa4194` on its branch
  before PR 10790 joined it; with PR 10790 in, the ulp it moves at the cut's root does not reach
  the bytes. Re-blessed to `0x4a312b9521607ee9` with that line.
- **The collapsed class**: re-taken at PR 10790
  (`main-red-the-collapsed-class-digest-moved-on-2026-12-24`, closed in the same PR).
