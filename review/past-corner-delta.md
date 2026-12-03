# Delta review — PR 8075 fix pass (`333e53eb0f` → frozen head `03a7667f3`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR; every code claim holds by execution. Fixes are text: one
stale-row paragraph is wrong (MINOR-1), plus PR-body corrections. Probes on this branch:
`crates/topo/src/splitting/review_delta_probe.rs`, env-switched mutants `PROBE_M0/M2/M4/CIRC` and a marker
on `arc_clear_of_ball`. Ran: four mutants on the five floor rows; topo lib in full with the marker (3,588
rows; 4 red, all the PR's named inherited: offer_rows, square_search, face_normal, lift_agreement); topo lib
under CIRC with a per-walk log; a circle fuzz; engine-leaves and cover-kind-match at head; CI's kernel log.

## Claims
1. **M2 pinned: HOLDS** (sure). The row reds under M2 (the floor assert). `probe_grazing_eps_ladder` runs
   its body at ε 1e-12, 1e-9, 1e-6 and the run's: the walk runs out and neither the floor nor `Ball` at
   Interval clears at every ε; under M2 both clear at every ε. At 1e-6 only the row's own premise fails
   (intrusion 0.71·escalate vs its `1e2·escalate`), so the pin hides no ε-dependence. The guard is
   load-bearing at 1e-6 too: 44 grazes of the family exhaust with intrusion past the escalation, and M2
   clears all 44. `ArcPieces`' doc (`containment.rs:1521-1529`) and the PR's step 4 are true.
2. **Gate row: HOLDS** by A's method (sure). A's marker fires in the new row and in nothing else new. The row
   reds under M0 (`carrier_touch_rows.rs:487`). NOTE-1.
3. **Census and M4: HOLDS** (census sure, M4 likely).
   - The grep matches the PR's list. `Local::of`: `clearance.rs:2914` and injective's `poses_of`,
     `present_wall`, `present_walls`, `reach_holds_only`, `corner_beside`, `graph_read`. `clear_of_arc_as`:
     only in `Local::of`. Floor: `cell_region` ×2 and `arc_clear_of_ball`. That fn: `edge_clear_of_ball`,
     `reduce.rs:2531/2603`, `face_reading.rs:612`. The PR's injective line numbers are pre-merge (head:
     4123, 6719, 6950, 8618, 8635, 8998).
   - `Interval::sign_within` gives Zero only for `[lo,hi] ⊂ [−z,z]` (`interval.rs:1429`). Every production
     `Ball::holding` puts a point eval inside its own enclosure (`cell_region.rs:145`, `clearance.rs:2937`,
     injective 1985 `Reach::ball`, 6944, 7742 `chart_ball`), so its radius is `[0,R]` and M4 acts only at
     R ≤ 2z. No production reader reads a tight radius; only tests do (~90 `holding(origin(), origin())` and
     the grazing row's `[r,r]`). `Reach::ball`'s affine centre in `whole()` is taken by inspection. M4 reds
     none of the five rows.
4. **Circles not walked: HOLDS** (sure).
   - Exactness: a circle's `Arc` cover has `dev = 0`, so its `near` is the arc's own (`cover.rs:1885-1900`).
     A fuzz of 3,863 circle arcs (any frame; spans 1e-4 to 2π−ε; radius 1e-10..0.5 rel from the true
     distance) finds no case where the pieces clear and the cover does not, at f64, point Interval, or
     radius width 1e-12. The ellipse control adds 1,611; there are 0 false clears anywhere.
   - One home: `cover_is_exact` is read at `extent.rs:863, 942` and `containment.rs:1452`, with no other
     walk arm (`FloorReading` picks rows only). Making it `pub` exposes a pure kind predicate; nothing
     unsound.
   - Verdicts: the cost files' CIRC vs none agree on all 2,169 asks (receipts aside). Topo lib under CIRC:
     14,072 circle walks in 75 rows, **0 cleared** (stopped at the slow cone row after 30 min).
   - NOTE-2, NOTE-3.
5. **Style fixes compute the same: HOLDS** (sure). One `ArcFloor` struct. `ARC_ROWS` holds the same three
   strings, read through `clears_as` by both readers. Gates are OK at head: `names-splitting 3
   cell_region.rs`, `crate-visible 41 splitting/containment.rs`, cover-kind-match `arm 4` unchanged. No pin
   reads the `cell_region_*_gap` rows.
6. **Stale rows: PARTLY FALSIFIED** (MINOR-1). BOXES' row is true; SPLICE's paragraph is not. Log notes
   are present on BOXES, SPLICE, GERM, GREEN and EMBEDCHART.
7. **CI: HOLDS** (sure). Run 47112165034 has `head_sha` 03a7667f3 (the PR merge ref onto main
   `ce5f187e11`). Kernel is red only on the cone-legs row, at default ε, 1e-6 and 1e-12. The new rows pass
   at each ε; the body row takes 23.4 s. Lint, app, meter and corrupt input are green.

## Findings
- **MINOR-1 (BY-INSPECTION, likely).** `work/splice/the-touch-floor-…-pieced-arc.md:45` puts the a/b
  looseness "near its minor vertex". |c′|² = a²sin²t + b²cos²t equals the bound a at the minor-axis ends
  and is b (the a/b looseness) at the major-axis ends. The ratio is right; the place is wrong.
- **NOTE-1 (sure).** The gate row calls `arc_clear_of_ball` directly. The gate's own entry,
  `edge_clear_of_ball` (box early-accept, certified carrier; `face_reading.rs:492`), fires 0 times on the
  elliptic-pieces path over topo lib. The marker can fire there: the spiric/spline row reaches it once.
  The row's name says "touch gate".
- **NOTE-2 (unsure it matters).** At Interval radius width 1e-9 rel, the pieces clear 11 of 3,863 circle
  cases the cover does not: a completeness cost, never soundness. Separately and pre-existing, the
  Interval cover's `near` loses up to 1.8e-7 rel at width 1e-12.
- **NOTE-3 (sure).** The cost table's "main's (no conic walk)" row is `PC_MUT=M0`, which drops every walk
  (spiric and spline too), so it is not main's floor. Walk counts are floored to 1,000s. M0 vs M0b (the
  same config) differ by 1.5%, about the claimed "2% faster", which is noise. "No wall time that shows" is
  plausible.
