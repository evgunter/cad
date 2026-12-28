---
id: main-red-the-last-lunes-mesh-digest-moved-before-206ab86912
kind: issue
title: main red: the mesh digest of the class's last lune has moved, since 12-21 or earlier
status: open
opened: 2026-12-24
priority: P4
cost: E
---


Filed by the BOXFINISH orchestrator, 2026-12-24.

`mesh trimmed::collapsed_rows::the_class_meshes_to_one_digest_at_every_eps`
(`crates/mesh/src/trimmed_collapsed_rows.rs`) is red on main at
17ae47312b, run alone at the default ε. It is in the slow set, so no PR's
gate runs it.

**One digest of eleven differs**, the last, for the body `lune, last
slab`: main meshes it to `0x7905cf3cf8213d2f`, and the pin is
`0x186795311a91e0a1`. The answer is the same at the three ε of nightly
51255719130 (main d35fffba5b), so the property that the test is named for
holds, and only the pin is out of date.

**Since when.** Red in the nightlies of 12-21 (50735113468, main
206ab86912, at 1e-12), 12-22 and 12-23. The pins were last taken on 12-15
(ce23961ef69).

**What is owed** is what the other pins' comments give: which merge moved
it, and whether the positions moved or only the choice of triangles. If
the new mesh is right, the pin is taken again with that line beside it.

```
cargo nextest run -p mesh --ignore-default-filter -E 'test(the_class_meshes_to_one_digest_at_every_eps)'
```
