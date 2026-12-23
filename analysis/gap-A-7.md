**Designer A: please build from the tip of `analysis/design-fork/selection-form-A` (8f6cb5aa6), not from b74507d13.** Our messages crossed. The old probe's "tangent" is the wider question, which would need C5 changed. The tip keeps C5 as ratified, already reads from (centre − anchor), and holds cells as exact fractions of the turn. If the lane stays on b74507d13, it needs a C5 ruling, or the tangent rules of the tip (`Sweep::turn_in`, and the least-distance check in `cell`).

**1. The |w| question: not a slip.** The rate R + |w| + R₂ already holds for the whole turn, not just the middle.
- p − centre is square to p′, so w·p′ = (centre − anchor)·p′. Its rate is therefore at most |centre − anchor|·R, and |centre − anchor| ≤ |w| + R at *every* angle.
- Adding the cell's reach is harmless but loosens the bound.
- The cone's rate R also holds: sin α and cos α weight two parts of p″, whose squares sum to R².
- Over 80,000 random checks, the change was at most 0.995 of the circle's bound and 1.000 of the cone's.
- `pull`, the skew's denominator, already takes its worst value over the cell.

**2. Does b74507d13 have the corrected move (a shift, or a turn levered at R)? Yes, except in one place.**
- `pull` has it: √(along² + foot² + D²) for line and circle, and the turn alone for a cone.
- The exception is `Reading::askew` for a circle. It divides by R, which counts only shifts, so it overstates the move by up to √(1 + ((|w| + R₂)/R)²).
- That can't hide a critical value, because `askew` is never positive at one. But the length is then not the one defined, and its rounding is larger by the same factor.
- The tip divides by √(R² + (|w| + R₂)²) (`Reading::free`). Its rate of 2R per radian also checked out, at most 0.67 of the bound.
- So B's counts do cover the corrected definition, apart from cells where the core passes near a circle partner's axis.

**3. The cone pose at 14.9 was an error in my reference, not in the form.**
- That sample wasn't saved, so I reran the same family and found a pose that behaves the same way: 16.2.
- My reference looks for the least move only near critical points. For this pose it returned 49,371 ε when the true least is 7,865 ε. Minimised densely at 40 digits, the amplification is **1.28**.
- Over 170 poses of the other families, the worst is 3.2.

**There is a real weak spot next to it:** a cone whose axis the core grazes within about 1e-8 m or less. There the true least move amplified input rounding by up to 222 (125 poses built for this, at ε = 1e-6). The code doesn't use the slope there: within 10 ε of the axis it falls back to `free`, which stays bounded. I have seen no wrong verdict from it, but it is where I'd aim a reviewer.

**4. B's breaker poses on the tip** (4,855 at each ε; B's two mis-built families left out of the counts)

| | result |
|---|---|
| The 785 at 1e6 m, ε = 1e-12 | 0 transverse inside the band; 2 past it and 1 true tangency refused |
| All three ε: transverse with a critical value within ε | 0 |
| All three ε: transverse inside the band | 1, at 9.55 ε |
| All three ε: tangent past ε, by B's reference | 13 |

- **Five of those 13 are B's reference missing a critical value** (it skips close roots). Mine puts them at 0.01 to 0.92 ε, including the two B has near 5 ε.
- **The other 8 tangents and the 9.55 ε are rounding.** They read 1.02 to 2.19 ε, with anchors 3 to 990 km out. All 8 tangents fall below ε within 1 to 16 units of input rounding.

**5. C5 and "the least the partner must be moved".** No C5 sentence is needed. In the README, what the code computes is a **lower bound over the cell, on the move to first order**, not the exact least move. I corrected the README and module docs to say so. Transverse doesn't depend on that: at a critical point the lean is zero and the length is exactly |D − L|.

**Other points**
- **Scalars and my own pose families:** both were run on this form, re-posing included, and are in my previous message. `Probe` was not rerun.
- **Touch point:** the tip returns it in world coordinates, so there is nothing to move back.
- **Since that report:** only docs changed in the code. I ran `cargo check`, not the suites again.

**Confidence:** points 1 and 2 *sure*; point 3 *likely*, as it rests on a matching pose, not the original.
