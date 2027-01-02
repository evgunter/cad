---
id: a-short-arc-between-two-grazing-crossings-may-read-its-witness-on-a-neighbours-end-box
kind: issue
title: the carry's distinct-branch and witness reads desync where a short arc's middle between two grazing crossings lies in a neighbour's end box
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Found by the review of PR 9784 (`sectcone/grazing-cut-end`, item
`a-cut-end-near-a-grazing-crossing-lies-on-two-branches-within-their-pads`),
its style question Q1, and filed by that PR's fix pass.

## The reading

PR 9784 reads a listed cut component's cut ends on the one marched
branch that holds both of them and its witness (`PairSection::ended_by`,
`crates/geom-brep/src/pair_section.rs:2592`), because near a grazing crossing
an arc's end box holds the section run on past its carrier's end, so a
point of the next arc across a short stretch outside the ball can read
on both. Two other reads in `PairSection::matched` still treat a point on
two branches as a fault:

- `distinct` (`pair_section.rs:4713`, "the march found one loop of the section
  twice"): each branch's own witness, `carrier(mid)`, must lie on no other
  branch.
- The witness loop for a listed component with no cut ends (`pair_section.rs:2459`, "a listed
  component's witness lies on two of the march's branches").

The same end-box overlap could put a short arc's middle, between two
grazing crossings, within a neighbour's pad and in its end pieces, and
`distinct` would then answer a desync on a legal pose. The treatment
would be `ended_by`'s: identify by the branch's other points (its two
ends), and refuse typed where every one reads on both.

## Measured (the review's probe, branch `sectcone/review-9784-r1`)

The unit cone against the rod of `cone_pair_section`'s bite, balls placed
so that the loop leaves them over two short stretches and the arc
between them is short (`zz_review_short_arcs_between_two_grazes`; hosted,
both orders):

- The tightest short arcs (balls `L03` to `L10b`, about `(0, 1.354, 2.13)`
  to `(0, 1.352, 2.124)`, radius `1.2916` to `1.2997`) read in band at
  ε `1e-9`, `1e-12` and `1e-6`: the section's read escalates before the
  carry runs.
- The shortest carried: `L15a` (ball radius `1.281093332` about
  `(0, 1.34804, 2.11414)`, ε `1e-9`), the short arc's cut ends at
  `x = ±0.0617`, its witness `0.206` m from the long arc, whose pad is
  `0.073` m; `L15b` (radius `1.281113734`), cut ends at `x = ±0.0924`, its
  witness `0.194` m from the long arc (pad `0.073` at `1e-9`, `0.070` at
  `1e-12`). `L15c` refused typed first (`BranchOpenEnd`, a decision that PR 12424 removed).
- So on these poses the short arc's middle stands about `2.7` pads off
  its neighbour; no pose built so far reaches the overlap, and no desync
  from `distinct` or the witness loop was met.

## Open

Build a pose (another partner, or an arc short against a wide pad, as
the narrow cone's `0.22` m pads are) whose short arc's middle reads on a
neighbour; if one exists, give `distinct` and the witness loop
`ended_by`'s treatment with a row a mutant turns red. If the escalation
always comes first, bound why and close this.
