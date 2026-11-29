---
id: a-plane-nurbs-description-that-refuses-tube-straddles-spends-ten-minutes
kind: issue
title: A plane × NURBS description of a boolean's minted edge spends about ten minutes (debug) before it refuses TubeStraddles
status: open
opened: 2026-11-29
priority: P2
cost: M
---


Found by `splice/seam-on-edge`, which moved the witness below past its
classification.

## Witness

`sweep`'s
`a_rim_arc_on_a_cylinder_beside_a_spline_wall::a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder`:
a cylinder `r = 0.5` united with a tube of its section swept from its
top. The union stops at the result's description,

    EdgeUndescribed { edge: EdgeKey(11v3), failure: Intersection,
      cause: Some(DescriptionUncertified { error: PlaneNurbs(TubeStraddles {
        verdict: Zero(Classified { margin: Value(0.0) }), boxes: 60 }) }) }

(9v3 in the reversed vertex-pair order), the refusal
`a-tube-whose-graph-margin-straddles-zero-refuses-as-a-decided-zero`
names. That one description, of a plane face and the tube's spline wall,
took 636 s (554 s in the other order) in a local debug run, timed around
`topo::boolean::ops::describe_edges`' loop body. A stack sample sat in
`geom_brep::ssi::certify::chart_domain_limb` → `nurbs_limbs` →
`incidence_limbs` → `certify_branch`, re-expanding the wall's Bézier spans
at `Interval` (`geom_core::spline::compose::to_bezier_spans_extra`,
`blossom::span_restrict`). The test went to the slow set at about
1550 s for its two unions.

## Owed

Where the time goes (is each box's span expansion redone, and is the
60-box count the budget a refusal exhausts?), and whether a description
that ends in `TubeStraddles` can refuse in seconds.
