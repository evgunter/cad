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

**Moved again, 2026-12-24.** Main at `57e02cb63ec` moves ten of the eleven
digests; only the fourth holds its pin. Run alone at ε 1e-9:

```
[14516946440941602138, 6972001887920343172, 3572318508543169211,
 9493010745854966122, 2426312221275863158, 7859342971408649217,
 6097707630367372261, 5652713659604654596, 5598894272801367122,
 6068683410248191182, 3549732103016364383]
```

PR 10680's branch reads the same eleven, here and hosted. A main fetched
before 03:15Z the same day still had only the last one moved, so what moved
the ten merged after that. Not bisected, and not read whether positions
moved or only the choice of triangles.

## 2026-12-25 (GREEN, lane C, PR 11173)

PR 10790 moved it again (to `0x31432e8a5817395f`), with the other lune: 254 positions by 4.4e-16 m
at most and 201 triangles re-chosen, dumped on both sides of the merge. The row's pin now reads
main's value, unjudged for the earlier move, citing this row, so the test is green and the next
move reds it. What this row owes (which merge moved it first, and whether the positions moved) is
unchanged.
