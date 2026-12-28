---
id: main-red-a-three-section-loft-row-and-the-name-words-digest
kind: issue
title: "main red: a three-section loft row and the name words digest fail in editor-core's slow set"
status: open
opened: 2026-12-24
priority: P2
cost: E
---

Found by `shell/marched-moved-edge`, which touches neither. Both fail on main at
`16d5c1918` in a cloud container (dev profile, ε 1e-9), alone and beside other
rows:

- `a_loft_refusal_asks_for_what_the_loop_can_take::three_sections_of_different_counts_come_to_one`:
  the loft of a rectangle, a circle and a path refuses at rest ("faces meet badly at
  an edge (4)", convex on one side and concave on the other). The hexagon's radius of
  0.7 was picked to avoid that refusal
  (`work/loftmatch/a-loft-whose-wall-seam-turns-from-convex-to-concave-refuses.md`),
  and no longer does.
- `name_words_corpus::every_corpus_name_reads_apart_and_forwards_within_the_refusal_budget`:
  the words digest to `0x0c8a91b60e8481ce`, and `SAID_DIGEST` pins
  `0xe293d043f0cf4bfd`.

Neither was bisected. Not checked: whether a hosted runner reads them alike.
