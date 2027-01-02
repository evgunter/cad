---
id: a-boolean-of-two-crossing-lofts-takes-five-to-twenty-seconds
kind: issue
title: One boolean of two crossing round lofts takes five to twenty seconds in release, most of it reading the walls' section
status: open
opened: 2026-12-29
priority: P1
cost: M
---


Release build of PR 11582 at `db1abf1c770`, ε 1e-9, one at a time on a box with
nothing else running. The range is over union, intersect and both differences:

| pair | s each |
|---|---|
| square rod through a square block, flat walls | 1.2 to 1.4 |
| two barrels, half-widths 1, 1.3, 1 | 4.8 to 5.5 |
| two round lofts, radii 1, 1.3, 1, upright | 5.5 to 6.3 |
| a cone loft, radius 1 to 0.5, and a rod across it | 7.3 to 7.7 |
| two lofted cylinders, radii 1 and 0.6 | 7.4 to 7.8 |
| two round lofts, one of half the size, tilted through the other | 18.4 to 19.7 |

**Where it goes**, from stacks sampled through one union:

- *The walls' section, read once for each pair of walls* (`spline_pair_section`):
  52 % of the two cylinders and about 90 % of the tilted round lofts. Most of
  that is proving each marched arc the only one in its tube
  (`ssi::certify::limb_three`, `ssi::four::one_arc_pair`), and what it spends
  there is hulling the walls' derivatives over a box
  (`ssi::enclose::NurbsBoxes::deriv_hull`). On the tilted pair as much again
  clears cells in the walls' own frames (`ssi::own_frames::OwnFrames::apart`).
- *Certifying the new edges' images at the join* (`Body::gate_new_edge`): about
  15 % of the cylinders.
- *Measuring the result* is another tenth, outside the boolean.

**A test build takes many times that.** `read-pins-testing` derives each held
reading again whenever it is read, to compare what it recorded, and a section
is read by every germ on it. That is the 43 to 146 s an operation that the
reviews of PR 11582 met.

A pair of cylinders whose radii differ by 1e-5 took 250 s to refuse `Escalated`
in one review's pose. Six placements of such a pair tried here answer sooner:
one builds in 38 s at opt level 1, axes square and meeting, one's seam turned;
one side by side builds in 3 s; two coaxial ones run out of `span_chart_boxes`
in a second; two with their seams in line are stop 4 of
[the crossing lofts](two-crossing-lofts-refuse-every-boolean.md).

**Done when** the pairs above take about a second each, or what is left is
shown to be the work the certificate needs.
