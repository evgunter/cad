---
id: an-overlap-is-worked-out-again-at-every-landing
kind: issue
title: In a document where two bodies overlap, every edit's picture waits 0.1 s while the same overlap is worked out again
status: open
opened: 2026-12-24
priority: P3
---

## What a person sees

A plate with holes, and a block that runs into it (release build, 4 cores, single runs, so to
about a factor of two): every edit is drawn 113 to 128 ms after it is made, whatever it changed. 101 to
120 ms of that is the checks at rest. The window does not freeze: the worker runs them, as the last
stage of the run.

## Where it is

- `crates/editor-core/src/checks/at_rest.rs`, `localize`, intersects two overlapping bodies to say
  where they meet, at each landing, though neither has changed.
- `crates/editor-core/src/checks.rs`, `door_rows`, judges the coincidence rows against the
  document's assertions each time: 19 ms for a union of 12 blocks, each touching the next.

## What would help

Keeping an overlap's answer by the two copies it was asked of, each by content.
