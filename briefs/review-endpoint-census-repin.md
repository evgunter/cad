# Review: endpoint-census re-pin, plus the unasked reads in the corner stop (PR 8539)

PR: https://github.com/evgunter/cad/pull/8539, branch `embedchart/endpoint-census-repin`. Freeze on the head you start at and say which.
Discipline: `briefs/review-common.md` on `embedchart/briefs` binds.
Row: `work/embedchart/main-red-the-endpoint-census-reads-clearance-at-71-and-injective-at-294-and-95.md` (closed in the PR).

## Claims to test

1. **The 99→95 drop in `injective.rs` asks lost no check.** `corner_cut`'s ask was hoisted into `chart_corners` at the value's mint, so only `[Some, Some]` corners pass. Verify by inspection that every corner_cut input is now minted asked.
2. **PR 8377's corner stop decided on unasked readings, and the PR fixes three sites.**
   - `strip_empty`, via `PastVertex::off_strip`.
   - `plane_reading`: an `Interval::from_bounds((lo-o).lo(), (hi-o).hi())` laundering rebuild, replaced by `bounds(lo-o, hi-o)`.
   - `corner_extreme`: the exact-zero step, the end hull, and the off-plane `iso.at`, via `PastVertex::places_line` and an iso filter.
   - Check each fix is a refusal on a value that does not certify, so certified values behave as before.
   - Check no unasked read remains in that path: `PastVertex::*`, `stops_by`, `Along::stops`, `corner_extreme`.
   - Is the remaining read in `corner_extreme` (the convexity product) truly of certified directions?
3. **The roster notes are accurate.** Every new read is dispositioned by its class, and the counts (71, 20) and (317, 100) match the tree at the head.
4. **"No verdict can move toward Embedded."** True, but a new refusal can move Embedded → Refused. The lane did NOT run the census door, the fat bar, the tie bar or the tour walk.
   - Measure the corner-stop witnesses at least: the fat corner bar and the tie bar (the PR 8377 and PR 8450 measure branches name the asks).
   - Also the cylinder-window rows, and the sweep rows that 8377 pinned.
   - Report any Embedded → Refused.
5. **Mutants.** The lane lists one red row per dropped ask, and admits `corner_extreme`'s off-plane `iso.at` ask has none, since Iso is minted only under certified_lift. Is that argument right?
6. **The sweep for laundering rebuilds** (`from_bounds` with `.lo()`/`.hi()` arguments): spot-check it, including other files' helpers.

## Coupling

PR 8450 (`embedchart/square-run-t`) edits the same corner-stop code: it reverted its part 2 in `corner_extreme`/`stops_by`. Note any semantic conflict between the two branches.

Do not merge. Push probes to `embedchart/endpoint-census-repin-review`. Report via send_message to "@parent" with a verdict and findings by severity.
