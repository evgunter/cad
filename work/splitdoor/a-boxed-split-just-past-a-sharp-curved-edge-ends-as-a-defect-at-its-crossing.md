---
id: a-boxed-split-just-past-a-sharp-curved-edge-ends-as-a-defect-at-its-crossing
kind: issue
title: Over a box, a split just past the lowest point of a sharp curved edge ends as a kernel defect while it inserts the crossing
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found while the split's section stopped reading a mean width (PR 10664), 2026-12-24.

**P2 and not the default P1.** It refuses, wrongly named, and only over a box: `f64` cuts the body.

**The body.** A cylinder of radius 1 whose wall one plane roof meets in a sharp edge, `x ≥ 1 − (z − 1)/100`, cut by `z = 1 + 100w`, just past the edge's lowest point. The section is a strip `w` wide, a segment and an arc. It is `Strip::Edge` of `crates/sweep/tests/a_section_a_few_eps_wide_is_cut.rs`, at the default ε.

**What it does at `Interval`**, at `w` = 1.2ε and 2.5ε (the rows stop at their first):

> inserting the plane crossing on edge 14v1 (endpoints 7v1/6v1) refused: edge 14v1's description does not certify: the end-endpoint residual at sample 8 escalated: enclosure [0e0, 1.5704160254029212e-8] cannot be classified against the ambiguity band (1e-9, 1e-8). There is no way through: this is a kernel defect; report it

At `f64` the same cuts go on to the section, which is read from about 2ε.

**The ending is false.** The input is legal and nothing broke. The plane meets the roof's ellipse almost along its tangent, so the crossing's place is known to a rounding divided by a small slope, `√(2w)`, and over a box that is wider than ε. It is undecided, and what helps is a cut farther from the edge's lowest point, or one member at a time.

The refusal is `SplitReduceError::CrossingInsertion` (`crates/topo/src/splitting/mod.rs`), which ends every escalation of `split_edge`'s certificate as the kernel's. `crates/topo/src/boolean/refusal_routes.rs` files the same clause's wording with `work/hone/reach-refusals-short-of-the-shape-guard.md`.

**Owed.** An escalated certificate there ends as undecided, with what helps; or the crossing is placed more tightly over a box. The rows of `a_section_a_few_eps_wide_is_cut.rs` leave `Strip::Edge` out at `Interval` until then.
