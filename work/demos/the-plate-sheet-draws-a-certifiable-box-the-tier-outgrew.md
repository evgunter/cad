---
id: the-plate-sheet-draws-a-certifiable-box-the-tier-outgrew
kind: issue
title: The plate's CERTIFIABLE_FRACTION still reads 7.81e-7 of the study, while tolerance.rs measures the widest whole-certifying box at 0.2631 of it
status: closed
opened: 2026-10-03
priority: P1
cost: E
closed: 2026-12-26
branch: demos/clearance-and-range
---



Found by SHOW's `the-plate-document-never-cuts-its-holes`.

`demos/tour/src/plate.rs` `CERTIFIABLE_FRACTION` is `7.81e-7` ("`7.81e2 · ε`",
"MEASURED by `crate::tolerance`"), and `demos/tour/src/mcplate.rs`
draws it to scale and prints it on the plate-density sheet ("the
widest box that certifies THIS plate whole is 7.81e-7 of the study");
`demos/README.md`'s `renders-mc/plate-density.svg` section repeats it.
`demos/tour/src/tolerance.rs`'s module header and stop-1 narration say
the widest whole-certifying box is 0.2368 / 0.2631 / 0.2631 of the
study at ε = 1e-6 / 1e-9 / 1e-12 since M10-10's amendment A1, and that
`7.81e2·ε` was the pre-M10-10 figure. Nothing asserts the constant
against a drive, so the sheet's certified sliver is a number the tier
outgrew, and the sheet's "a picture cannot show it" caption no longer
holds at a quarter of the study.

Re-measure (the whole-box ceiling at the default ε, as the header's
numbers were), re-derive the sheet's certified panel and caption from
it, and pin the constant to a drive so it cannot drift again.

Moved from `work/issues/` to `work/tier/` on 2026-11-03, when the `work/issues/` bucket was retired (Ev's direction, in chat); id and body unchanged.

- 2026-12-23 — P1, from P3: the committed sheet states a figure that is
  false by more than five orders of magnitude, and `demos/README.md` has
  to say so.

**2026-12-24 (tracker clean-up):** The true figure has moved again: the plate certifies whole up to its real flip, 0.625 of the study (`m10_10_the_plates_ceiling_is_the_flip`, `crates/editor-core/tests/m10_10_pins_interval.rs`). So `tolerance.rs`'s header and stop-1 narration (0.2368 and 0.2631) are stale too, beside `plate.rs`'s `CERTIFIABLE_FRACTION`. That test already drives the ceiling, so the constant can be pinned to it.

## Read 2026-12-26 (nothing run)

Where the constant reaches the sheet: `demos/tour/src/mcplate.rs` reads `CERTIFIABLE_FRACTION` three times, twice as a width in pixels (`certified_px`) and once in the "CERTIFIED: exact over a box" caption, and its module header repeats `7.81e-7` as text. Changing the constant moves the drawing and the caption's number, but not the header.
`m10_10_the_plates_ceiling_is_the_flip` does not measure one ceiling. It checks that nothing is over the band at `s = (1e-4 - 20ε)/1.6e-4`, and that only the web assertion is at `s = max(0.63, (1e-4 + 3ε)/1.6e-4)`. The 0.625 itself is arithmetic in that test: `1e-4/1.6e-4`, the web margin over its range.
It drives `crate::m10_7_plate::plate`, a test module of `editor-core`, not the tour's `plate.rs` document. So the tour's constant can only be pinned to it by value; a pin on the tour's own document needs a drive in the tour.

## Closed

Measured again at the default ε with one-leaf drives: 0.625008 of the study
certifies whole and 0.625009 does not. The plate certifies up to its real
flip, and a bound holds up to ε short of it, so the figure is the flip's own,
0.625. `CERTIFIABLE_FRACTION` is now derived, as `(WEB − WEB_BOUND) /
WEB_SWING`, and `tolerance::ceiling` drives the box at it and the box 3ε of
web past it, in `demo-tour certified`. The sheet draws where the two walls may
stand over that box, and its caption, `tolerance.rs`'s header and narration
and `demos/README.md` say 0.625.
