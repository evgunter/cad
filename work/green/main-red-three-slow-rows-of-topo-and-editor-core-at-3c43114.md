---
id: main-red-three-slow-rows-of-topo-and-editor-core-at-3c43114
kind: issue
title: Main is red on three slow rows at 3c43114: a surface door, a name digest and a loft
status: open
opened: 2026-12-24
priority: P2
cost: E
---


Met by PR 10435, which touches none of the three. Each fails the same way on
main at `3c43114fe1f`, at the default ε. They are in the slow set, which a
pull request's checks do not run. What moved them was not looked for.

| Row | What it says |
|---|---|
| `topo` `live::tests::the_public_surface_door_is_read_only_outside_the_crate` | `crates/topo/src/boolean/inside_touch_rows.rs` reads a face through `face_surface(` |
| `editor-core::all` `name_words_corpus::every_corpus_name_reads_apart_and_forwards_within_the_refusal_budget` | the names' words digest to `0x0c8a91b60e8481ce`, and `SAID_DIGEST` pins `0xe293d043f0cf4bfd` |
| `editor-core::all` `a_loft_refusal_asks_for_what_the_loop_can_take::three_sections_of_different_counts_come_to_one` | rect, circle and path end in a loft refused at rest: along an edge the faces meet at a convex corner on one side and a concave one on the other |

The third is the refusal that
`work/loftmatch/a-loft-whose-wall-seam-turns-from-convex-to-concave-refuses.md`
held, which is closed.

**The third row is gone with its test** (PR 10667). A loft whose sections
differ in vertex count no longer advises a redrawing: its refusal asks for
a match, so there is no advice to follow and no row that follows it. What
the row then met is a refusal at rest that the loft still gives, for a seam
convex at one end and concave at the other, and
`work/loftmatch/the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam.md`
holds it. The other two rows stand as they were.
