---
id: a-ball-across-a-cylinder-wall-scaled-a-hundredfold-passes-5-gb-in-the-boolean
kind: issue
title: the ball across a cylinder's wall scaled x100 and x1000 passes 5 GB in the boolean and is killed before any op returns; at ε 1e-12 the same pairs' booleans hold up to 6.5 GB
status: open
opened: 2026-12-04
priority: P2
cost: M
---


Filed by TESSLANE's unit `a-sphere-or-torus-face-a-spline-section-bounds-meshes`
(PR 8033) from one of its two reviews, as reported. It is on this slate
because the pair's section is a fitted loop of two quadrics; the site
inside the boolean was not found, so the owner may be another of
`crates/topo/src/boolean/*`'s programs.

## Reported (one reviewer of PR 8033, on its frozen head `ffec9dcd479b`, main at `cff2be1fe6`)

The wall pose of `crates/mesh/tests/quadric_pair_sections.rs`
(`cylinder_and_ball(s)`: a cylinder of radius `0.5·s` against a ball of
radius `0.3·s` centred `(0.5·s, 0, 0)`), built at `s = 100` and at
`s = 1000`: the process passes 5 GB resident inside the boolean and is
killed by the container before any op returns.

## Not reproduced

The other reviewer built the turned ball × cylinder at ×1000 and it built
and meshed. The unit itself did not run either scale. Two things to hold
beside the report: `quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale`
builds this pose's intersection at `s = 0.01`, 1 and 100 and passes on
main at `080fefddfe` (576 of 576 of `mesh` with its slow set), which is
the intersection alone and after PR 8040; and on that head's base, before
PR 8040, a default-scale body at ε 1e-12 held 5.1 GB resident in the
boolean (three at once were killed by the memory cgroup), so the report
may be that cost at a larger scale and may be gone with PR 8040. Neither
was checked against the reported ops.

## The same pairs at ε 1e-12 (2026-12-05, PR 8033's delta review and its final run)

Whether the ×100 report is this was not checked: a body 100 times larger at
ε 1e-9 and a unit body at ε 1e-12 stand in a like ratio of size to ε, and
that is as far as it goes. What is measured is the booleans of quadric pairs
whose sections are fitted loops, at ε 1e-9 against 1e-12, the six ops of one
pair in one process (`mesh`'s `spline_section_trims`, build time and peak
resident memory reached during the build; local release, 16 GB):

| pair | ε 1e-9 | ε 1e-12 |
|---|---|---|
| cylinder × ball centred inside the wall | 19 s, 0.73 GB | 189 s, 5.2 GB |
| cylinder × ball centred outside the wall | 19 s, 0.56 GB | 110 s, 6.5 GB |
| cone × ball | 25 s, 0.69 GB | 150 s, 6.2 GB |
| cone × tilted rod | 28 s, 0.20 GB | 400 s, 4.1 GB |
| ball × thin rod by its pole | 29 s, 0.18 GB | 440 s, 3.4 GB |
| ball × thin rod round its pole | 19 s, 0.87 GB | 157 s, 3.6 GB |
| cylinder × turned ball | 46 s, 0.65 GB | 55 s, 0.41 GB |

The two reviewers' own bodies: 43 s and 0.29 GB at 1e-9 against 937 s and
6.3 GB at 1e-12 (one), and 6.3 GB and 3.9 GB on two such bodies and 3.6 GB
on one row at 1e-12 (the other). The turned ball does not grow, so it is
not ε alone. Three such rows at once are killed on a 16 GB machine, which
is why `.config/nextest.toml` runs those rows two at a time
(`section-trims`). The site inside the boolean is still not found.

