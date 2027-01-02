---
id: main-red-nine-of-the-collapsed-class-mesh-digests-moved-by-2026-12-28
kind: issue
title: Main red (1e-9): nine of the collapsed class's thirteen mesh digests are not the pinned ones
status: open
opened: 2026-12-29
priority: P2
cost: E
---

`mesh`'s `trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps`
(`crates/mesh/src/trimmed_collapsed_rows.rs`) is red at 1e-9 on main
`0ca6da2425f`, optimised, in one cloud container. Of its thirteen digests the
eighth to the eleventh are the pinned ones and the other nine are not. In
`the_class` order it reads

```
0xcfd8f0a3a3d41498 0xb4927dec4c6324b8 0x0c170dfb04d6188f 0x32ce512c57b1505e
0x284942e72d1e364f 0xb7339c2394d3d91f 0x2c6f7c0d2fd566bf 0x4e72791fc1bbda04
0x4db344ad494b6452 0x54384b688a264cce 0x31432e8a5817395f 0x1f1da89e532a6219
0x5b8cda68fb3218cc
```

PR 10689's branch reads the same thirteen. The merge that moved them is not
found, and whether positions or only the choice of triangles moved was not
compared.

## Done when

The merge is named, and the digests are judged and taken again or put back.
