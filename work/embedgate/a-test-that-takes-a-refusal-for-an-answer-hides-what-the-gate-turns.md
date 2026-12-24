---
id: a-test-that-takes-a-refusal-for-an-answer-hides-what-the-gate-turns
kind: issue
title: A test that takes a refusal for an answer hides a valid body the gate turns away
status: open
opened: 2026-12-23
priority: P2
cost: E
---

## Finding

`sweep::all near_tangent_pierce_poses::near_tangent_pierce_poses_build_their_closed_form_or_refuse_typed`
passes a run that refuses typed, whatever refuses it. At ε = 1e-9 main
builds `cube ∖ prism` at `asym nt e2 a1 d1e-7` and at
`notch307 nt e2 a1 d1e-7`, both sound at tier 3′. The gate refuses both
`EmbeddingUncertified`, `Departure` at a shared line edge of two planes, and
the test says nothing. They were found by printing every run on both trees.
At 1e-12 the gate refuses fifteen of its runs `EmbeddingUncertified`,
`Departure`, nine at a shared edge and six at a shared vertex (`w345`).

A red count of the gate's tests therefore misses every valid body whose test
is of this shape. The landing census lists some, by hand, in `hidden.tsv`.

## Fix

Such a test counts its refusals by cause, or lists the runs that build, so
that a run that stops building goes red. Sweep for the shape: a test that
matches `Err(_)`, or any typed refusal, as an answer beside a built body.
