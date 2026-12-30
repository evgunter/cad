# Review of PR 11130 at 5a97b30c60 — `boolean_by_solid`

## Verdict: NOT-MERGEABLE-AS-IS

The door's `−` and `∩` held up under everything I threw at them. Its `∪` drops touches between the two operands in silence as soon as either operand holds a loose pair of solids: one that overlaps or that no reading at rest clears (shown with overlapping pairs). That breaks the ratified rule ("what cannot be decided is said undecided, never left silent"), and the fix needs a decision about who reads those pairs. The rest is sound enough that this is one fix away from APPROVE-WITH-FIXES.

All probes are on `bypiece/review-11130-k7q3` at `a7266ee94f`, in `crates/topo/tests-review/review_11130.rs` (a test target of its own, added to `crates/topo/Cargo.toml`, outside the aggregated suite). Two tests there are red on this head by design.

## Findings

### MAJOR 1 — A union loses every touch between operand A and operand B once any loose pair exists
- **Where:** `crates/topo/src/boolean/by_solid.rs`, `Groups::of` (l.682–708) and `Runs::assembled` (l.396–442).
- **DEMONSTRATED**, confidence: sure. Test `red_a_unions_touch_is_lost_beside_an_overlap` (red).
- **What happens:** `p` = unit cube (A), `t` = a brick sharing the edge x=1, z=1 with it (B).
  - `[p] ∪ [t]`: one run, 2 solids, 3 records between them (edge–edge and two vertex–edge).
  - `[p, far, far2] ∪ [t]`, where `far` and `far2` overlap each other 10 units away: 4 runs, 4 solids, **0 records, 0 rows, 0 unread**.
  - The same with a corner touch (1 record → 0), with the operands flipped, and with the overlapping pair in the tool (`[p] ∪ [t, t2]`).
  - The same when `p` is first joined to another B piece and `t` touches the joined solid (`a_touch_between_a_joined_group_and_a_standing_piece`: 3 → 0).
- **How often:** in a draw built for it (`a_union_whose_operands_only_touch`), 31 of 40 unions (47 of 60 on another seed) built with at least one touching pair unrecorded. It also showed up unprompted in 3 of 105 built unions on an all-lattice draw. The premise (one run records the touch, several runs lose it) held on both passes run with `CAD_TOLERANCE_EPS` set to 1e-6 and 1.37e-12.
- **Why:** two things combine.
  - `Groups::of` runs a trial union for each A–B pair and keeps it only when the result is one solid. A trial that finds a touch and leaves two solids is thrown away with its records.
  - `assembled` then marks every cell of a standing piece, and every unchanged cell of a joined group, as carried. The gate reads only pairs with a made cell, and `carry_between` carries only records within one operand. So no one reads a pair of carried cells from two operands.
- **The comment that covers it:** l.435–436 argues that a union's added material overlaps nothing that stands, and hands the gate `AddedMaterial::Reaching { overlaps: [], undecided: [] }`. The argument is about overlaps and I believe it; it says nothing of touches.
- **Why the author's suite misses it:** the drawn row tries unions only in general position, where the operands never touch, and compares volumes only.

### MINOR 2 — Two runs say less about a divided seat than one run does
- **Where:** `by_solid.rs`, `carry_between` and the made-cell gate.
- **DEMONSTRATED**, confidence: sure of the difference, unsure which side is right. Test `red_two_runs_say_less_of_a_divided_seat_than_one` (red); dump in `the_records_of_two_resting_pieces_in_one_run_and_in_three`.
- **What happens:** two bricks rest face to face, and a tool in general position cuts through the seat.
  - One run: 4 records between the two results. The face–face and edge–edge cite the operand's record; a vertex–vertex and a vertex–edge at the cut's wall are the run's own decisions (`Decided(0)`, `Decided(1)`).
  - Add a third piece that overlaps one of them, clear of the seat, so there are three runs: the same two results carry only the face–face and edge–edge. Rows 0, unread 0.
  - The same for `∩`.
- **Reading:** the seat is still on record, so the touch is not lost. But the vertices minted at the wall by two runs are made cells of two runs, and the gate decided nothing of them. Either one run says too much or several say too little; I did not trace the gate far enough to tell.

