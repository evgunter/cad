---
id: the-offset-lane-marches-a-section-once-per-edge
kind: issue
title: the offset lane marches the same pair's section again for every edge on it
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `shell/marched-moved-edge`.

`derive_edge` (`crates/topo/src/replace_face.rs`) asks `section_of` for each edge
on its own, so a loop cut by two seams into four edges is marched and certified
four times, each time over the ball of that edge. A shell moves the walls one
chart at a time, so each loop is marched again when the second wall moves. The
march is the whole cost: a tee of radii 10 and 6 mm takes 2.5 s to shell beside
2.2 s for its union (ε 1e-9, optimised at level 1), and a coned tube's one cone
takes over a minute to move in a dev build
(`verbs_offd::a_cone_moves_along_its_cone_neighbour`).

A fix reads the pair's section once per move, over a ball that holds every edge on
the pair, and gives each edge its component. One ball for all of them also cuts
fewer loops, so fewer cuts can land in the band (`region_width`).
