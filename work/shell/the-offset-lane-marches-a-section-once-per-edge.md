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
four times, each time over the ball of that edge. A shell moves every chart in one
call, so the two walls are marched together and not once for each. The
march is the whole cost: a tee of radii 10 and 6 mm takes 2.5 s to shell beside
2.2 s for its union (ε 1e-9, optimised at level 1), and a coned tube's one cone
takes over a minute to move in a dev build
(`verbs_offd::a_cone_moves_along_its_cone_neighbour`).

A fix reads the pair's section once per move, over a ball that holds every edge on
the pair, and gives each edge its component. One ball for all of them also cuts
fewer loops, so fewer cuts can land in the band (`region_widths`).

A ring (radii 20 and 5 mm) with a rod of 2.5 mm through it has two loops of four
edges on the pair, marched eight times: 8.9 s to shell in release beside 1.7 s for
its union (ε 1e-9, this box). Of 431 stack samples inside `topo::shell_open`, 358
(83%) are in `derive_edge`'s `section_of`, 319 of them in `march_over_the_ball`, and
273 of the whole run's 589 in the tube certificate's `probe_tube_analytic`
(`geom_brep::ssi::certify`).
