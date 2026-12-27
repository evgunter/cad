---
id: one-short-line-is-refused-for-good-on-its-direction-where-a-member-runs
kind: issue
title: Two short spans read as one line are refused for good on their direction, where a member of the box runs
status: open
opened: 2026-12-27
priority: P3
cost: E
---

`line_line` (`crates/geom-brep/src/curve_pair/pose.rs`) reads two lines that
are one over both whole spans as `Pose::Coincident`, and asks which way they
run by the cosine over the farther span's reach from the overlap's middle
(`EdgePairPose::Sense`). Where that reach is under the escalation the reading
lies wholly in the band, and the refusal is final. A run reads the same
direction by how far the second span goes along the first, which is up to twice
that reach. So a box can be refused for good that holds members that run.

**Seen once**, in the draw of
`curve_pair::no_run_over_a_box_rows::a_run_left_open_leaves_no_final_reading_beside_it`
with `CAD_FUZZ_EFFORT=20` and `CAD_FUZZ_SEED=0x9bc3712ee2d75850` at ε 1e-9: a
span of about 15 ε beside a longer one, `Sense` between 7.17 and 7.84 ε. The row
leaves such a pair out. By reading it is so on main eb0950bb039 too: that arm did
not change.

No wrong answer comes of it: it refuses. An edge of 10 ε or less is refused its
description, so what can meet it is an edge between that and about 20 ε.

**To do.** Read both directions by one margin, the longer of the two lengths.
