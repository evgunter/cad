---
id: trim-piece-monotone-span-fold-drops-a-refused-window
kind: issue
title: props_trim_piece_monotone folds its span with f64::min, so a refused chord window drops out of the margin instead of escalating it
status: closed
opened: 2026-10-01
closed: 2026-12-22
priority: P3
cost: E
---


Found by the SSI lever-arm lane's shape sweep (a `min`/`max` fold whose
result feeds a guard with a NaN or indeterminate arm), PR "SSI: the
lever-arm fold propagates poison, from one home". On `f64` the inherent
`f64::min` shadows `geom_core::Real::min`, and only the inherent one
drops a NaN operand.

## The site

`crates/geom-brep/src/props/quad/trimmed.rs`, `piece_monotone`:

```rust
let mut span = f64::INFINITY;
for w in block.windows(2) {
    span = span.min(lo_or_refuse(
        (w[1].0 - w[0].0) * du + (w[1].1 - w[0].1) * dv,
    ));
}
```

`lo_or_refuse` answers NaN for a refused projection by design, so that the
refusal reaches the guard; the inherent `min` then drops it. `span` feeds
`classify_len("props_trim_piece_monotone", Margin::metered(span, ..))`,
whose indeterminate arm is the one a refused window should land on.
Instead the margin is the minimum over the windows that answered — the
refused window's advance along the chord, which could be negative, is not
in it. If every window refuses, `span` stays `+∞`, and only a refused
`rate` (from the block box) keeps that from reading as definitely
monotone.

## Why it is latent today

The window projections are sums and products of certified brackets on
finite inputs; a refusal needs a non-finite control point, which the
props doors refuse earlier. Not reached by any fixture the lane knows of.

## Repair

`span = Real::min(span, lo_or_refuse(..))` (the trait method, which
propagates NaN). The file's own `sqrt_enclosure` and the `.max(0.0)`
clamps elsewhere in it are already guarded and are not this shape.

## Re-homed from FLUX to FLUXTAIL (2026-10-10)

(FLUX orchestrator) FLUX measured 125.5 budget points against 30 and was cut on its priority seam: FLUX kept the curved closed-form arms. FLUXTAIL collects the curved arms' numeric honesty rows: rim levels, chord lengths, span folds and bounds that cancel, drop a refusal or depend on the frame, under FLUX's closed forms. The id and the body above are unchanged; the move may have set `priority`, `cost` or `status` in the header.

Moved from SPANFOLD to QUAD on 2026-11-20, by `git mv`, when SPANFOLD merged into QUAD: SPANFOLD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one QUAD carries.

## Closed (2026-12-22, PR PR2NUM)

`props_trim_piece_monotone` is retired, together with its margin and the span fold (Ev's decision on PR 9765). Nothing about a block's shape is decided against ε any more. A block either certifies one-way (every leg's advance has `lo > 0`, where NaN reads as not positive) or takes the ⌈p/2⌉ winding pad, so no refused window can drop out of a margin.
