---
id: an-overlap-is-worked-out-again-at-every-landing
kind: issue
title: In a document where two bodies overlap, the checks come in 0.1 s after every edit's picture while the same overlap is worked out again
status: open
opened: 2026-12-24
priority: P3
---

## What a person sees

A plate with holes, and a block that runs into it (release build, 4 cores, single runs, so to
about a factor of two): after every edit, whatever it changed, the checks badge says pending for
0.1 s, and while the document is dragged it says so throughout. The picture does not wait, and the
window does not freeze.

## Where it is

- `crates/editor-core/src/checks/at_rest.rs`, `localize`, intersects two overlapping bodies to say
  where they meet, at each landing, though neither has changed.
- `crates/editor-core/src/checks.rs`, `door_rows`, judges the coincidence rows against the
  document's assertions each time: 19 ms for a union of 12 blocks, each touching the next.

## What would help

Keeping an overlap's answer by the two copies it was asked of, each by content.

## Read 2026-12-26 (nothing run)

Is anything of it kept between landings? Not in `localize`: `Operands::of`
(`crates/editor-core/src/checks/at_rest.rs`) is made afresh in each
`LocalizeLane::localize`, and shares a copy's finished body only among the
pairs of that one call. `intersection` then runs `topo::boolean_placed`.

What a key would need: `intersection` reads the two bodies, the motion of
each into the product's frame, and the tolerance, so the two copies' content
alone is not enough. What follows in `localize` reads the product's own keys
(`evidence`, `components`, `ContactPlaces` over `product.body`) and the
assertions (`write`), so the intersection is what can be kept as it is, and
the findings would have to be worked out over it each time.
