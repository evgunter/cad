---
id: a-face-bounded-by-a-nets-image-covers-its-whole-carrier
kind: issue
title: A sphere, torus or spindle face bounded by a net's image covers its whole carrier: the side is read off image rates, and a net's costs milliseconds a read
status: open
opened: 2026-12-24
priority: P2
cost: M
---

Found by `boxes/tilted-circle` (`a-ball-cut-tilted-across-its-seam-reads-a-chart-window`).

**What.** A face's chart window is read where its outer loop's side is,
and the side is read off each image's rate (`topo::cover`'s
`stretches::area_sense`). An image over a net is left out by
`stretches::is_rated`: a projected image of a fitted carrier (a ball or a
torus cut by a cone or a cylinder off its axis), and a general or fitted
one. So the face keeps its whole ball, or its whole tube. A loop that
winds still reads its latitudes, by the image's boxes.

**Why it is left out.** `Pcurve::rate_box` states a net's rate, and the
reading holds for it with nothing changed (delete `is_rated`'s two arms).
It costs a restriction of the net to each knot span it crosses, in every
pass. Measured on a cone less a ball near its apex, in a release build: 3.4
ms a cover read against 0.015 ms, which added 1.0 s to the 2.5 s that 36
membership queries of the body take (`solid_contain::selection_ball` reads
every face's cover at each query). The cut itself took no longer.

**What it would buy.** With nets read,
`a_ball_cut_from_a_cone_beside_its_apex::a_cone_less_a_ball_ten_microns_from_its_apex`
builds at ε 1e-9 where it refuses, at the closed-form volume, through tier
3 and every membership point: the piece sort's boxes clear, so no ray is
asked for from the severed tip.

**Done when** such a face reads its window at a cost near a conic's. Two
leads: one hull of the net's own controls, with no restriction, for the
side and the window at once; or the window read once and handed down
(`a-face-cover-is-read-again-for-every-direction`).
