---
id: a-line-line-fillet-near-a-half-turn-carries-the-meets-lever-unread
kind: issue
title: A line × line fillet near a half turn carries the corner's meet lever, and no gate reads it
status: open
opened: 2026-12-18
cost: M
priority: P2
---

The `oneround/fillet-centre` unit's half-turn refusal (`fillet_half_turn`, `crates/profile/src/sugar.rs` `arc_fillet_trims`) reads only an offset-curve crossing, on arc × arc and line × arc. A line × line fillet goes through the closed form instead (`sugar::line_line_fillet_trims`, `crates/profile/src/sugar.rs:256`), and nothing reads its half-turn lever.

Where the corner is derived from two rays (`crates/profile/src/path.rs:5184`, `Line2::meet` on the incoming ray and the arrival), the meet of two nearly opposed lines moves along their bisector by its inputs' rounding over the sine of the opening α, and the fillet moves with it whole: its joints are `r·tan(φ/2)` along each ray from the corner (`sugar.rs:273`). The arc's middle moves by the same amount, a rounding of the anchors over `sin α ≈ 2·cos(sweep/2)`: the arc × arc lever, on the anchors' magnitude rather than the session box. Where the corner is an authored vertex, the closed form moves the middle by a rounding of the directions times `r/(2·cos²(sweep/2))`, and the corner's own rounding moves nothing.

Neither is measured on the crate. The rows near a hairpin that build today are `tests/review_s2.rs`'s `line×line turning` π − 0.05 and π − 0.01.

## Fix

Decide the meet's lever at the half turn as the arc doors decide the crossing's (the session box over `|u₁ + u₂|`, against the run's rounding reach), or say why the closed form is exempt. Ev's yes on PR 9013 (2026-12-19) puts a fillet's centre near a half turn under the rounding reach, as the arc doors read it.
