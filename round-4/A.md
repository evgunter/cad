**Designer A: is there a well-posed form of `critical_gap`?**

**Yes, for all three partner kinds, if the question changes slightly.** Today's question is itself ill-posed. Its neighbour is well-posed, and plain `f64` answers it: 0 wrong in 55,946 poses checked against 180-digit references, with no charges and no Interval. I withdraw my round 1–2 recommendation (the Interval sweep). Confidence: line and circle *likely*, cone *likely*. The conditioning is *sure* as measured, not proved.

## Why today's question is ill-posed
It asks how far the nearest *critical value* of the core-to-spine distance D is from a level L (the sum or difference of the tube radii). Critical points appear and vanish in pairs, so that answer jumps.

Measured pose (cone, ε = 1e-6):
- core: c = (0,0,0), a = (0.24102895447655484, −0.9471942072892018, −0.21149037042314633), u = (0.1642102622448993, 0.25457473485328513, −0.9530092833481955), R = 86.92575082994401
- cone: apex (33.974865290080686, 4.27375316383058, 10.754642600084326), axis (−0.1296384985198037, −0.4086937640122505, −0.9034175485117775), half-angle 0.5671607207112704
- level r = 51.29940460283284

Moving the inputs by about 1e-15 relative takes the critical gap from 12 ε to 48 **metres**. No formula, and no Interval evaluation, fixes that. It is the "answer itself moves" pose you asked for, but it counts against today's question, not against every question.

## The well-posed question
**How far must the partner be shifted to make the pair tangent?** It is a length in metres:

s = min over the core angle φ and the branches of √(a² + (n − L)²)

- **a (skew):** the part of the offset (core point to foot) that lies along the core, `q·p′ / |pull|`. "Pull" is how fast `q·p′` changes per metre of shift, including the foot's swing round the partner's axis.
- **n:** the rest of the offset, √(D² − a²). For a cone, n is |g| and a is the angle levered at R.

The verdict is Tangent at s ≤ ε, Transverse at s ≥ 10ε, undecided between.

Today's monotone test already reads nearly this, but divides `G′` by 2D where the lever is 2|pull|. That is the R/D blow-up.

**Conditioning.** Inputs moved randomly by 1e-15 relative, re-solved at high precision, 2,399 poses. Movement per unit of coordinate rounding (rounding × coordinate size):

| | line | circle | cone |
|---|---|---|---|
| shift s, worst | 4.3 | 6.4 | 4.0 |
| today's critical gap, worst | 1.4e14 | 4.6e13 | 4.0e14 |

The admission rule allows 16.

## What I built
Today's sweep, still generic over `T: Decide`, with these changes:
1. The slope test divides by the pull, not by D. The circle's slope is built from the short offset, not from two large cancelling terms.
2. A cell is cleared by skew only if the computed sign of `G′` agrees at its middle and both ends.
3. On a sign change it goes to the root and reads D there.
4. Where the core crosses the partner's axis, it tests directly whether any foot azimuth can be critical.
5. Cells are walked widest first.

**Item 2 is essential.** Where the spines run nearly parallel at a distance, the skew's *direction* is all rounding noise. Without the sign check, neighbouring cells each looked clear and the root fell between them: 51 wrong of 1,200 around one such pose, 0 with it.

## Results
**The three known poses** (all three wrong in plain `f64` with today's sweep):

| pose | true gap | today | new form |
|---|---|---|---|
| `0x07fd…` | 49 ε | undecided | transverse (right) |
| `0xadbc…` | 9.3 ε | undecided | undecided (right) |
| square wall, seed 2 | 4.6 ε | undecided | undecided (right) |

**Broad search**, 42,746 poses: along-tangent, generic, nearly merging, crossing cores, core on the partner's axis, near-parallel; equal and near-equal radii; L near zero; centres to 500 m; ε = 1e-6, 1e-9, 1e-12. Counts are today / new:

| | line (13,499) | circle (17,998) | cone (11,249) |
|---|---|---|---|
| wrong | 0 / 0 | 0 / 0 | 0 / 0 |
| undecided, s > 10ε | 59 / 19 | 586 / 207 | 496 / 186 |
| undecided, s > 20ε | 10 / 0 | 273 / 6 | 290 / 7 |
| tangent (gap < ε) but refused | 469 / 0 | 619 / 0 | 385 / 0 |

- "Wrong" means transverse with a critical gap under 10ε, or tangent with s over ε.
- Today's sweep without its charges gets 186 wrong here (28 line, 158 circle).
- The new form's undecided cases stop at 21.9 ε. Those past 20 ε all have the core almost on the partner's axis.
- A further 12,000 near-parallel poses (line and circle) and the 1,200 above: 0 wrong, 0 undecided past the band.

**Real workload** (`square_search`, 8 seeds, ε = 1e-12, 6,720 sweeps): every definite answer is unchanged. Undecided falls from 144 to 111. All 5 `ct_critical_gap` mismatches are gone. The other 10 are `section_torus_square_wall_fold_half`, a different site, so 6 of the 8 seeds still fail on it.

**Cost:**
- Real workload: median 57 → 43 µs, mean 368 → 171 µs, worst 38 → 36 ms.
- Hard synthetic poses: median 2–4 times lower, mean about the same (0.8–1.4×), worst case up to about 2 times higher.

## What changes for callers
- **"Tangent" gets wider.** In 438 of the 42,746 poses the new form says tangent where the critical gap is over ε. All are nearly merging critical points, and a shift under ε makes them tangent. Today refuses every one.
- **One test's expected answer changes.** `a_torus_tangent_inside_the_tube_along_a_tube_circle_refuses_at_the_gap` now gets Tangent. The pair *is* tangent, along a whole circle. The caller would list one tangent loop with winds `[false, false]`, and **I have not checked that those winds are right for that circle**. Settle this before landing, or keep refusing there.
- The other 27 tests in `torus_gap`, `cone_torus_pose` and `tori_coincide` pass at all three ε, including one that fails today at 1e-6.

## What I am unsure of
- **The search found bugs as I went.** Four versions gave wrong answers before this one: a cancelling slope, a double-counted offset at crossings, a wrong bound on the partner's axis, and the missing sign check. The repo's own row caught the second, not my search. The last fix has had 55,946 poses. I would want B, or a reviewer, to attack it.
- **One known gap in the argument:** a double root with no sign change, in the near-parallel regime, could hide under the noise that item 2 handles. I did not find such a pose.
- **Only `f64` was run.** The code compiles generically, but Interval, `Sym`, `Probe` and `Dual` are untested in this form.
- I ran no other suites with it, and did not check whether the wording "critical gap" is ratified anywhere.

## Recommendation
Take this form at every scalar and drop the Interval route for this site. Ev's decision is the question itself: "within ε of being tangent" in place of "has a critical value within ε of a level".

Nothing is pushed and my tree is clean. The probe diff is 24 KB, in my container only; I can send it here if you want it.
