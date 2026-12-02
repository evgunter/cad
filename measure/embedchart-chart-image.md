# embedchart/chart-image: the witnesses through the census door

MEASUREMENT ONLY, never merged. Both trees carry the same door
(`TMP_GATE`: every solid finished at rest asked `clearance::embedded`, strict,
depth 40, 65,536 pairs, the verdict printed; each refusal's site and depth).

- **before**: `origin/main` `43b282b24` with the door.
- **after**: `embedchart/chart-image` `ea6bb2dfc` (on `43b282b24`) with the
  door, plus two prints for the diagnostic (`TMPPAST`: `present_curved`'s
  refusal of a run past the vertex for a row not defined there; `TMPNOFORM`).

Build: dev profile, `CARGO_PROFILE_DEV_OPT_LEVEL=1`; each test alone,
`--exact --nocapture --test-threads=1`, the test binary run directly. f64
asks throughout. Per-test summaries: `before/`, `after/`.

| witness | before E/R | after E/R | what moved |
|---|---|---|---|
| sf2b wedge (cavity) | 12/4 | 12/4 | cap × cone across hyperbola `17v1`: depth 0 → depth 8, still `Departure` |
| shell7 frustum (cavity) | 2/3 | 2/3 | the same pair: depth 0 → depth 6 |
| spline section row | 4/2 | 4/2 | ∪ ring `13v1`: depth 0 → `Budget(Depth)` at 40 (300 s); ∩ `11v1`: depth 0 → depth 4 |
| germ fat bar | 25/240 | 25/240 | 172 of 240 from depth-0 `Uncertified` to `Budget(Depth)` at 40 |
| germ chord across the hole | 2/1 | 2/1 | depth 12 → `Budget(Depth)` |
| donuts, tie, ring sits, every loop, ring stored, torus wall, ringed | unchanged counts | | refusals move deeper (plane side presented, torus side stuck) |
| a ring on a cone face, split rulings | unchanged | | unchanged |

No verdict moved from `Crosses` or a refusal to `Embedded`.

**The cavities' exit** (`after/wedge-past.txt`): every refusal is the cone
face `9v1`'s corner at the hyperbola `17v1` (a projected spline row) and a
rim, read `Reading::Curve` through the vertex, which runs the curve past its
end. The row is not defined there (`Pcurve::extends_past_span`), so
`present_curved` refuses it `Structural`. The trace's probe read the spline
carrier's end-span polynomial past its domain; that is not adopted (an open
design question, reported on the PR).

Timings (after ran beside a build, so the factor is an upper estimate): fat
bar 16 s → 152 s, spline row 29 s → 332 s, donuts 36 s → 129 s: refusals
that were typed at depth 0 now walk to the depth budget.
