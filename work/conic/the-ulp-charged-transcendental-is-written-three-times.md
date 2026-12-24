---
id: the-ulp-charged-transcendental-is-written-three-times
kind: issue
title: The ulp-charged transcendental is written three times (geom conic.rs, geom-brep implicit.rs twice)
status: closed
opened: 2026-12-13
closed: 2026-12-24
priority: P3
---


Filed by the CONIC orchestrator from PR 9167's review (FULL; style Q1,
constants), pre-existing on main.

The ulp-charged `transcendental` (a sine or cosine charged its ulp) is
written three times: `crates/geom/src/curves/conic.rs:611`,
`crates/geom-brep/src/implicit.rs:643` and `:844`. Line numbers are as
on `conic/poly-torus` d025ac3e7. What is owed is one door that the three
read. If the three charge differently, the door says why each one
differs. Check it against the bare-rounding gate's `re-pose` rows: these
may be charge sites owed a re-posing rather than a shared door.

## Closed (2026-12-24, tracker clean-up): fixed

There is one: `geom::transcendental` (`crates/geom/src/curves/conic.rs`), which `crates/geom-brep/src/implicit.rs` calls.