### MINOR 3 — The drawn row lets the new door refuse anything on a flush draw
- **Where:** `crates/topo/tests/a_boolean_of_overlapping_solids.rs`, `drawn_bricks` (l.2180–2241) and `FLUSH_REFUSALS`.
- **BY-INSPECTION**, confidence: sure.
- For `boolean_by_solid` the row's only check on a refusal is `assert!(!general, …)`. On a lattice draw any error kind passes, including the door's own (`carry_between`'s `CarryRefused`, `records_within`'s `JoinDesync`, `keep`'s `ClassificationInvariant`). A flush union by solid is never run.
- `FLUSH_REFUSALS` grew from 11 to 13 kinds; `Join` is now allowed for cuts as well as meets, and the list includes `ClassificationInvariant`, `JoinDesync` and `ResultInvalid`. On a lattice draw the row is close to "no wrong body" and no longer tests "no new refusal".
- The row runs `fuzz::scaled(1)`: 16 scenes at default effort, at most 3 bricks a side.
- On your specific question: counting `HeldPierceUnbuilt` as flush does not hide a refusal in general position. There the row still allows the pair Boolean only `Pieces`, and the door nothing.

### NOTE 4 — CI ran nothing on the frozen head
- `gh api …/commits/5a97b30c60/check-runs`: the change filter, merge ref and "gate ok" succeeded; every test, lint, interval and slow-set job is `skipped`. The body's "Verified" section rests on local runs alone. I did not re-run those suites.

### NOTE 5 — `HeldPierceUnbuilt` is not only a lattice refusal
- **DEMONSTRATED**, confidence: sure. With the two operands in general position to each other and only the pieces of one operand sharing faces, 6 of 1,800 operations refused `HeldPierceUnbuilt`. The row's `general` test (every plane distinct) cannot draw that class.
- The same draw's other refusals: `TouchesItself` (60 unions), `LineWedges` (25 cuts), `ToolSeatUnread` (14), `CarryRefused` (9), `ToolFuseRefused` (6). The few I checked were from a single run. The `CarryRefused` scene I split refuses in one run too, so it is not the door's carry.

### NOTE 6 — What the next unit would miss (claim 6)
- **BY-INSPECTION**, confidence: likely.
- **No placed form.** The editor calls `topo::boolean_placed` with `topo::Placed` operands; the door takes two finished bodies in one frame.
- **No n-ary form.** The unit says it closes `a-subtract-with-several-tools-takes-each-tool-once-for-each-piece-it-cuts`, and the door takes one tool.
- **Part of the gate's reading is dropped.** `SolidRuns` keeps `rows` and `unread` and discards `MadeRead::overlaps`, `undecided` and `descent`.
- **A run that leaves nothing is not published.** `keep_made` drops `Empty`, so a caller cannot tell which piece was cut away whole.
- **`from` reads faces**, as the body discloses: a solid of a meet that lies inside a piece names none of that operand.

## Claims

| # | Claim | Result |
|---|---|---|
| 1 | Bodies, solids, shells, `from` by the rule | **Held** for bricks. 0 wrong in about 4,000 built operations checked for volume, box, shells and descent against my own grid oracle: flush within an operand, general everywhere, all-lattice, plus equal pieces in one place, a chain of four, nested pieces and chains on both sides. Curved solids, voids and islands not tested. |
| 2 | An undecided solid runs alone; one run where none overlap | **Held** on bodies. "The pair Boolean's in every respect" is **falsified for records** across runs (finding 2). |
| 3 | A record between two runs is carried once; a cut's tool has none | **Held.** No silent, ghost or doubled record between result solids in any cut or meet, including flush multi-piece tools. |
| 4 | "Made" between two runs | **Held for cuts and meets** (a meet of two overlapping pairs with a rest across them got 8 gate rows). **Falsified for unions** (finding 1), and see finding 2. |
| 5 | Union groups and refuses right | Grouping, the refusal and "never fused in silence" **held**: `SolidsOverlap` with `unread: None` exactly where my oracle refuses, never built where it refuses. Whether it names the right pair: not tested. |
| 6 | `from`, key maps, numbering | `from` and citation ranges **held** against the oracle. `GraftKeys` exercised only through `run_of`. Gaps for the next unit in finding 6. |
| 7 | `of_one_material` | **Held by inspection**, likely: for `−` and `∩` two solids of one operand never share a result solid, so the skip cannot drop an owed part; for `∪` I could not construct an owed case. No refusal or fault traced to it in the flush-within draw. |
| 8 | `Own` out of the fold changed no answer | **Held by inspection only**, likely; I walked the vertex-merge reordering and the dead-pieces reset. Not compared against base by a run. |
| 9 | f64, Interval and several ε agree | **Held** on 75 operations at f64 against Interval (same runs, shells, record counts). Tallies identical on the two passes with ε set to 1e-6 and 1.37e-12; I did not print the ε to confirm it took. |
| 10 | Cost | **Held** at small scale, debug build, shared machine. No overlaps: the door is about +5% over the pair Boolean (98 s against 93 s at 50 pieces). With 1 or 6 overlapping pairs of 12 pieces: 1.7–4.2 s, no more than the no-overlap run. Trial unions did not blow up at 12 pieces; 50 pieces with overlaps not run. |
| 11 | Refusals a user can act on | **Not falsified for the door**: no door-only kernel-defect refusal found. The single-run refusals of finding 5 pass through. |
| 12 | Changed expectations | The new answers are right as far as tested. The drawn row is too lenient (finding 3). I planted no faults; the union fault of finding 1 is one the suite lets through as it stands. |
| 13 | README true, no second implementation | **Partly falsified.** `[topo.by-solid]` says what two runs' results do to each other is read once by the gate; for a union it is not read (finding 1). Second implementations: see Style 1 and 4. |

## Scope and ergonomics from using it

- The door is easy to call and fast enough; `runs`, `from` and `run_of` were sufficient to check every solid's descent.
- I had to rebuild cell → solid myself to attribute records to result solids; `census_cell_solid` is not public.
- A caller cannot tell from `SolidRuns` whether an answer came from the fast path or from groups, and for a union that changes the records.
- A union of pieces that rest on each other often refuses `TouchesItself` (main's rule, through each run). Anyone who builds assemblies by resting bricks will meet it constantly.

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7. Q4 and Q8 only lightly. The first three matter most.

1. **`by_solid.rs:435–441`** (sure). A comment carries an invariant that the code then asserts to the gate: `AddedMaterial::Reaching` is documented as "read by the door against every other solid", and nothing was read. This is the comment behind MAJOR 1. The class is "a door that argues instead of reads"; I would look at every literal `Reaching { overlaps: Vec::new(), .. }`.
2. **`made.rs:174–191`, `MadeCells::of_runs`** (sure). It fills `descent` with "the first solid of its run", in the result's keys, to make `reads` separate runs. The field and `descent()` are documented as operand solids, so `MadeRead::descent` from this door would be wrong if anyone kept it. The door drops it, which hides the mismatch.
3. **`a_boolean_of_overlapping_solids.rs:2236`** (sure). `Err(e) => assert!(!general, …)` gets easier as the door gets worse on flush input. See finding 3.
4. **`by_solid.rs:515–642`, `own`, `fates`, `unmerged`** (likely). This is the Boolean's first `Lineage`, rebuilt from naming and holdings inside one of its users. Split, shell and draft each offer `lineage()` on their result; the pair Boolean does not, so the next reader of made cells will write this again.
5. **`by_solid.rs:213–221`** (sure). `Runs::read` (places) and `SolidRun::solids` (keys) state the same fact in two parallel vectors kept in step by `keep`.
6. **`by_solid.rs:277–281`** (sure). `usize::from(read[0].is_empty())` is computed twice in four lines, once shadowing `side`.
7. **`by_solid.rs:491–494`** (sure). In `held`, `let own = run.solids[s].is_empty()` is true when the run did not read that operand; the name says the opposite.
8. **`by_solid.rs:420–423`** (likely). `assembled` carves and finishes each run's part a second time only to compute made cells; `run_of` already built it.
9. **`by_solid.rs:144–166`** (likely). `Side::of` computes `loose` for a cut's tool (a full census of the tool at rest) and a cut never reads it.
10. **`by_solid.rs:810`** (likely). The union has two paths that give different records for the same geometry; the fast path is an optimisation that changes the answer. A structural cousin of finding 1.
11. **`by_solid.rs:738`** (unsure). `Side::overlap` returns `Result<(), _>` and refuses; the name reads as a predicate.
12. **`slit.rs:513–556`** (unsure). `of_one_material` has an 8-line argument for a 12-line body, and falls back to `true` on every unread case. That is the safe direction, but nothing tests the fallbacks.
13. **PR body** (sure). It still says "stacked on #11316 … until that lands", and its fault-planting was done "before the last merges".

## Ratings

- **Idiom and structure: 3.** The module reads well, but it holds a private lineage builder, a parallel vector and a repurposed `descent`.
- **Test quality: 3.** The grid oracle and the hand-built rows are good; unions are checked by volume only and never where operands touch, and flush refusals of the door are unconstrained.
- **Honesty of docs and comments: 3.** The limits are disclosed carefully, but the `Reaching` comment and the README's "read once by the gate" claim more than the union does.

## Branch, and what I did not get to

- **Branch:** `bypiece/review-11130-k7q3` at `a7266ee94f`, pushed. Logs are in `/root/.local/share/cad-work/review-11130-b/notes/`. The target directory is deleted; I made no base worktree.
- **Not done:** a comparison with base by a run (claim 8); planting faults against the author's suite; curved solids, voids and islands; the sweep and editor rows; 50 pieces with overlaps; whether `SolidsOverlap` names the right pair; tracing the gate for finding 2; a line-by-line read of the tracker rows.
- **Isolation:** I read no other reviewer's branch, log or notes. I saw other lanes' process names in the build-slot queue and nothing else.
- **Delivery:** as the dispatch asked, this report goes to you here and was not sent to the session the brief names.

