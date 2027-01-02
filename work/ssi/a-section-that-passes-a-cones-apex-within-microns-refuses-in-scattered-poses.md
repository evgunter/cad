---
id: a-section-that-passes-a-cones-apex-within-microns-refuses-in-scattered-poses
kind: issue
title: A section that passes a cone's apex within microns, just outside the region's ball, refuses TubeProbeSilent in scattered poses
status: closed
opened: 2027-01-02
closed: 2027-01-02
priority: P3
cost: M
---

Found by the review of PR 12424, whose head and main both refuse here and there
where a cone's partner just misses its apex. By the probe
`review/PR-12424/probes/r12424_cube.rs` on `importgate/review-region-bounds`, at ε
1e-9, in both orders of the operands:

- `r12424_cube kc 48 1 1 0 2`: main carries two arcs, and the head refuses
  `TubeProbeSilent`. The cone's apex stands a little off the cylinder, and 1e-3 m
  outside the ball.
- the same with `R_DEP=-1.4e-3 R_OFF=-3.8e-6`: the head carries it, and main
  refuses.

Of 221 neighbours of that pose, the head loses none that main carries, and gains
one.

## The cause, as read

Not shown by a run. The certificate encloses a surface's normal over boxes as
long as the spans fitted to the march's steps, and a cone's normal has no
enclosure over a box that reaches its apex. So a step beside an apex has to be
short against its distance to it. A branch that ends at an apex has its spans
graded toward it, and a step beside an apex that lies on the partner and that
the section does not list is held to a quarter of what it leaves to it
(`CUT_GRADE`, `crates/geom-brep/src/ssi/march.rs`). An apex that the partner
misses is no node, has no cube, and holds no step back: the last step before the
sphere may then reach past it. Whether it does is where the steps happen to
land, which is why the poses are scattered.

If so, the grading belongs to the apex itself, each of a cone pair's two, whether
or not the partner goes through it.

## Done when

The poses above are carried on one rule, and not by where a step lands.

## Closed

The cause is as read. The steps are graded beside each cone's apex that the section
does not list as a node (`march::Apexes`), on the partner or off it. Both poses above
are carried at ε 1e-9 and 1.37e-12, in both orders, and refuse with the grading out.
Held by `an_apex_that_the_partner_misses_by_microns_is_passed`
(`crates/geom-brep/tests/cone_pair_section.rs`).
