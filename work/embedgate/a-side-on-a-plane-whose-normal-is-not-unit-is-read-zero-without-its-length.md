---
id: a-side-on-a-plane-whose-normal-is-not-unit-is-read-zero-without-its-length
kind: issue
title: A side's zero under a carrier or an unlisted plane is decided on ψ itself, not on ψ over its gradient's norm, so a normal that is not unit scales the band
status: open
opened: 2026-12-23
priority: P3
cost: E
---

## Finding

Found by the review of PR 10076 (2026-12-23), in code that PR does not
change. `topo::injective`'s `side_on` (`crates/topo/src/injective.rs`)
decides a side zero within ε. With `distance` it reads `ψ` over its
gradient's norm, a distance in metres; without, `ψ` itself. `sign_on`'s
own `read`, the second-order arm and `tied_side` all ask it without.

A carrier plane's `ψ` is taken along its frame's axis, a unit vector, so
there the two agree. Where a plane's normal is not unit, as `sign_on`'s
`side_on(…, true)` already allows for on a banded cell, `ψ` is `|n|`
times the distance: a normal shorter than one concedes more than ε, and a
longer one less. No body is known to read a side so with a normal that is
not unit; which callers can pass one has not been traced.

## What would settle it

Read the distance at every caller and drop the flag, or show that each
caller that passes `false` holds a unit normal and say so at `side_on`.
