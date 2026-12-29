---
id: the-plates-study-calls-each-centres-tolerance-the-spacings
kind: issue
title: The plate's study says ±0.05 mm on the hole spacing, and it is ±0.05 mm on each hole's centre, so ±0.1 mm on the spacing
status: open
opened: 2026-12-26
priority: P3
cost: E
---


The study's variable is `half_spacing`, with a uniform ±0.05 mm. The spacing is
twice it, so it varies by ±0.1 mm, and the certified worst case says so: the web
falls by 0.10 + 0.03 + 0.03 mm to 0.440 mm. The words say ±0.05 mm on the
SPACING:

- `demos/tour/src/plate.rs`, the doc of `SPACING_HALF_WIDTH` and the comment on
  its declaration;
- `demos/tour/src/mcplate.rs`, its module doc and the density sheet's caption
  ("study: hole spacing 3.10 mm ±0.05 mm (uniform)").

A reader who checks the sheet's web range against its caption finds them apart.
`tolerance.rs` says "each hole's centre". Say it so in the other two, rename the
constant, and take the sheet's new pin (`demos/tour/tests/mcplate.rs`). It was
left out of the change that found it because another lane held `plate.rs`.

`plate.rs` also names the two studies "stop 1" (the doc of `real_study`) and
"stop 2" (the comment on the radii's declaration). `tolerance.rs` calls them the
shop study and the jig study.
