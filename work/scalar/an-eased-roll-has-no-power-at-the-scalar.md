---
id: an-eased-roll-has-no-power-at-the-scalar
kind: issue
title: Real has no power with a non-integer exponent, so a scene's eased roll is raised at f64 and lifted
status: open
opened: 2026-12-23
priority: P3
cost: M
refs: [the-tour-enters-computed-frame-inputs-through-from-computed]
---


Found by `the-tour-builds-its-frames-at-its-scalar`, which moved the tour's frame inputs onto its scalar.

A lofted blade's roll at share `s` of its spine is `roll0 + twist · s^ease`, with `ease` 2.6 (the long leaf) and 1.3 (the sepals): `demos/tour/src/lily.rs`, `blade_stations`. `geom_core::Real` has `powi` and no `powf`, and neither `exp` nor `ln` to spell one from. So the scene forms the share's power at `f64` and lifts that one factor through `from_f64`, marked `owed` to this row. The rest of the roll, and the station's angle and frame, are formed at `S`.

The share and the exponent are both authored, so the factor is the same at every value of the document's unknowns and its zero tangent is true. What is lost is the rounding: an enclosure holds the rounded `f64` power as a point and not an enclosure of the real one. A scene whose exponent were an unknown could not be written at all.

What would discharge it: a power at `Real` for a non-negative base and a real exponent (with the enclosure's rounding, the dual's tangent in both arguments and a node at `Sym`), or a scene that eases by a form `Real` already has.
