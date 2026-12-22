---
id: piece-monotone-span-drops-a-refused-step-through-f64-min
kind: issue
title: props/quad/ piece_monotone: the span fold's f64::min drops a refused step's NaN, so the span is the other steps' minimum
status: closed
opened: 2026-10-09
closed: 2026-12-22
priority: P3
cost: E
---


Found by the NURBS span-locator unit's fix pass (PR 4442) while
building a row that drives a `Trv` bracket through `piece_monotone`.

## The finding

`crates/geom-brep/src/props/quad/trimmed.rs`, `piece_monotone`: the chord's
per-step advance is folded as

```rust
span = span.min(lo_or_refuse(step));
```

`lo_or_refuse` answers NaN for a step that does not certify, and
`f64::min` returns its non-NaN operand. So a refused step drops out of
the fold, and `span` is the minimum over the other steps. That is an
UPPER estimate of the true least advance, while `Margin::metered`
reads it as the margin of a "definitely apart" claim. Measured: a
block whose last point carries a `Trv` coordinate leaves `span` at the
first step's certified advance.

## Why it is latent

The rate side refuses the same block: its box is a hull, which refuses
an uncertified operand, so the rate is the refused `0` and the claim
does not certify. So no wrong answer is known to come out. The fold is
still unsound on its own terms, and it has the class's shape: a refusal
laundered by `f64::min`.

## Repair

Fold with a NaN-propagating minimum, as `Real::min` does at `f64` (or
`geom_core::interval::min_bound`, if its contract matches), so a
refused step refuses the span.

## Re-homed from FLUX to FLUXTAIL (2026-10-10)

(FLUX orchestrator) FLUX measured 125.5 budget points against 30 and was cut on its priority seam: FLUX kept the curved closed-form arms. FLUXTAIL collects the curved arms' numeric honesty rows: rim levels, chord lengths, span folds and bounds that cancel, drop a refusal or depend on the frame, under FLUX's closed forms. The id and the body above are unchanged; the move may have set `priority`, `cost` or `status` in the header.

Moved from SPANFOLD to QUAD on 2026-11-20, by `git mv`, when SPANFOLD merged into QUAD: SPANFOLD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one QUAD carries.

## Closed (2026-12-22, PR PR2NUM)

The span fold this row is about went with `piece_monotone` (Ev's decision on PR 9765). Its replacement, `PolyBlock::lune_winding`, reads each leg's bracketed advance and certifies the block one-way only where every advance has `lo > 0`. A NaN or a straddle reads as not positive and takes the ⌈p/2⌉ winding pad instead (`a_trv_block_is_not_certified_one_way`). No fold over the legs can drop a refused one.
