---
id: the-leaning-square-corner-pin-is-red-at-1e-6-where-its-whole-body-reads-embedded
kind: issue
title: The box corner leaning square's pin is red at eps 1e-6: the whole body reads Embedded where it pins Budget on 6v1/9v1
status: open
opened: 2026-12-20
priority: P2
cost: E
refs: [two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk, a-corner-of-one-face-whose-edges-meet-at-a-straight-angle-is-read-at-first-order-and-never-decided]
---


## Finding (2026-12-20, EMBED measurement lane)

`sweep::all band_turn_overrun_fillet_model::the_box_corner_leaning_square_reads_its_straight_angle_corner_at_order_two`
(`crates/sweep/tests/band_turn_overrun_fillet_model.rs`) fails on
`origin/main` `faae27bf1b` at `CAD_TOLERANCE_EPS=1e-6` (gate profile,
dev opt-level 1):

```
[0, 1]: the body refuses at 6v1 against 9v1: Embedded
```

It panics at the row's second assertion (≈ line 584). The first, plane
`2v1` against cylinder `12v1` alone `Embedded`, passes. The row passes
at 1e-9 and 1e-12. At 1e-6 the whole body, which the row pins refused on
the depth budget between `6v1` and `9v1`
(`two-faces-sharing-nothing-52-bands-apart-across-a-sliver-arc-are-not-parted-by-the-cell-walk`),
reads `Embedded`. The row builds its lean from the band (`3e-5·z`
degrees), so whether the 52-band gap scales with ε, or the body is
truly parted at 1e-6, is not determined. No GREEN row names this test.
Not bisected.

What a fix needs: decide whether `Embedded` at 1e-6 is right (then the
row pins it per ε), or the whole-body assertion asks something the 1e-6
body does not have.
