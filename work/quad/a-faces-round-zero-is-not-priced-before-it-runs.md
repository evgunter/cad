---
id: a-faces-round-zero-is-not-priced-before-it-runs
kind: issue
title: a face's round 0 and its entry passes are spent before any budget is asked whether they fit
status: closed
opened: 2026-12-15
closed: 2026-12-23
---


(Found by `sectarms/image-area-cost`; the trimmed lane's area pass is
what made it bite.)

## What

A question reads every face's round 0 before it asks its budget
(`topo::props::SignCertificate::at_round_zero`: `face_flux` at
`FaceRead::Zero`, then `ask(budget)`), and a lane's first round of a
window "runs whatever it costs" (`RoundWindow`,
`crates/geom-brep/src/props/quad/run.rs`). So a face whose round 0 and
entry passes cost more than the kernel's constant
(`KERNEL_QUESTION_WORK`) spends it all, and only then stops at `Wall`.
`quad-a-faces-round-zero-is-outside-the-wall` closed this under `[ev]`
PR 6102's ruling (a budget is a multiple of reading the surface once,
and the reading "is not priced before it is run"), so a check before
round 0 changes what that ruling decided for the kernel's fixed-work
questions.

## Measured

On PR 7537's head, before the trimmed area pass was cut to the region's
cells, teapot wall 3's at-rest tier-3 `finish` at ε 1e-12 did not end:
8 of 10 gdb samples stood in `at_round_zero` → `trimmed_patch_face_rounds`
→ `chord_polygon_area`. With the pass cut (`sectarms/image-area-cost`) the
same `finish` takes 199 s, so no body measured so far needs the check.

## Owed

A ruling on whether a fixed-work question prices a face's round 0 (its
round cost and its lane's stated entry work) before reading it and
refuses typed past the constant, or keeps spending the reading first.

## Closed (2026-12-23, `sectarms/first-reading-unbudgeted`)

Ruled on PR 9813: no budget refuses a question's first reading of a
surface, and the kernel's constant does not pay for it
(`[tolerance.measure]`). So round 0 is not priced before it runs, and
what it spends is not taken from what the question may refine by.
