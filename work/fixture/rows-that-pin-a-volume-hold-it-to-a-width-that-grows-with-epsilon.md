---
id: rows-that-pin-a-volume-hold-it-to-a-width-that-grows-with-epsilon
kind: issue
title: Rows that pin a volume read it at 1024 epsilon, so they hold little at 1e-6 and pay for it at the least epsilon
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`topo::test_support::pinned_resolution` (`crates/topo/src/lib.rs`, with
`pinned_volume` and `pinned_len` over the same length) asks for a volume at
1024·ε of mean boundary displacement. A row that accepts
`|volume − want| ≤ pad + band` is then as sharp as ε makes the pad.

Measured on sixteen unions of a cut square loft and a brick
(`a_brick_through_what_a_cut_took_from_a_loft.rs`, PR 10867):

| ε | width asked for | pad |
|---|---|---|
| 1e-6 | 1.0e-3 m | 2.3e-3 to 1.5e-2 m³ |
| 1e-9 | 1.0e-6 m | 4.7e-6 to 1.2e-5 m³ |
| 1.37e-12 | 1.4e-9 m | 1.0e-7 to 7.6e-7 m³ (nine unions) |

At 1e-6 a body wrong by a hundredth of a cubic metre passes. At the least
ε the row pays for digits that its band does not use: eight of the unions took
660 s and reading their volumes 1716 s, where at 1e-9 it was 109 s and
122 s (one thread on a loaded box, so the ratios are rough).

The door is called on about 970 lines in 441 files, and `pinned_volume` on
about 660 in 357 (a grep, comments and imports left out). Not each is loose:
a planar body's pad is rounding at any width, and some rows bound the pad.

What would settle it: a width stated in metres, the same at every ε, or a
bound on the pad beside each comparison, and a count of the rows whose pad at
1e-6 is wider than what they are there to catch.
