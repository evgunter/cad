---
id: the-tangent-table-is-read-over-the-box-overlap-where-the-faces-share-no-run-of-the-line
kind: issue
title: The tangent table is read over a tangent line's box overlap where the two faces hold no shared run of it
status: open
opened: 2026-12-16
priority: P3
---


Found in fix pass 2 of PR 9314 (`heldrecords/at-rest-table-reach`), on the
orchestrator's ruling that a touch's locus is the common part of the two
faces' runs along the line (`briefs/at-rest-shared-run-fix2.md`).

## The pose

`crates/sweep/tests/sheets_part_on_slanted_rims.rs`,
`two_slanted_rims_tangent_on_the_ruling_build_at_their_touch`, tilt 0.3,
A ∪ B. Two half-walls tangent along a ruling, each ending on a slanted rim.
The rims cross the ruling at one point, z = 0, and are tangent to each
other there.

- The tangent line's `overlap` (`boolean::TangentLine::overlap`, from
  the faces' extents along it) is t ∈ [−0.464, 0.464], z ∈ [−0.619, 0.309].
- Each face's boundary crosses the line at t = 0.155 (z = 0)
  (`boundary_cuts`). One face holds the line on one side of that point,
  and the other on the other side. The two share no run of it
  (`boolean::line_runs_through_both_faces`).

## What it reads

The glue door and the at-rest reading (`tangent_pair_at_rest`) read the C4
table along the line over `overlap` (`tangent_table`'s `(t0, t1)`). Its
samples, its drift bound and its witness between samples are taken where
neither face, or only one, holds the line.

At the door, `locus_through_both_faces` then reads that the line is in no
run of both interiors, and records no touch. At rest, the table's verdict
is the pair's `RestTangent::Locus` over that span.

Since PR 9314, the shared run is read off the faces' own runs, so the
second order's arm is not affected: a pair holding no shared run is
`SharedRun::on_no_run`.

## What it asks

Read the table over the runs the two faces hold
(`line_runs_through_both_faces`), not over the box overlap. Or say why a
span the faces do not hold is the reach the verdict is consumed over.
