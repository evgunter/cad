---
id: an-apex-end-inside-a-nets-domain-takes-no-reduced-radial
kind: issue
title: An edge on a cone whose apex end is not its spline carrier's domain end reads no reduced radial there, so it stops at the apex
status: open
opened: 2026-12-22
priority: P3
cost: M
---


Filed by `sectcone/apex-arc-chart` (the unit that closed `a-fitted-section-arc-ending-at-a-cones-apex-has-no-image-on-the-cone-chart`), 2026-12-22. The code is PCERT's (`geom_brep::pcurve_cache`).

## What

`projected::project_ending` reads a stated apex end only where it is the net's own domain end, decided at the edge's parameter (`t.structure_bracket() == Some((d, d))`, `d` the net's domain end); `apex_reading` refuses `ImageMismatch` on a stored row that claims otherwise. An edge whose vertex is on the apex at a parameter inside its carrier's domain (a carrier through the apex, or a row trimmed short of its carrier's end so that its end is a split of it) takes no apex reading and stops at the apex's piece as before this unit, `NoGeneralLane { gap: Pose }` or the sector in band. No pose measured reaches it: the march's node arcs end on the apex at their nets' own ends (both ends at the node in every pose of `a_cone_with_a_ball_or_a_cone_in_every_order.rs`).

**The two-span case is not this item's.** A net of two spans with both ends on the apex (both ends at the net's domain ends, its one interior knot shared by the span leaving and the span arriving) reads each span's own `G`: PR 9745's review found its point at the shared knot read on the first span as a span that is both (`u` off by `0.2`, `S(P)` `2e-2` off `C`, refused by the sampled residual), and its fix pass reads the knot on the leaving span (`ApexEnds::of`, `holding`), pinned by `apex_end_rows::a_two_span_net_with_both_ends_on_the_apex_reads_each_span_at_its_shared_knot`. An interior apex parameter remains this item's.

## The likely shape

The reduction drops the apex control's term from the end span's numerator. At an interior parameter `t_p` the span holding it would be cut at `t_p` (its blossom there, `piece_controls`) and the same reduction taken on each side, the side the edge runs on reading `G`; the pole term's `R_e` would be the cut's radial part.

## Done when

A spline carrier on a cone through its apex at an interior parameter, its edge stated ending there, images and certifies; or the case is ruled out of the producers.
