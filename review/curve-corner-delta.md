# Review B, delta: PR 8028 fix pass `5b8a24096b` (head `bd69e9cedb`) over `8fd9ded998`

**Verdict: APPROVE.** The fix pass closes MAJOR-1, MINOR-1 and MINOR-2. Every claim checked by execution holds. The one gap: on my seeds the fuzzer catches the dropped `apart` guard less often than its doc says (NOTE-1). That costs nothing, because a fixed row still catches that mutant every time.

## Executed

On a worktree at `bd69e9cedb`, I re-applied my three mutant switches (`MUT_NOMONO`, `MUT_SHORTREACH`, `MUT_NOAPART`) and my probe (`review_probe_corners_of_two_curves`). I made a release build of `topo --lib` and ran:
- the probe at both seeds;
- `injective::` with each mutant (262 rows, excluding the probe and the fuzzer);
- `corners_of_two_conics_are_read_as_their_loops_at_random` with `CAD_FUZZ_SEED` set to 1, 2 and 3, with no mutant and with each mutant.

## Claims

1. **The refactor changed no reading: HOLDS.**
   - Seed A: 1045 presentations, 0 violations.
   - Seed B: 1892 presentations, 0 violations.
   - Both counts are exactly the old head's, on the same faces and cells.
2. **The mutants are red on the suite: HOLDS.**
   - `NOMONO` turns `a_curved_next_edge_leaving_against_the_run_is_not_read` and `a_curved_next_edge_running_back_on_both_axes_is_structural` red.
   - `SHORTREACH` turns `a_curved_next_edges_reach_is_read_to_the_columns_far_end` red.
   - `NOAPART` turns `a_curved_next_edge_that_comes_back_into_r` red.
   - With no mutant, all 262 rows pass.

   Fuzzer results by seed (1 / 2 / 3):

   | run | seed 1 | seed 2 | seed 3 |
   |---|---|---|---|
   | no mutant | pass | pass | pass |
   | `NOMONO` | 8 misread | 5 misread | 25 misread |
   | `SHORTREACH` | 28 misread | 32 misread | 33 misread |
   | `NOAPART` | pass | **3 misread** | pass |

   So the fuzzer catches `NOAPART` at one seed of three here. The lane's message says the same ("passes NOAPART on one of three"), and `comes_back_into_r` is red every time, so the table reproduces.
   - **The `SHORTREACH` row is pinned as presented-and-correct, and that is right.** The head presents that cell from at least one edge, my probe reads it correctly at the head (seed B, 0 violations), and under the mutant the same cell has columns of R the run never crosses. Pinning it "unread" would have been wrong.
3. **The shared helpers compute the same thing at both callers: HOLDS**, by inspection plus claim 1's identical counts.
   - `halved` is the old loop: the same `mid_param` midpoint and the same break and `NARROW` cap. Both `curve_onward` directions map onto it, `.1` with `!past` from the start and `.0` with `past` from the end.
   - `advance` drops the old `away` factor and flips `wanted` instead (`onward == from_start`). Its sign is equal on every input. It now multiplies the width and the lever as separate enclosures rather than one rounded `f64` product, which is ulps wider. That does not move the sign.
   - `sliced` takes `from_bounds(min, max)` for either order, as both old copies did.
   - `run_reach` no longer filters unbounded runs inside `curve_onward`. An unbounded or NaN reach now reaches `apart`, where `hi < rb.0 || rb.1 < lo` is false, so it refuses as before. A one-sided infinite reach that is still apart is a true enclosure, so it stays sound.
   - **Mapping the other runs to the nearest copy is sound.** `nearest` is `wrap` by whole turns, the same map the curve's own `others` get, and `apart` also tries ±1 turn. On the only charts `reading` admits, the plane's with no periodic axis, it is the identity.
4. **The fuzzer is a sound oracle: HOLDS.**
   - It decides membership by the parity of crossings beyond the point on the unbounded column line. On a simple loop (which `simple_loop` enforces) that equals my test, winding number ≠ 0.
   - It uses the same face rule (interior where the area is > 0) and the same "exactly one crossing of the column inside R" requirement. A side my winding test would reject cannot pass it, except by sampling.
   - Its weaknesses are sampling only. It samples 31 columns × 31 points where my probe sampled 61 × 61.
   - The half-open count `(a.0 == c && b.0 != c)` miscounts a polyline vertex that lands exactly on the column line at a tangency. With random column positions that has measure zero.

## Findings

- **NOTE-1:** The fuzzer doc says the dropped-`apart` mutant fails "at two seeds of three". At seeds 1–3 it failed at one. That liveness is seed-specific, and the pin that does not depend on a seed is `comes_back_into_r`. A seed-independent phrasing would be accurate.
- **NOTE-2:** `run_reach`'s unbounded case is now refused by `apart` rather than typed `Local` inside `curve_onward`. The outcome is the same (`None`, then `Local`); only the site moved, and nothing states it.
- **Style (likely):** `Graph::run: Option<Option<f64>>` encodes three states: no run, a curve's run, and a line's run with its share. An enum would name them.

The mutant switches and probe stay on this branch only (never to merge).
