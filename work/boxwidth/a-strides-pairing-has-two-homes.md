---
id: a-strides-pairing-has-two-homes
kind: issue
title: A line's director and length are paired by two types: profile::Stride, and geom_brep::SketchLine, whose along maker takes the bare pair
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Filed by BOXFINISH's line-edge lane (PR 9641, its fix pass), by reading.

## Finding

`profile::Stride` pairs a line's unit director with its signed length,
and its fields and constructor are crate-private so that no door writes
a bare director beside a bare length (`crates/profile/src/stride.rs`,
the type docs and their two `compile_fail` blocks). PR 9641 moves a
swept line's description onto that stride, but `geom-brep` sits below
`profile` in the ratified layering (`docs/DESIGN.md`, "Layering": each
layer depends only on the layers below it), so the description cannot
hold a `Stride`. It holds the pair in its own type instead:
`geom_brep::SketchLine`, with private fields. One of its two makers,
`SketchLine::along(start, director, length)`, takes the bare pair, and
`sweep::swept::sketch_segment` feeds it `stride.director()` and
`stride.length()`. Nothing at that door ties the pair to one mint.

## What would close it

The pairing would have one home below both crates: a stride type in
`geom-core` (where `Arc2` already lives for the same reason) that
`profile` mints and `geom-brep` holds, its constructor sealed to the
mints. That moves `profile`'s ratified invariant across a crate
boundary, so it is a design question for the owner of `profile`'s
README, not a refactor.
