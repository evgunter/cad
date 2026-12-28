---
id: a-colorblind-safe-stand-in-under-a-state-mark-reads-as-a-body
kind: issue
title: theme: in colorblind-safe, a selected or hovered stand-in cannot be told from a selected or hovered body
status: open
opened: 2026-12-01
priority: P3
design: true
cost: M
---


In the `colorblind-safe` palette (`crates/viewer/src/theme.rs`,
`COLORBLIND_SAFE`), a stand-in under the selection or hover mark cannot
be held apart from a plain body under the same mark. The selection is
mixed at 0.75 and the hover at 0.70, so each leaves only a quarter or
less of what is under it.

`tests/theme.rs`
`a_stand_in_under_a_state_mark_is_told_from_a_body_under_it` holds the
pair for the two neutral palettes only, and names this exception. An
exhaustive search (PR 7925) covered:
- tints on a 15-step sRGB grid;
- strengths 0.5 to 0.9;
- every hue;
- protanopia, deuteranopia and tritanopia, across the shading range.

The best result was a near-black at 0.9, which reaches 0.041 against the
0.06 `MIN_SEPARATION` bar. Today a selected or hovered stand-in in that
palette is told apart only by the hover's words and its reader's tree
row.

Options:
- **Lower the selection and hover strengths** in `COLORBLIND_SAFE`. That
  palette's documented trade-offs (the lightness ladder, the binding
  body/selection pair) would have to be re-derived, and its
  `tests/theme.rs` claims re-measured.
- **A cue for stand-ins that is not a colour**, such as a hatch like the
  held mark's stripes (`gpu.rs` `held_stripe`) or an outline, so that
  the stand-in reads under any state mark in every palette.
