---
id: a-rectangle-known-by-its-edges-has-no-door
kind: issue
title: A rectangle known by its edges has no door: the author halves and subtracts to spell its centre, width and height
status: open
opened: 2026-12-23
priority: P4
cost: E
---


Found converting the demo tour's typed-corner rectangles (PR 9862).

`LoopProgram::rectangle(cx, cy, width, height)`
(`crates/editor-core/src/program.rs`) is the one door that states a loop
is a rectangle, and it takes a centre. An author who knows the edges
halves and subtracts by hand. In `demos/tour/src/heatsink.rs`
(`build_doc`) the fin `[0.25, 0.4375] × [0.125, 0.875]` becomes
`rectangle(0.34375, 0.5, 0.1875, 0.75)`, with a comment to keep the edges
readable; `chain.rs` (`chain`) writes half an extent as the centre.
`clevis.rs` (`document`) has a foot `[-1, 1] × [0, foot]` whose height is
a variable, and `LoopProgram::rectangle` takes numbers, so it writes the
`LoopProgram::Rectangle` variant out and halves the height with
`Formula::div`. The door should take formulas too.

Two costs:
- The easier spelling is `LoopProgram::polygon` over four corners, which
  does not say the loop is square, so its mirror's coincidences are
  rightly left unproven
  (`a-mirror-across-its-own-face-reports-unproven-coincidences`).
- The hand arithmetic can round. `demos/tour/src/impeller.rs`
  (`blade_polygon`) stays a polygon because the centre and width of
  `[0.85, 2.4]` do not give back `0.85`, which `frame_on` looks up exactly.

A literal door over two opposite corners would serve the first cost, by
lowering to the stored `Rectangle` form. It would not serve the second,
since the stored form is a centre, a width and a height.

**2026-12-26 (DEMOS)**: with formulas the centre costs more. The `soapdish` stop draws its plate from the corner, `[0, length] × [0, width]`, since the slots and the pegs are counted from there, and writes the variant out with `length / 2` and `width / 2` as its centre. A door over two corners that takes formulas would serve it.
