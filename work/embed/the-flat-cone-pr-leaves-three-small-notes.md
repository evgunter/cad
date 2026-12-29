---
id: the-flat-cone-pr-leaves-three-small-notes
kind: issue
title: The flat-cone PR leaves three small notes: a row doc wider than the code, an unpinned cache-key flag, a guard row that fails by overflow
status: closed
opened: 2026-12-21
priority: P3
cost: E
refs: [9652]
branch: embedsmooth/quick-embeddocs
closed: 2026-12-26
pr: 11460
---


Filed by the EMBED orchestrator, 2026-12-21, from R1's second delta check of PR 9652, which was on `c643906a5d`. The check closed with no MAJOR or MINOR finding, and these are three of its NOTEs. Line numbers are `c643906a5d`'s, in `crates/topo/src/injective.rs`.

## 1. The four-sites row's reason is wider than the code

`work/embed/a-linear-separators-rate-…-four-sites.md` (lines 55–58 at the time) says "every affine presentation is a plane's". In fact `quadrant` (injective.rs 16262–16289) builds `Map::Affine` on `piece.surface` of any kind: the cylinder quadrant rows use it.

On an affine *spline* presentation, the middle point would be a true point jet, and there the removed centred meet could narrow. R1 saw no such case in 3,362 readings, but did not prove none can occur.

R1's addendum adds one point. The premise "a spline is presented only in its own chart" is held only by convention. Nothing in `quadrant`, `Presented`, `dotted_to` or `rates_on` names the surface's kind. If a spline quadrant did arrive, soundness would not be lost (the direct reading is still an enclosure), but it could bring a refusal that main did not give.

What closes it, any one of:
- narrow the sentence to what holds;
- add one line in `quadrant` or `rates_on` that holds the premise by the code;
- add a row that asks an affine spline presentation and shows the direct reading is no wider.

## 2. The certified flag in the dotted-jet cache key is unpinned

`DottedKey` is made of each component's (lo bits, hi bits, `is_certified()`) plus the cell's four bounds. R1 ran a mutant, `key_bounds_only`, that drops the certified flag, and it turns no row red: no row asks two `n` with equal bounds and different certification.

What closes it: add a row that does ask two such `n`, and goes red under that mutant.

## 3. The flat-spline-rectangle row fails by stack overflow, not by the panic its doc names

`a_flat_spline_rectangle_reads_its_jet_as_the_whole_line` does go red with the guard at 4070 removed. But it fails by a stack overflow (SIGABRT), not by the panic its doc describes. Main does the same on such a presentation.

What closes it: reword the doc to say it fails by overflow, or make the unguarded path fail loudly with a typed panic before it recurses.

## Closed (2026-12-26)

1. The sentence is corrected in the four-sites row, and
   `a-presentations-rate-along-a-cell-reads-the-charts-partials-in-world-coordinates-before-the-separators-gradient`
   says what is unmeasured now that a spline quadrant is presented by an
   affine map.
2. The flag was redundant: `certified_lo` and `certified_hi` give NaN for a
   component that does not certify, so its key already differs. The flag is
   gone, and `a_refused_direction_is_not_answered_from_a_certified_ones_reading`
   holds what it was there for.
3. The row, now `a_flat_spline_rectangle_reads_its_jet_on_its_own_line`,
   says in its doc that the unguarded path overflows the stack.
