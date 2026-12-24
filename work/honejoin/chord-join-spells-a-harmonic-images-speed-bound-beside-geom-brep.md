---
id: chord-join-spells-a-harmonic-images-speed-bound-beside-geom-brep
kind: issue
title: chord_join spells a harmonic chart image's v speed bound (√(pa²+pb²) + |pl|) beside geom_brep's Pcurve::speed_bound
status: closed
opened: 2026-12-02
closed: 2026-12-24
priority: P2
cost: C
---

## Finding

Found by EMBEDCHART's `embedchart/chart-image` sweep (2026-12-02) for a
chart image's closed forms spelled outside `geom_brep`.

`crates/topo/src/chord_join.rs` (the cylinder section's `v_var`, near
`harmonic_form_of`) bounds a harmonic image's `v` variation over a span
as `(√(pa.y² + pb.y²) + |pl.y|)·|t1 − t0|`, its norm "spelled as
`geom_brep::harmonic` spells it, whose helpers are crate-private". That
sup is `geom_brep`'s `Pcurve::speed_bound` harmonic arm
(`pcurve_cache/speed.rs`, `harmonic_speeds`), which is `f64`-only while
`chord_join` reads at a generic scalar; and `Pcurve::rate_box` (the
signed rate over a piece, at every scalar, added by that unit) now holds
the same derivative's enclosure.

Two spellings of one quantity (`work/README.md`'s P1 shape), each sound
alone; nothing reads wrong today. The `topo-v-var` mutant site pins
`chord_join`'s.

## What a fix needs

`chord_join` reading the image's rate through `geom_brep`
(`Pcurve::rate_box`'s magnitude over the span, or a generic-scalar door
for `speed_bound`), and the `topo-v-var` mutant re-pointed there.

## Closed (2026-12-24, tracker clean-up): merged into `a-chart-images-speed-is-spelled-again-in-chord-join-and-props-spiric`

That row's first bullet is this finding. The door to read through is carried there.
