---
id: the-pins-gate-decides-the-bodies-gap-over-the-box-since-pr-10503
kind: issue
title: The pin's gate decides the two bodies' gap over the box since PR 10503, where the row wants it undecided
status: open
opened: 2026-12-26
priority: P2
cost: E
---


## What

`sweep::all a_pins_gate_decides_over_a_box::a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided`
(`crates/sweep/tests/a_pins_gate_decides_over_a_box.rs:128`, slow set) wants a cube's edge along the
pin's seam, clear of the pin at a smaller radius and inside it at a larger, to leave the census's
edge-face reading and the gap of the two bodies' faces undecided over the box. On main
`586a3724ca6` (run locally) and in the 12-26 nightly at all three ε, the gap is decided:

    topo::SeparatingRead::Gap was decided: ["geom_brep::SpanRead::On", .. "topo::CensusRead::EdgeFace", ..]

Bisected locally between the 12-25 and 12-26 nightlies to ATTEMPTS's PR 10503 (`a2fb4141477`, "A
wide leaf is not lost to the face pairs that only its boxes hand to a Boolean"; green at
`2453a5c3d31` just before it). That PR changes what a search records of a pair: a pair read clear
leaves nothing, and a pair that stands at the witness and over the leaf is asked at every member.
Pinned red at every ε at main's reading, on GREEN's
`main-red-seven-sweep-slow-rows-no-row-holds-at-9139cf098c`.

## Fix

Say whether the gap is now rightly decided over the box (the cells change inside it, so a decided
gap would be read at one member for all), and then either re-bless the row with that reason or have
the gap left undecided again. Unpin.

## Reproduce

    cargo test -p sweep --test all -- --exact \
      a_pins_gate_decides_over_a_box::a_pin_that_meets_a_cubes_edge_inside_the_box_is_left_undecided
