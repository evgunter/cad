---
id: main-red-the-ray-wall-twins-ruled-component-does-not-scale-with-the-model
kind: issue
title: main red (--all-features): the ray-wall margin twins' RuledRegionRead::Component does not scale with the model
status: closed
opened: 2026-12-24
closed: 2026-12-26
---

`ray_wall_margin_twins::the_wall_arms_margins_scale_linearly_with_the_model`
(`crates/sweep/tests/ray_wall_margin_twins.rs:145`) fails on main at
`dc5bffdeb8`, at the default ε, built with `-p sweep --all-features`:

> predicates whose margins do not scale with the model:
> ["topo::RuledRegionRead::Component: 48 pairs off, e.g. 1.332e-5"]

The rows that held this test before name other predicates. The merge that
brought it in was not looked for.

Found by the NEWVERBS lane `newverbs/profile-regions` (PR 10225), which fails
with the same numbers.

## Closed

It passes on main at `2fbbdaef7aa`, built the same way. The merge that mended it was not
looked for.
