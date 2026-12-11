# The lane's measurement: the ellipse door on nearly closed rings

Received 22:59Z on 2026-12-11 from the conic-distance-walk lane. These are the
lane's figures (its claims), from probe `2ea0de4dc`, rows under
`analysis/oneround/conic-distance-walk/round7/` on the probe branch. Battery v3
is battery v2 plus two tori: 3,426 rows; `v3_round.tsv` holds the sums' rounding.

Shapes added: R 495 / r 494.99 ((R+r)/(R−r) = 99,000; R 1000 / r 999.99 would
put the ring past the 1 km box, so this is the largest the box holds; near
placement only) and R 10 / r 9.9999 (ratio 2e5).

Rounding of the interpolated Σk⁴Aₖ against double-double, times a starting
piece's w⁴/24, over the cofactor's sampled floor, in u·1000 m (the admission
floor is 16), near placement, every winding / Villarceau-like / stand-off row
of each shape:

- **Built** (16 pieces, f64 values and transform).
  - Circle door: R 10 / 9.9999 ≤ 0.93; R 100 / 99.9 ≤ 0.1; R 300 / 299.99
    ≤ 7.8; R 495 / 494.99 ≤ 13.9 (Villarceau +1e-7; stand-off 12.4). Under the
    floor everywhere, but within 15% of it on the largest ring.
  - Ellipse door: R 10: 2.0–31.6 (past on 4 of 6); R 100: ≤ 2.1; R 300:
    33–180; R 495: 250–500 (all past).
- **(i) The 16 values and the transform in double-double, rounded once:** 0
  against the lane's oracle on every row. The oracle is the same double-double
  computation, so this says the remaining error is the final rounding (relative
  u of Σk⁴Aₖ), nothing that scales with the cancellation.
- **(ii) 32 starting pieces where (R+r)/(R−r) > 1e4** (the w⁴ factor falls
  16×): ellipse door R 300 ≤ 11.2 (under); R 495 15.6–31.3 (still past on 5 of
  6); R 10 ≤ 2.0. Circle door R 495 ≤ 0.87.
- The ratio (R+r)/(R−r) does not order these: R 10 / 9.9999 (ratio 2e5) rounds
  below R 300 / 299.99 (ratio 6e4), since the rounding is absolute and grows
  with the ring's size too; size × ratio orders them.

Verdicts, by position, against remedy two as built: (i) and (ii) change no row
(answered → refused 0, refused → answered 0); every answer of all three is
placed within ε (2,201). So on this battery no answer rests on a past-floor sum
in a way the sum's error changes.

Cost per reader call, ellipse door on the closed rings: median 44–51 µs built,
46–50 µs (i), 44–51 µs (ii); max 75 / 76 / 72 µs.

Remedy two on the new shapes (three ε; near only for R 495):

| shape | along | Villarceau-like | winding | winding ellipses | stand-off |
|---|---|---|---|---|---|
| R 10 / 9.9999, answered / refused | 65 / 43 | 32 / 4 | 71 / 37 | 26 / 10 | 6 / 0 |
| R 495 / 494.99, answered / refused | 24 / 30 | 16 / 2 | 26 / 28 | 10 / 8 | 6 / 0 |

The distance walk as built refuses every Villarceau-like row on both (36 and 18).

The lane confirms the recount: on v2 the built walk loses 89 = 71
Villarceau-like + 10 winding + 8 constant stand-off.
