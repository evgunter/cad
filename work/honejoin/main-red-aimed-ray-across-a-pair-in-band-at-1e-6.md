---
id: main-red-aimed-ray-across-a-pair-in-band-at-1e-6
kind: issue
title: Main red: offer_rows' aimed_ray_across_a_pair_in_band panics at ε 1e-6
status: closed
opened: 2026-11-02
closed: 2026-12-24
priority: P3
cost: E
---

Found by SPLITDOOR (`splitdoor/cone-apex-boolean`, PR 6266) running its
edited rows at three ε. Red identically on main `3a672b604`.

## What

`CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p topo -E
'test(aimed_ray_across_a_pair_in_band)'` panics at
`crates/topo/src/boolean/offer_rows.rs` (`aimed_pair`'s fallthrough,
"the aimed ray reads the pair"). At the default ε it passes. The fixture
places the second brick a fixed `gap` above the first, so at 1e-6 the
side reader answers neither `Ok` nor an in-band pair.

## Where to look

Whether the offer row's `gap` should scale with the run's ε, as the
other offer rows' poses do, or the reader's answer at 1e-6 is a defect.

Moved from FLUSH to HONEJOIN on 2026-11-20, by `git mv`, when FLUSH merged into HONEJOIN: FLUSH held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEJOIN carries.

## Closed (2026-12-24, tracker clean-up): moot

The red row is gone: `aimed_ray_across_a_pair_in_band`, its `aimed_pair` fixture and the "the aimed ray reads the pair" fallthrough match nowhere in `crates/topo`, and `offer_rows.rs` has no aimed-ray case under another name.
