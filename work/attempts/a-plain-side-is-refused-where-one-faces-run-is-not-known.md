---
id: a-plain-side-is-refused-where-one-faces-run-is-not-known
kind: issue
title: A reference's plain side is refused where one face's run is not known and the other does not hold it, though no tie is possible
status: open
opened: 2026-12-30
priority: P2
---


Found by the review of PR 12301 (m1), at the cone alone. A side of a sheet is taken
over an unknown run only where it reads zero (`link::ArcEnd::runs`). It is asked of
any two sheets, and not only of two that can lie on one another.

One solid's edge, its two faces at 90° or more: how far the lower one runs square to
the edge is not known, and the upper one does not hold the reference drawn on the
lower. A direction in the upper face's plane, off it, is refused as
`Unsettled::RunUnknown`, where the side is plain. The rows
`a_box_whose_reference_only_some_members_sheets_hold_leaves_it_open` and
`a_box_over_unknown_runs_answers_as_its_members`
(`crates/topo/src/link/tied_sheet_rows.rs`) draw such edges.

No Boolean is known to reach it: the review drove 809 elbows, each with a box's
corner on its rim, and none was refused for a run. The face has to have no run, as on
a torus or at a pole, at a straight or a reflex corner.

## What it needs

A length that such a face is known to run, from below, as `star::run::bounded_run`
gives a plane one. A side that reads alike at it and at the probe is the face's.

## Done when

Those edges read, and a tie whose runs are not known is still refused.
