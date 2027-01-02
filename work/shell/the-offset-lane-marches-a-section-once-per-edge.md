---
id: the-offset-lane-marches-a-section-once-per-edge
kind: issue
title: the offset lane marches the same pair's section again for every edge on it
status: closed
opened: 2026-12-24
closed: 2026-12-26
priority: P2
cost: M
pr: 11624
branch: shell/section-once-per-pair
---

Found by `shell/marched-moved-edge`.

`derive_edge` (`crates/topo/src/replace_face.rs`) asks `section_of` for each edge
on its own, so a loop cut by two seams into four edges is marched and certified
four times, each time over the ball of that edge. A shell moves every chart in one
call, so the two walls are marched together and not once for each. The
march is the whole cost: a tee of radii 10 and 6 mm takes 2.5 s to shell beside
2.2 s for its union (ε 1e-9, optimised at level 1), and a coned tube's one cone
takes over a minute to move in a dev build
(`verbs_offd::a_cone_moves_along_its_cone_neighbour`).

A fix reads the pair's section once per move, over a ball that holds every edge on
the pair, and gives each edge its component. One ball for all of them also cuts
fewer loops, so fewer cuts can land in the band (`geom_brep::section_domain::section_widths`).

A ring (radii 20 and 5 mm) with a rod of 2.5 mm through it has two loops of four
edges on the pair, marched eight times: 8.9 s to shell in release beside 1.7 s for
its union (ε 1e-9, this box). Of 431 stack samples inside `topo::shell_open`, 358
(83%) are in `derive_edge`'s `section_of`, 319 of them in `march_over_the_ball`, and
273 of the whole run's 589 in the tube certificate's `probe_tube_analytic`
(`geom_brep::ssi::certify`).

## Done

An operation marches a pair's section once, into a slot that its edges pick from
(`PairSections`, `crates/topo/src/offset_derive.rs`). Two ruled walls' section is read
over a ball that holds every edge's own, and an edge that finds no component there
marches again over its own ball. The rows are
`replace_face::pose_reach_rows::the_edges_of_a_pair_pick_from_one_march` and
`an_edge_the_pairs_march_does_not_serve_marches_on_its_own` beside it.

Release, ε 1e-9, this box, one build with the slots off and on:

| Body | Marches | Shell |
| --- | --- | --- |
| the ring with a rod | 12 to 1 | 13.5 s to 4.8 s |
| the tee of 10 and 6 mm | 4 to 1 | 1.65 s to 1.46 s |

No edge of either marched again. So the march was not the tee's whole cost, as said
above: 1.4 s of its shell is elsewhere, and has not been profiled.
