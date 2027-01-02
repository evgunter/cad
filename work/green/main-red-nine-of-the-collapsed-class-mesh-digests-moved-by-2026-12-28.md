---
id: main-red-nine-of-the-collapsed-class-mesh-digests-moved-by-2026-12-28
kind: issue
title: Main red (1e-9): nine of the collapsed class's thirteen mesh digests are not the pinned ones
status: closed
opened: 2026-12-29
closed: 2027-01-02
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

## Closed (2027-01-02)

Two merges moved them, each run at its merge and at its first parent:

- **PR 11642** (`67358acea42`) moved the second to the sixth. In them 8 to
  1,028 positions moved, by 4.4e-16 m at most.
- **PR 11713** (`57c015e2e1b`) moved the first three, the fifth to the seventh
  and the last two, and gives the thirteen above. No position moved.

Neither changed a count of positions or of triangles, so each chose other
triangles on the same points. The pins are taken again by PR 11638, whose own
change then gives seven of the thirteen fewer triangles.
