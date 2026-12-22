---
id: the-vertex-alone-heading-plane-loses-its-bisecting-part-at-a-small-angle
kind: issue
title: planes_through's heading plane at a vertex shared alone is unit(hx - hy), which loses its bisecting part to rounding where the two headings are within about 1.5e-8 of each other
status: open
opened: 2026-12-02
priority: P3
cost: E
---


## Finding

Found by EMBEDCORNER's lane `embedcorner/tangent-pair` (2026-12-02) in
its §5 sweep, a sibling of its fix to `bisector`
(`crates/topo/src/injective.rs`). At a vertex the pair shares alone,
where a face is presented with no corner axes, `planes_through` takes
`n = unit(hx − hy)` for the two headings. Its part along `hx + hy` is
`1 − cos φ` of `φ` the angle between them, gone to rounding below
`φ ≈ 1.5e-8`, so `n` is then normal to one heading and that face's sine
is read zero. `bisector` had the same `a − b` and now reads
`t × (a + b)` there; here there is no `t` to cross with (the plane is
through a point), so the fix is its own: for example the normal to
`hx + hy` in the plane of the two, `(hx − hy)` less its part along
`hx + hy`, computed from `hx·hy`.

No witness reaches it: every vertex-alone pair traced in that unit
had headings far apart, or two corners read by `wedges_apart`.
Measure before reading a refusal as this.
