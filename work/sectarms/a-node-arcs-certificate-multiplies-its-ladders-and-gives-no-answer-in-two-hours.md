---
id: a-node-arcs-certificate-multiplies-its-ladders-and-gives-no-answer-in-two-hours
kind: issue
title: A long trace multiplies the ladders of its certificate, and no cap holds them all: one node arc gave no answer in 110 minutes
status: open
opened: 2026-12-29
priority: P1
cost: M
---

At ε 1.37e-12, the section of the saddle `z = x² − y²` over `[−0.1, 0.1]²` with
its tangent plane, both turned 0.7 about (1, 2, 3), gave no answer in 110
minutes, and held 1.3 GB. [failure] says that every search ends. At 1e-9 the
pose refuses after 450 s. Its other three turns carry in 1 to 4 s at either ε.
The row is `a_saddles_node_carries_turned_by_0_7`
(`crates/geom-brep/src/pair_section/spline_implicit/node_rows.rs`), not run at
the least ε.

**What it does** (ten minutes, each step logged). Two of its four arcs certify on
16 samples in 0.1 s each. The third is marched, in 19,293 samples, and its first
certificate had not come back when the run was stopped. No loop in it runs
without a limit. The limits multiply:

- the refinement's rounds, `ssi::refine::refine_from`, whose cap is 20,000
  samples and which no round had yet reached;
- in a round, the node end's grades, `NODE_GRADE_LEVELS`, 5
  (`ssi/ends.rs`, `finished`);
- in a grade, the tube on the wall's own cells and on the certificate's grid, 2
  (`ssi/certify.rs`, `certify_branch`);
- in each, the chain laid by runs and by spans, 2 (`chart_ladder`);
- in each, 20 rungs and the narrowest again (`SSI_TUBE_RUNGS`), each of which
  lays the arc's 19,344 spans, in 1 to 6 s.

A grade took five minutes, and refused at every rung of all four ladders. So a
round takes about 25 minutes, and there may be more than one.

**Which cap should have ended it.** None of these can: each is a limit on its own
loop. By [failure] a question has one cap on all the work inside it, and the
question here is the arc's certificate. `work/scalar/which-searches-does-no-question-hold.md`
places the searches; this is a pose for its measure.

**What is wrong before that** is the 19,293 samples, where the same arc in the
other turns takes 16. The section is two straight lines. Look first at why the
direct candidate (`Ends::hermite`) is not certified here, and why a march of a
straight line takes steps so short.

**It is new.** The pose was in one test with fifteen others, which passed at both
ε on the 12-26 nightly (`8ac85a28f17`). At 1e-9 it refuses since PR 11815. At the
least ε the test stopped at an earlier pose from PR 11605 on, so which merge
brought this is not known: bisect it with the row alone.

**Bodies do not reach it, as far as was looked.** Two solids with such a wall,
intersected with the half-space of the tangent plane, both turned together:

| wall | turns | ε | time |
|---|---|---|---|
| `y = x·z` over `[−1, 1]²`, a loft of two sections | as drawn, 0.7 about (1, 2, 3) | 1.37e-12 | 2 s |
| the same | 0.7 about (1, 2, 3) | 1e-9 | 2 s |
| about `y = x² − z²` over `[−0.1, 0.1]²`, a loft of three arcs | as drawn | both | 3 s |
| the same | 0.7 about (1, 2, 3), 0.7 about (3, 1, 2), 2.1 about (3, −1, 2) | both | 16 to 18 s |

Each refuses `UnpairedLooseEnds`, at the node, as
`a-saddle-cut-by-its-tangent-plane-leaves-its-nodes-four-chord-ends-unpaired`
says. A body that does reach it makes this P0.

**2026-12-29, the cause and the cure.** The arc was not marched along its line.
The first step's end is predicted on the node itself, where the section's
gradient vanishes, and the settle then moved it by its rounding, 0.02 to 0.1 m
along whichever of the two lines the rounding picked. On two of the four arcs
that was the other line, with a chord that missed the node's box, so the march
went on along it. Its polyline turned a corner, which no refinement certifies.
The 19,293 samples are the sampler's, halving at that corner down to its cap; it
runs before the refinement's first round.

A march now asks its node boxes of the predicted chord before it settles
(`ssi::march::Exit::enters`). The pose carries at 1e-9, 1e-6 and 1.37e-12 in 5 to
6 s, and is back in `a_saddles_node_carries_however_it_is_turned`.

**What is left** is the cap: one on the arc's certificate, all its ladders
inside. No pose is known that needs it since the cure.

**Done when** a certificate that cannot answer refuses naming its cap, and a row
holds the time of one that is given a trace with a corner.
