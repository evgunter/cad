---
id: each-question-re-derives-a-trimmed-faces-setup-and-first-round
kind: issue
title: Each question asked of a body re-derives its trimmed faces' setup and first round
status: open
opened: 2026-12-23
priority: P2
cost: H
---


(Left open by
`work/sectarms/a-trimmed-faces-round-cost-does-not-count-its-images-own-knots.md`.)

## What

`topo::props::SignCertificate::at_round_zero` reads every face from its
trim walk up: `trimmed_patch_face_rounds`
(`crates/geom-brep/src/props/quad/trimmed.rs`) extracts the face's
images, refines its nets, runs its area pass and its first round, and
none of it outlives the question. One boolean at ε 1e-12 asked the two
lofted walls of its result 12 times each (`sweep`'s
`a_ball_across_two_close_arcs_of_a_lofted_wall_passes_the_carry_and_the_join`),
and the teapot's evaluation at ε 1e-12 spent 381 s of CPU in 64 such
calls, from validate's volume sign.

No budget refuses a first reading, so what bounds a body's repeated
readings is the number of questions asked of it, and only that.

`work/quad/the-rectangle-lanes-re-derive-their-area-pass-on-every-window-entry.md`
is the same waste one level down, between the windows of one question.

## Owed

Either a body's first reading is kept across the questions asked of it
(it is a function of the face and ε alone), or this row says why it
cannot be.
