---
id: a-straddles-ending-offers-no-tolerance-at-f64
kind: issue
title: A straddle's ending offers no tolerance at f64: Shows::Unresolved, subdivide the parameter box, where a looser band cures it
status: open
opened: 2026-12-14
priority: P3
---

Filed by the unit that places a kept crossing along a leg with its reach (PR 9241, `work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md`), 2026-12-14, beside `work/scalar/the-crossing-reach-left-second-homes.md`. MEASURED on its worked example (`crates/topo/src/ruled_region_rows.rs`, `a_straddles_refusal_reads_as_a_point_too_close_to_the_boundary`): a straddle at `f64` (`geom_core::solved::decide_reaching_signed` → `k_stats::straddle`), the leg's end read at `−1.5e-5` and `+2.5e-5` against the band `(1e-9, 1e-8)`.

Its margin is the hull of the two bounds, which spans zero, so `MarginDiag::shows` reads it `Shows::Unresolved` (`crates/geom-core/src/predicate.rs`), and `Indeterminate::reading` puts the subdivide lever first: `Indeterminate::ending` renders "Recourse: subdivide the parameter box for a tighter enclosure, or …", and the diagnostic's `Display` carries the same. Two things are wrong with that at `f64`:

- there is no parameter box: the two bounds are rounded readings of one quantity about a candidate, and no enclosure narrows;
- no tolerance is offered, although a tolerance does move it: a looser band whose zero holds the reach turns the straddle into a decision. A straddle is a reading over a reach longer than the band (`RayFault::InBand`'s third kind), which only a looser band or a finer parametrization moves.

What the ending should offer for that kind (a band that holds the reach, sized from the straddle's own two bounds) is this row's question. The user-facing side of the same text (the face, not the edge, named; "undecided at this ε") is `work/oneround/a-straddles-refusal-text-offers-a-box-and-names-the-face.md`.