- **NOTE-4 (sure).** The PR body says `ArcPieces::clear` and `Curve3::clear_by` each name their
  difference. Only `ArcPieces` does; geom is not in the diff.

## Style
Exercised Q1–Q7. Q8 partly: `cell_region.rs` 1-150 and 240-290, and `containment.rs` 1428-1560 plus the
new rows. I did not read `containment.rs` (3,558 lines) end to end.
- `containment.rs:2227-2235`: the grazing row's "walk runs out" premise runs on a hand copy of
  `ArcPieces::clear`'s step closure (`:1544-1553`), not on production's walk. (Q1/Q3, sure)
- `containment.rs:2195-2196`: the pin's comment says the band must sit at the drawn scale, but the
  verdict is ε-invariant; only the `1e2·escalate` premise is not. (Q2, likely)
- `carrier_touch_rows.rs:465-473`: `floor_reads` re-reads the cover via `crate::cover::arc_cover`, a second
  spelling of the floor's first reading. (Q1, likely)
- `containment.rs:1504-1516`: `clears_as` takes a positional `[&str; 3]` ordered by a doc convention, and
  has one caller. The gate's `clears` lumps all readings on one row: two readers with two policies on
  keeping populations apart. (Q2/Q7, likely)
- `containment.rs:1457-1463` beside `extent.rs:838`: two kind matches over the same carriers in one fn.
  `Conic` now mixes a cover-only population (circle) with cover-plus-pieces (ellipse). (Q1, likely; BOXES'
  row names the class.)
- `geom-core/src/predicate.rs:735-739`: `Band::linear_at`'s "every consumer today" list is stale (56 call
  sites), and this adds one. Pre-existing. (Q5, sure)
- `work/embedchart/log.md:346-347`: the moved section still has no blank line before the next `##`. A's
  nit is half-fixed. (sure)
- The no-wall-time cost claim rests on one run per config, with no guard and no register. (Q6, likely)
