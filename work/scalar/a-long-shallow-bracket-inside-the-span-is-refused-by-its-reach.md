---
id: a-long-shallow-bracket-inside-the-span-is-refused-by-its-reach
kind: issue
title: a long shallow bracket lying wholly inside the span is refused by its reach: the end reading holds every candidate to the chord less the bracket's arc
status: open
opened: 2026-12-14
priority: P2
cost: M
refs: [9147]
---


Filed by the composite-enclosure unit (PR 9147, F1), 2026-12-14.

**What refuses.** A ring-composite crossing that the walk poses
shallow is placed in a band bracket. The bracket's ends are the
residual's signs decided past the band, so it is about
`escalate ÷ sine` long on each side of the root. `cross::place` and
`cross::own_place` then read every candidate against the span's ends
through `clear_of_ends` (`crates/geom-brep/src/curve_face/cross.rs`).
That function reads `Along::decide_every`: the chord from the
proposed point to each end, plus or minus the bracket's arc. A bracket
whose arc is longer than the chord to an end is not cleared there,
even though every candidate in it lies strictly inside the span. The
answer is `Unsettled(Reach)` (`every_candidates`, `PlaceWhy::Reach`).

**Measured** (`composite::enclosure_rows`):
- **Torus 100 m × 0.1 m**, a cubic leaving its outer equator at sine
  `10⁻³`, at ε `10⁻⁶` (f64). The band bracket is (0.159, 0.561) of the
  span (0, 1), about 40% of it. Its arc, about 0.4 of the segment's
  length, exceeds the chord to the start, about 0.37 of it, so the
  table refuses `Reach` over the bracket.
  `a_crossings_bracket_encloses_the_models_root` accepts that refusal
  (`long_band_bracket_refuses_reach`).
- **Cylinder 1 km**, a straight cubic at sine `10⁻⁵`, at the default
  ε (f64). The band bracket is (0.167, 0.568) of a 5 mm span, and the
  table refuses `Reach` the same way.
  `the_shallow_fixtures_hold_the_models_root` lists it as refusing.

The refusal is conservative and typed, not a wrong answer. It costs an
answer on every shallow crossing whose bracket reaches past its
distance to an end.

**The question.** How should a reader decide that every candidate of a
long bracket stands inside the span?
- Reading the bracket's two ends against the span's by parameter
  (`Span::place_param` at each) is a parameter comparison. The end rule
  is a reading of distance to the end's point, and a carrier can come
  back near its own end inside the span. Whether such a parameter
  reading is sound, and where it is not, is this row's work to settle.
- Distance bounds over the bracket (a clearance of the span's end
  points from the carrier over `[lo, hi]`) are the other reading to
  weigh.

What answers is decided here, not assumed from either reading.

*2026-12-14, read against the leg-reach unit* (work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md). That unit reads a kept crossing along a region leg, and the leg's section side, with the bracket's arc as its reach. It does not touch the end rule this row is about (`clear_of_ends`, `Along::decide_every`, `crates/geom-brep/src/curve_face/cross.rs`), so this row stands whole. What changes is downstream: a shallow crossing the end rule does clear now reaches a region leg, where it is decided where its reach clears the leg's start, end and section, and set aside in band otherwise, instead of being blocked as a stretch.

## 2026-12-21: PR 9688 deletes `own_place`

SPLICE's `one-owner-of-an-end` (PR 9688) deletes `cross::own_place`: no reader re-places a root that the end rule gave an end. `cross::place` and `clear_of_ends`, the reading this row is about, are unchanged and still read every candidate against the span's ends.
