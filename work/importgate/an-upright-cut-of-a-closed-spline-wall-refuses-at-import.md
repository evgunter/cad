---
id: an-upright-cut-of-a-closed-spline-wall-refuses-at-import
kind: issue
title: An imported edge where a plane along the axis cuts a closed spline wall refuses, since the plane cuts it twice
status: closed
opened: 2026-12-29
priority: P1
cost: C
closed: 2027-01-02
---

## What

A pocket in a round spline wall does not come back from its own STEP file. At ε
1e-9 `import_step` refuses the file `step_string` writes of `w ∩ b`:

    edge #930: the section of its nurbs and its plane near it, read at the
    file's band: the moved plane cuts the wall in more than one row

`w` is
`barrel_solid(&straight_barrel(), (0.2, 0.7), tol)` (`topo::test_support`), a
round wall about `z`, one spline net closed in `u`, its seam at `(1, 0)`.
`b` is the brick `[-1.5, -0.5] × [-0.13, 0.17] × [0.3, 0.6]`, clear of the
seam. The edge is the upright one at `y = 0.17`. The brick `[0.5, 1.5]` in `x`,
across the seam, refuses alike.

The plane `y = 0.17` cuts the wall in two upright rows, one on either side of
the axis, and `level_row` (`crates/topo/src/offset_derive.rs`) answers only
where there is one. The edge's printed ends tell which row it is.

A plane that cuts the wall once is no trouble: a pocket whose four faces lean
(the brick turned by 0.5 about `x`) imports, across the seam and away from it,
and so does its part above `z = 0.42`, away from the seam.

## For whoever sends such a pair through `served_pair`

No file reaches `served_pair` with a spline wall today (`choose_by` sends them to
`spline_pair`, `crates/step-import/src/build.rs`). It classifies a section and
carries it without asking for the whole reading (`PairSection::read_whole`),
which a spline wall's section needs, so a direct call refuses as a kernel
defect.

## Closed

Both files import, each with its counts and its volume
(`an_upright_cut_of_a_round_spline_wall_reads_back`, and
`an_upright_cut_across_a_round_spline_walls_seam_reads_back`). Of several rows that the plane
holds, `level_row` takes the one shown to pass nearest the edge's middle, by the rule
that tells the branches of a closed-form section apart (`shown_nearest`), and two as
near as each other still refuse. A face that is moved onto such a plane reads its
section through the same door, so it has the cure too.
