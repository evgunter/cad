---
id: main-red-a-hole-with-arcs-does-not-build-at-one-fuzz-seed
kind: issue
title: a box answers an outline and a hole with arcs as every member does: at one seed the row cannot build its own fixture
status: open
opened: 2026-12-29
priority: P3
---


## Finding

`validate::loops_meet_arc_rows::a_box_answers_an_outline_and_a_hole_with_arcs_as_every_member_does`
(`crates/topo/src/validate/loops_meet_arc_rows.rs`) panics at the default ε with
`CAD_FUZZ_SEED=0x82a4082810dc6abf`, on main `ea04d42367a` (run 52552342561):

    crates/topo/src/test_support_fixtures.rs:1836: called `Result::unwrap()` on
    an `Err` value: DescriptionUncertified { edge: Minted, error: Escalated {
    check: ParamSpan, .. lo: 4.999999969612645e-9, hi: 1.096140958192423e-7,
    zero: 1e-9, escalate: 1e-8, predicate: "geom_brep::IntervalSpan::Forward" } }

The fixture reaches a round hole by a strut as long as the hole's radius, here
boxed from 5 ε to 110 ε, so its length starts in the band. `build` answers
`None` for a drawing that does not build, and this refusal is unwrapped inside
the fixture's own helper.

The row draws a new seed on each run, so any run of topo's slow set can go red
by it.

## What a fix needs

The helper hands the refusal back to `build`, as the outline's chain does.
