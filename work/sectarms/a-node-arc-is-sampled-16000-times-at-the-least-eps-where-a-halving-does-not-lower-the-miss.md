---
id: a-node-arc-is-sampled-16000-times-at-the-least-eps-where-a-halving-does-not-lower-the-miss
kind: issue
title: A torus's and a sphere's node arcs are sampled 16,500 to 19,000 times at the least ε, and certify after 9 to 18 s each
status: open
opened: 2026-12-29
priority: P2
cost: M
---

At ε 1.37e-12 the saddle's sections with a torus and with a sphere at rest
(`a_toruss_node_carries_at_rest`, `a_spheres_node_carries_at_rest`,
`crates/geom-brep/src/pair_section/spline_implicit/node_rows.rs`) carry, in 252
and 140 s. Their node arcs are right and certify, but on 16,500 to 19,000 samples
each, close to the budget of 20,000 (`SSI_MAX_STEPS`), and a certificate on so
many takes 9 to 18 s. The marches turn onto no other branch: they are the same
with a march that ends at the node's box before it settles.

`ssi::refine::sampled_between` lays them. It halves a gap while the cubic misses
the branch at its middle by more than a share of ε, and goes on while the miss is
past ε or falls to half the least before it. Beside a node the settle moves a
sample by more than ε, since the gradient that it divides by is small, so a gap's
miss can be the samples' own rounding, which no halving lowers.

**Not a cure:** a rule that stops a gap once a halving no longer lowers its miss,
whatever the miss. The arc that marched a corner then had 477 samples and still no
answer in ten minutes at 1.37e-12, and refused at 1e-9.

**Look at** a sample's rounding apart from the curve's sag: what the settle leaves
at a sample is known from its residual and gradient there. A gap whose miss is
inside that is as close as samples can come, and ends by name. Try it on
`work/ssi/ssi-refinement-can-spend-hours-on-one-branch-before-the-step-wall.md`'s
pose and on
`work/sect/a-tube-crossed-by-another-at-a-hundred-metres-refines-past-its-samples-at-the-least-epsilon.md`'s too.

**Done when** those arcs certify on samples in the tens or hundreds at the least ε,
or refuse by name.
