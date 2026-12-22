# Review r1 of PR #9479

Frozen head `57d6bcaca0` (the PR's head is still that). Merge base `3ca3f2c139`.

## Verdict: CHANGES-NEEDED

One MAJOR: the head turns a main-green `sweep` test red, and the PR body does not say so. I could not falsify the placement itself (`SphereChain`, `places_off`, the door composition): no wrong placement in about 125,000 probed stations.

## Findings

### 1. MAJOR — the closed-end fallback turns `a_revolved_ball_holds_only_after_it_splits` red (DEMONSTRATED)

- **Where:** `crates/topo/src/injective.rs:4648` (the `[mid, lo, hi]` station), against `crates/sweep/tests/self_intersection_proves_injectivity.rs:696` (`assert!(report.receipt.splits > 0)`).
- **Evidence:**

| Tree | ε | Result | Run |
|---|---|---|---|
| frozen head (PR's own closure) | default | red, 8798 pass / 1 fail | 49933171965 |
| head + diagnostics | default | red | 51152025910 |
| head + diagnostics | 1e-12 | red | 51154021047 |
| head, fallback dropped (`[mid]` only) | default | green | 51152033065 |
| head, topo sources at merge base | default | green | 51152040101 |
| head, topo sources at merge base | 1e-12 | green | 51154029378 |

- **What happens:** the two-lunes ball's pair `1v3`/`2v1` is now certified at the root with `splits: 0, certified: 1`. Both root cells are the whole chart `[−5e−324, 6.283185307179587] × [∓π/2]`. The `k = 1` column is `[6.283185307179585, 6.283185307179586)`: its middle rounds onto the open end, so the new fallback reads it at `lo`. The door says `OnEdge(1v1)` and lune a's chart places it off. The `k = −1` column `(0, 8.9e−16]` is placed off lune b by its chart.
- **Is the certificate wrong?** I read it as correct under P (BY INSPECTION): each station is an ulp outside the face's own rows, and the two lunes do meet only on their meridians and poles. So this is the PR's reading working on a real body, not a wrong `Embedded`.
- **Why it is still MAJOR:**
  - The test's guard ("Red if the lunes hold without a split: one was then read as holding nothing in its own window") no longer discriminates. It has to be re-pointed with its intent kept, not left red or deleted.
  - The github-actions comment on the PR already flags closure red; the body is silent on it.
  - The body's "Unverified" says the unit sets and census cover the fallback. They do not.

### 2. MINOR — eleven soundness-bearing checks have no pin (DEMONSTRATED, runs 51152018197 and 51158382265)

I ran each mutant against all 11 `one_chart_rows` pins (the only direct callers of the chain) and the 5 `one_sphere_steps` pins. The unmutated baseline was green.

| Mutant | Site (`injective.rs` unless noted) | Result |
|---|---|---|
| consecutive links need not meet | `:4972` | survives |
| `winding.abs() <= 1` dropped | `:4999` | survives |
| westmost run need not be apart from the others | `:4913` | survives |
| a run with net crossing 0 skipped, not declined | `:4892` | survives |
| pole-band check on the station dropped | `:4855` | survives |
| halving disabled entirely | `:4951` | survives |
| halving order swapped | `:4959` | survives |
| `row.reverse()` for a backward use dropped | `:4773` | survives |
| `closes` check dropped | `:4712` | survives |
| a box whose top edge is the station's latitude read as Below | `:4805` | survives |
| the other face's chain and boundary consulted | `clearance.rs:3478-3482` | survives |
| fallback's `lo` arm dropped | `:4648` | survives |
| fallback's `hi` arm dropped | `:4648` | red (`a_station_outside_…`) |
| door `In` sent to the chart | `clearance.rs:3476` | red (`overlapping_faces_…`) |
| entry/exit joints not swapped for a backward use | `:4720` | red (three new pins) |

- **Root cause:** every positive pin uses the untilted lune's six-box coordinate-line chain. No pin exercises the closed-form path (the 64-piece cut, the reverse, the halving).
- **That path is live:** on the tilted lunes, 720 and 702 near-row stations are placed with halving and none without (run 51154484421).
- **The `lo` arm** is the one the witnesses' `u = −5e−324` column and the ball's `k = 1` column take. Its pin, `a_column_one_float_wide_is_read_at_its_closed_end`, was added in `6fb4c3c58b` and deleted in `081168ce88`.
- **The chain-side swap** survives because the witness-analog pin asserts `off(a) || off(b)` only.

The body's "Every mutant goes red" is true of its own six.

### 3. MINOR — the premise is stated as P, but the reading leans on more (BY INSPECTION)

- `injective.rs:4823-4826` and the body's "Given P" call P "the chart region its outer loop's lift bounds".
- `sphere_pole_slivers`' P (docs above `:4231`) says the opposite: "P does not ask that the region be its outer loop's bounded side".
- What the chain actually needs beyond 9355's P:
  - no ring (checked: `outer` is `None`);
  - a lift that closes (checked);
  - the loop's sense (certified by `runs_ccw`);
  - the face lying on its sense's side of its loop, the region invariant `Boundary::extent`'s docs rest on (#638) (assumed);
  - a simple lifted loop (assumed).
- Step 2's "the face lies on the left of C" holds for `sense = true` only. Every fixture face has `sense = false` (grid probe). The code handles both through `self.ccw`.

So the answer to "does it lean on P further than 9355" is yes, and the text should say so.

### 4. MINOR — the PR body is inaccurate at the frozen head (DEMONSTRATED)

- "Only a test changed since" `6fb4c3c58b`: `57d6bcaca0` changes production code (`:4744-4749`). It is an equivalent spelling and adds no endpoint read, so the census is unaffected.
- "an identical set of 23 failures" for sweep: the base run's summary reads 24 failed (49897076625).
- No mention of the closure red (finding 1).
- The unit-set runs are on `081168ce88`, not the head. I reran them on the head at 1e-12: 24 of 24 green (51154979182). CI `test (kernel)` is green at the head at default ε.

### 5. MINOR — stale text the change left behind (BY INSPECTION)

- `injective.rs:218-220`: "Its station placement is the point door's".
- `clearance.rs:135-136`: "the station's placement by the point door, at the band".
- `chain_parity.rs:1-6`: "the one loop both readers … run". There is now another ray-parity reader outside it.
- `injective.rs:66506`: `a_station_outside_its_column_or_band_refuses` now asserts a read in its column half. The pin still tests what the `inside` mutant named.

No ratified text changes: the diff touches two source files and three `work/` rows. `scripts/work.py lint` passes.

### 6. NOTE — soundness, item by item: not falsified

- **Grid against the door** (DEMONSTRATED, 51152018197): 8 faces, about 11,000 stations each, over the lune, the lune tilted 0.3 and 1.0, a zone, and each one's "rest" face. Zero stations placed off where the door says `In`.
- **Faces that are the far side of a non-winding loop** (both tilted rests, the zone's rest): 0 placed. The sense certificate declines them, as it must.
- **Stations beside closed-form rows** (DEMONSTRATED, 51154484421): 10,752 stations at 1e-4 to 1e-14 from the rows' own points. Zero placed on the side the door calls `In`.
- **Parity across copies and seams:** every copy on the ladder is read, copies off it lie wholly to one side, and an infinite latitude box is never moved (BY INSPECTION).
- **Box edges and corners:** all comparisons are strict; a box holding both coordinates is halved or declines. A West box cannot meet an East box, so the meet check makes every run one-sided (BY INSPECTION). The fine sweep of ±200 steps around both meridians on three copies found nothing bad on the lune (DEMONSTRATED).
- **Poles:** the polar joint box is the hull of both rows' ends, so it holds the polar run.
- **Inner loops and lifts that do not close:** both give no chain.

### 7. NOTE — at ulp scale a face's chart places the shared edge off that face (DEMONSTRATED, 51152018197)

The rest's chart places `u = 0.3` and `u = 1.9` exactly (the lune's stored meridians) off the rest at 14 of 14 probed latitudes. Its own rows sit at `0.29999999999999993` and at a rounded turn copy. This is literal P, and harmless in the composed reader, which asks stations only outside clusters. But `places_off`'s "so `S(q)` is no point of the face" is true only modulo that.

### 8. NOTE — completeness limits not in the docs (DEMONSTRATED)

- A station at a latitude the loop never crosses is never placed: `runs_ccw` finds no run. Zero of the zone's off-side stations near its rims were placed, and 1,305 door-`Out` stations on the 0.3 tilt were not.
- Beside a curved row, nothing closer than about 1e-9 is placed (`CHAIN_HALVINGS = 24`). The witness column works only because a meridian's boxes are ulp-wide in `u`.

### 9. NOTE — "accepts nothing the door refuses" holds

- `In` returns false before the chart is consulted (`clearance.rs:3476`), and the In-to-chart mutant is killed.
- `cell_hulls` still passes only `Out` to `poles` (`clearance.rs:5966`).
- An `OnEdge` or `OnVertex` overridden by the chart loses no crossing: an overlap column is in both regions, so neither chart places it.

### 10. NOTE — certified reads, census and reach

- Every deciding f64 is a certified end (`chart_range`, `turned_by`, `pole_band`) or the caller's station. `cut`, `mid_param` and the ladder are selections (BY INSPECTION).
- The diff adds 0 `.lo()`/`.hi()` sites, so the census pins do not move.
- Slow sets on the frozen head (DEMONSTRATED):
  - sweep (51152350171): 25 failed, which is base's 24 (49897076625) plus exactly the ball test, compared on full job logs.
  - topo (51155274647): the same 6 failures as base (49896962706) and as the PR's earlier run (49913241235).
  - mesh: not rerun.

### 11. NOTE — the new P1 row is fair, with one omission

- Its citations check out (`clearance.rs:3462`, `:3498`; `chart_region.rs:2655`, `:2667`; `a2b3c29250`), and its three candidates cover the fork.
- Missing: the reading is reached by a suite body. The `two_lunes` revolved ball passes `one_sphere_value` and is certified by the chain at the root (finding 1). "The witnesses never reach it" is true of `lunes_poled` only.

### 12. NOTE — process

- The only PR comment is from github-actions; nothing foreign.
- My probe commits carried the session's Fable 5.2 co-author line, not the brief's Opus 5.5 line. The branches are deleted.

## Style

**Questions exercised:** Q1 (prose grep over the diff, plus a search for parallel parity readers and constants), Q2, Q3 (the mutant matrix), Q4, Q5, Q6, Q7. Q8 was not done end to end: `injective.rs` is 66,592 lines. I read `:4160-5000` and `one_sphere_steps` in full, and `clearance.rs`'s `one_sphere` and `one_chart_rows` in full.

- **S1 (Q1, sure)** `injective.rs:4929-5000` against `chain_parity.rs:111`. `SphereChain::winding` is a new ray-parity-over-halved-boxes reader beside `ray_parity_as` (rings and spline trim) and `chart_region`'s `ray_walk`. It has its own stack and its own bounds: `CHAIN_HALVINGS = 24` and `CHAIN_VISITS = 1<<13`, against `PIECE_DEPTH = 52` and `PIECE_VISITS = 1<<14` (`pcurves_rings.rs:71,73`). The row's Owed said "as `pcurves_rings` places a ring". Nothing says why the shared loop was not used.
- **S2 (Q1, sure)** `injective.rs:4728-4778`. This is the third copy of the `(us.iso, frameless)` row taxonomy, after `pole_boxes` (`:4385`) and `sphere_frontier` (`:4455`). `cut` (`:4750`) re-spells `pieces_of` (`:16401`), and the span-order check re-spells `piece_boxes`' (`:4353`). They agree bit for bit only because `PIECES` is a power of two (likely).
- **S3 (Q7, likely)** `injective.rs:4685-4690`, `:4853`. `RowPiece` holds indices into a `Boundary` that the caller passes again at `places_off`. Nothing ties the chain to the boundary it was built from; the chain-side swap in finding 2 survives.
- **S4 (Q2, likely)** `injective.rs:4994`. `None => east = at == Beside::East` decides a run by its last link. That is right only because the meet check 22 lines earlier forbids mixed runs. The doc says "a run of links east of it" and does not name the dependency.
- **S5 (Q3, likely)** `clearance.rs:13551-13558`. The box-edge pin's loop over both faces is negative-only. It cannot tell "on the edge" from "declined for any reason", and the rest face has no positive assertion in any pin. In fact the rest's chain does place 2,856 grid stations.
- **S6 (Q3, sure)** `clearance.rs:13490-13491`. The witness-analog pin cannot say which face's chart placed the column.
- **S7 (Q4, sure)** The sweep test's `splits > 0` premise is invalidated (finding 1). As a class: any row that reads "splits happened" as evidence that two faces of one sphere were read in their own windows. I would grep `receipt.splits` in `crates/sweep/tests`. The slow sets show no second instance.
- **S8 (Q5, sure)** The three stale sentences in finding 5.
- **S9 (Q6, likely)** "The slow sets did not run on the final head" was disclosed but unscheduled, and was wrong. `CHAIN_HALVINGS` and `CHAIN_VISITS` are work bounds with no row that goes red when they change.
- **S10 (Q2, likely)** `injective.rs:4819-4851`. The proof is longer than `places_off` and restates P differently from its source (finding 3).
- **S11 (Q7, likely)** A pin was added and deleted within the branch (`a_column_one_float_wide_…`), and the surviving pin kept a name that says "refuses".
- **S12 (Q7, unsure)** `clearance.rs:3471-3474`. Both chains are built before any station needs one. They are memoised, so the cost is small.
- **S13 (Q1, unsure, pre-existing)** `clearance.rs:2712-2715` is an inline copy of `Candidate::station_door`'s closure. The PR renamed it and did not fold it.

## Run ids

- **Mine:**
  - 51152018197: topo grid, fine sweep and mutant matrix
  - 51154484421: near-row probe
  - 51158382265: fallback-arm mutants
  - 51152025910 and 51154021047: head with diagnostics, default and 1e-12
  - 51152033065: fallback dropped
  - 51152040101 and 51154029378: topo sources at base, default and 1e-12
  - 51154979182: head unit sets at 1e-12
  - 51152350171: sweep slow on head
  - 51155274647: topo slow on head
- **The PR's, read:** 49933171965 (closure), 49897076625, 49897105217, 49896962706, 49913241235, 49922973992, and its four ε runs and six mutant runs (conclusions confirmed).

All seven probe branches (`embedwalk/review-9479-r1-*`) are deleted, and `clean-lanes.sh` removed `/home/evan/.local/share/cad-work/review-9479-r1`.

## Usage

Not known.
