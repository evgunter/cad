---
id: a-replay-finish-admits-a-body-the-builds-own-finish-refuses
kind: issue
title: a Dual (Replay) finish runs tier 2 only, so it admits a body the f64 finish of the same structure refuses, and a consumer can be asked to build on it
status: open
opened: 2026-11-30
priority: P1
cost: M
design: true
---


## Finding

Measured by STRUT's support-identity probe (2026-11-30, origin/main
`ba7956ba81`), while weighing
`work/strut/blend-tests-same-support-pair-by-face-in-one-place-and-by-surface-in-another.md`:

- `topo::test_support::brick` 2³, `split_edge` at the midpoint of the
  top-front rim, then `topo::finish`:
  - **f64**: refused, `JoinableVertexAtRest { vertex: 9v1 }`. This is
    tier 3 check 11, raised from `validate.rs` `joinable_at_rest_errors`
    through `boolean::edge_join::joinable_at_rest`.
  - **Dual64**: `Ok`, as a Replay. The Dual `AtRestPolicy`
    (`crates/topo/src/props.rs`, `impl AtRestPolicy for geom_core::Dual<T>`)
    finishes on tier 2 only, so check 11 never runs.
- `sweep::blend::fillet_edges` on the Dual body, both halves, r = 0.25:
  `Ok`, with `joined_blends = [(12v1, [9v1, 13v1])]`. The blend's
  open-chain joint carve runs on a body that no certifying lane could
  hand it. No test anywhere reaches a non-empty `joined_blends`.
  STRUT (`strut/blend-support-is-its-surface-record`) deletes the
  joint carve and `joined_blends`: the same request now refuses typed at
  the open door, `UnsupportedChain` with `junction::JUNCTION_PINCH`, so
  the blend no longer builds on this body, but the Replay finish that
  admits it is unchanged.

DUAL-DESIGN DL3 says a Replay is the derivative of a construction a
certifying lane finished, but nothing ties a Dual `finish` to an f64
`finish` of the same structure. Whatever tier 3 checks (maximal edges
today, maximal faces if STRUT's open `[ev]` question lands that way) is
therefore not true of Dual bodies, and consumer code can grow branches
whose only input is such a body.

Design question: should Replay carry proof of the certifying lane's
rest, should the cheap structural checks (check 11, and any
maximal-faces check) run at every scalar, or is the tier-2-only Replay
right and consumers must not rely on tier 3 at Dual? Check DL3's
provenance before answering.

Signed: (STRUT orchestrator)
