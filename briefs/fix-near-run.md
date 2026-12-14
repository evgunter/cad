**Fix pass: near-run (PR 8408), off the adjudicated union of both reviews.** The frozen head was `1c3d2264e3`. Both reviews say NOT-MERGEABLE-AS-IS, and both found no soundness defect: nothing either built or mutated clears a part that should refuse.

Below is what is TAKEN, then what is NOT and why. Each item names its source as (R1 …) or (R2 …). You are not given the reports; this brief is the whole of what you owe.

- **Standing discipline:** `docs/prompts/implementer-discipline.md`.
- **Gates:**
  - `scripts/gates/` whole, as `ci.yml`'s lint job runs it, including its `payload-rung-sweep.py --check` step (`GATE_BASE` = main's sha);
  - rustfmt;
  - `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`;
  - the doc gate;
  - `work.py lint`;
  - geom-core's `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`, run with `--run-ignored all --ignore-default-filter`;
  - `scripts/check-fast-set-times.py`'s bars, read the way the hosted job reads them.

  A red is fixed at its cause, never by raising a pin or a list entry the change does not owe. Name each probe's command and where its output lives.

Both reviewers left probes on branches with no PR. You may take rows from them, renamed to this file's naming, but none of their production-code mutant switches:
- `embed/near-run-review-e262c5` (`34afbb0e13`; scripts under `review-probes/near-run/`): `review_probe_thin_caps`, `review_probe_seam_null_and_lone`, `review_probe_floors_at_singular_sets`;
- `embed/near-run-review-d26f49` (`77dafbc3f4`): `review_probe_floors_at_singular_sets_and_spindles`, and each mutant's definition at its `mutant("<name>")` site.

## TAKEN

### 1. The gates (R1 M1, R2 M1; both demonstrated on hosted run 49191041831)

- **The payload rung.** Carry `NearPart` and `StrangerPart` where `EngineRefusal`'s other payloads are carried. That is your local `c9f410b89e`: the facade exports, the pncad row and the binding census. Then run clippy, `run-gates.sh` and the doc gate on it.
- **The fin crown, the closed spine, the copy through a tangent joint, the filleted discs and the turned notch at Interval** are made slower by the asks. Find where their time goes, with counters if you have no profiler: which ask, which reading, how many cells, cuts and placement pieces.
  - R2 timed the fin crown at 0.07 s on both trees at opt 1. Your gate-profile figures are 1.33–1.40 s against 0.06–0.12 s. Reconcile the two: which binary, which profile.
  - Make each cheap where the cost is waste, for example budget spent on a pair the walk then decides. Keep ruling B's order, asks before the walk; changing that order is a design question and not yours.
  - A row that stays over its bar goes to the slow set, with its measured cost on both trees. The fin crown is over the 1 s ceiling any fast row must meet, so moving it needs the reason in the body.
- **The five rows at parity** (flush mirrored, mirrored turned flush, turned flush, needle, thin slab). They are about 0.2 s on both trees and red only because the diff edits their file. Before choosing a fix, read `scripts/fast-set-drift.py`: does main's drift check already see them past 0.25 s on the runner? Say what it reads. Then speed them up, or give each a slow-set entry with its measured times on both trees, and say which you chose and why.
- **The cap row** splits, as you proposed, once item 2 has changed what it pins.
- **The slow set** did not run (runner shutdown). Your next push runs it. I will read every job's own conclusion: a `gate ok` with skipped jobs is not a pass.
- **The body's "the gates are green on this head"** goes. State the gates as measured on the new head.

### 2. The wholeness ask refuses valid faces at a count (R1 M2, demonstrated; R2 claim 13)

R1's probe `review_probe_thin_caps` uses the unit's own cap fixture through `asks_of`, at ε 1e-9.
- **At the pole:** a sphere cap 1.2 to 100 bands deep refuses `Budget{RunCuts 4096}`, and caps of 1000 and 1e5 bands clear.
- **Across the seam:** caps of 2 and 30 bands refuse, while 1.2, 3, 5, 10 and 100 clear. That is not monotone in depth.
- **The trace:** the disc finds its witness in 6 cells. The cap ends with 963 wide cells still live at the pole, or 23 across the seam. Deepest-first drills into capped cells that `RegionMemo::ask` always reads `Undecided`.
- **"7 points along each edge" sets the search order:** the seam caps at 2 and 30 bands read refuse at `NR_SAMPLES` 2 and 8, and clear at 64.

So a count chosen ahead of the decision decides the verdict on a face with a point 100 bands clear. That is against the program's rule. R2 holds that the count reaches a verdict only through a typed budget refusal. That is true, but the refusal lands on faces whose clear point the search could have found.

The fix: a face with a point decided past the band is found clear within the budget, whatever its chart and whatever the sample count.
- Order the search so that it does not spend its budget on cells it can never decide: capped cells at a pole, and cells `RegionMemo` reads `Undecided`. For example, order by an upper bound of the distance that can be read, not by depth alone.
- Pin rows at caps of 1.2, 2, 3, 5, 10, 30, 100 and 1000 bands, at the pole and across the seam, at ε 1e-9, 1e-6 and 1e-12, both scalars where the fixture has both. A cap whose points are past the band reads clear. A cap within the band refuses.
- Show the sample count no longer decides: run each depth at 2, 8 and 64 samples.
- The old-count mutant survives at 1e-6 (both reviewers). Add a row that kills it there.
- R1 did not measure whether main certifies such a body through the whole door. Build the cap as a body if the builders allow, and read it on main and on the head. If none builds, say so.

### 3. The third ratified distance (R1 M3, R2 M2; bilateral, by inspection)

`docs/DESIGN.md` `[topology.tiers]` asks three distances beside what two faces share. The head builds two (`part_distance::ask`), and the body says "the two asks". The third is not built, not disclosed, and not scheduled:

> The rest of an edge that meets what they share is followed from each of its ends on what they share to where it first leaves the band of the other face. The rest of the edge, past where it first leaves, is more than the band from that face. An edge that never leaves the band refuses.

The fault is the orchestrator's brief: it named two asks. The third is NOT built in this pass. It is a new unit, stacked on this one, that must land before `no-run-gate` removes main's gate. Main's gate stands on this head, so leaving it out is no soundness regression here. What this pass owes:
- **File the unit**, with `python3 scripts/work.py new … --kind issue --program embed`: `the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`, P1. Its body must carry:
  - the ratified clause, quoted, with its DESIGN line;
  - its waiters: `no-run-gate` may not merge before it, and EMBEDCORNER's `work/embedcorner/valid-fillet-junction-boxes-read-crosses-at-a-shared-line-on-main.md` (P1) is parked on it, with its witnesses (`sweep` `a_box_along_a_fillets_line_arc_junction`'s three tests; EMBED log, 12 Dec 22:50Z);
  - the second shape R1 and R2 name: an unshared edge with both ends on shared vertices that bows into the band;
  - what this unit's machinery gives it: `distance_to_face` read on a piece of an edge.
- **Close the shallow-pinch row** (`an-edge-that-meets-the-shared-edge-and-returns-into-the-band-beside-it-is-read-by-nothing.md`) as superseded by the new unit. Its "`[topology.tiers]` asks nothing of it" and "both designers rejected [it] as a clause" are false against the head's DESIGN, and it names `Strangers` and `wedge_reach::Keyed`, which are gone.
- **The unit row** and **the body** name the third distance as not built here, with the new row's id, in the body's spec deviations.

### 4. Refusals typed and worded by their cause (R1 m1, R2 m1, m2; bilateral)

- A wholeness refusal is not a cut run. Give it its own refusal, for example a `CellBudget` variant naming the witness search and its count. Its Display and doc must say what was searched and that no point was decided past the band.
- `PLACEMENT_PIECES` reached, and the boundary and trim brackets at `RUN_CUTS/4`, fall back silently and then refuse under `RunCuts`' name (R2 m7). Either name the fall-back in the refusal that follows, or state at `RUN_CUTS` that these stops fall back to a sound reading, with the worst-case cost `WITNESS_CELLS × (1.5·RUN_CUTS + placement)` written out.
  - Report how often each stop is reached on the sweep's embedding rows and the unit's rows.
  - If reaching one ever turns a verdict to refuse, that is item 2's class: say so.
- `Sliver{near}`'s Display says "stands lo to hi from it, wholly inside the band, so no refinement can decide it". `InBand` is any found distance not decided past 10ε, under ε included, and `length` is the found pair's distance, not the least. Word it by what was found.
- `NearPart`'s doc ("one on the shared cell and one on the stranger") is wrong: the points are one on the part and one on the other face.
- `CellBudget::RunCuts`' doc, "the margin it enters", is lever vocabulary.
- `shell.rs:882`, a second Sliver text, must agree.
- The cap and split-top rows pin the refusal by its new type.

### 5. An ask's budget refusal is not held for the walk (R1 m4, R2 m3; bilateral, by inspection)

At `clearance.rs` about 2389, a `Budget{RunCuts}` from an ask refuses the pair and `continue`s; only a named sliver is held. A self-crossing pair whose part reading is `Undecided` reads `Budget` and never `Crosses`.
- Hold an ask's budget refusal for the walk the way ruling B holds a sliver. The walk's conviction (`Crosses`) is the answer where it has one.
- The walk's certification never overrides an ask's refusal.
- Add a row if a fixture reaches it, with a mutant (the hold dropped) red on it. If none builds, say so.

### 6. The fast gate pins a named refusal (R1 m2, R2 m4)

After this diff, no fast-set row runs `Engine::run`'s ask wiring to a `Sliver{near: Some}` refusal. All ten `near_run_bodies` pairs are slow. Keep one cheap body row in the fast set that does, under the 0.25 s bar, and one that pins an ask's budget refusal end to end.

### 7. Control poses asserted, never skipped (R1 claim 9, R2 m5)

`the_controls_are_embedded_whole` builds 3 of its 5 poses. At ε < 1e-9 it `continue`s past two and `return`s before the revolved notch, and `poses()` is one pose below 1e-9. Assert every pose it names at every ε it runs, or drop the pose from its name and doc. Neither skips silently.

### 8. Rows that pin less than they say (R1 claim 9's Q3, R2 claim 9's Q3)

- `refuses_at_the_edge` (`rows.rs:465`) accepts a named sliver, any `Budget` or `Uncertified{Departure}`. Pin the refusal each body is built to give.
- `names_a_part_in_band` asserts the high end only. Assert the part, its side and the shared cell too.
- **The mutant list.** Re-run with each mutant's definition stated, and keep the table true on the new head:
  - five of the six "survivors" are now red;
  - "every run answers off" is red only on the fixture, so no body row pins placement's Out;
  - "trim dropped" by R2's definition reds only the controls.

  Where a body row can pin placement's Out, add one.
- `the placement reading's reach term` and `an undecided cell's station` rows say their mutants survive "every row". On the head, `reach_inf` is red on `each_run_of_a_part_is_placed_on_its_own`, and R2's variant of the undecided-station mutant is red on `a_face_wholly_within_the_band…`. Correct each row or close it.

### 9. Endpoint reads the census cannot see (R1 m5, R2 m6)

`part_distance.rs:61-63` (`magnitude`), `:135-137` (`off_flat`), `geom/src/cover/carrier.rs:31-33`, and NearRun's prune and `least` (`extent.rs`, `key_lo(p.low) < key_hi(high)` and about 2476–2484, 2616–2619, 2795–2854) read an enclosure's ends through `structure_bracket()`, which asks only not-poison and lo ≤ hi. Only `off_carrier_along` (about 491) asks `is_certified`. The census counts textual `.lo()/.hi()` and sees none of them. Neither reviewer found a wrong value. At each site:
- ask whether the enclosure certifies, refusing where it does not;
- or say at the site why the value needs no ask.

Fold the duplicated helpers into one home: `magnitude`, `lo_signed` and `hi` are written verbatim in `part_distance.rs` and `carrier.rs`, and `extent.rs` spells them `key_lo`/`key_hi` (R1 style, R2 style, `sure`).

### 10. Docs and rows true on the head (R1 m6, m7, claim 11, claim 16; R2 M3, claim 11, claim 16)

- **`NearRun`'s, `RunFrom`'s and `RunPart`'s docs** describe the lever: "how far a face runs out from a shared cell to its nearest stranger". On the head, `from` is a part and the targets are the other face's whole boundary. Also:
  - "the low end never falls" (`extent.rs:2501`): `pair()` zeroes a poison reading;
  - `extent.rs`' module doc ("everything is comparison-free", "lever arm").

  Make each say what the code does.
- **The gauge docs** cite a branch name (`gauge.rs:120,171`, `gauge_rows.rs:896`).
- **`SELF_INTERSECTION_GAP`'s doc** describes a cell pair's separation. `past_the_band` now also decides a cell's width, a quarter of a reach, and a station distance plus a width at it. Say so at the constant.
- **Rows filed or edited by this diff that assert code not on the head.** Correct each to the head, re-measuring what it cites, or close it as superseded with what replaced it:
  - `a-curved-edge-that-is-no-circle-…` (P1, open): it cites `Strangers::near_from_edge`, `SPLINE_HALVINGS` and a tour guard. None exists.
  - `a-failed-lever-reading-refuses-with-no-run-and-no-sine`, `a-pair-only-the-carrier-arm-…`, `no-body-row-holds-the-rate-…` and `the-angle-between-two-faces-at-a-vertex-shared-alone-…`: lever rows, and DESIGN no longer levers.
  - the bullet this diff adds to `work/honeone/the-wedge-reach-…`;
  - `the-near-run-part-ask-reads-an-arc-five-thousand-bands-clear-undecided-…` (open P1): measured on `966048e69c`;
  - the three rows with no band: the undecided station, the reach term, and the f64 cutter.
  - the unit row's last section, the one in force: "a three-halving grid", no placement, no plane part, no ruling B, no cone. It becomes the head's account: the asks as built, the witness search, placement and the cone's form.
- **The body's survivor list** and the missing `embed/near-run-pins` branch (R1 m6): make them true.
- **`.config/nextest.toml`'s stated costs** do not match the head (R1 m3). For example, wall's foot is 170.6 s against a stated 17.6, and the in-band face is 1.2 s against a stated 19.4. Re-measure each and restate.

### 11. Small things

- **Silent skips:**
  - `Shared::cell(x)?` in `ask` returns `None`, with no asks and no refusal, where no shared cell is named (R2 NOTE);
  - `parts_beside` drops a null edge whose first end has no point (R1 claim 1, R2 NOTE);
  - `all_parts` and `trim_parts` `filter_map` away an edge with no arc, bypassing `RunPart::Unread`'s conservative zero (R2 NOTE).

  Each is unreachable in production today. Make each fail loud, as a refusal or a panic with its reason, and not a skip.
- **`Chord::of_circle`** needs a piece within a half turn, held only by `NEAR_RUN_START_HALVINGS = 2`. `with_near_run_start(0)` would break it, and nothing asserts it (R1 claim 7). Assert it at the site.
- **`by_placement`'s premise**, one disc below the reach, is checked by one fixture on one torus (R1 style, R2 style). Assert the premise where it is read, or add a row varying L against the reach.
- **The five floor spellings** (`carrier_floor`, `off_level`, `off_flat`, `off_carrier_along`, `arc_off_cone_or_torus`) are max'd in `piece_of`. Say at `piece_of` which applies where and why the max is the reading (R1 `likely`, R2 `likely`).
- **NearRun, Chord and piece_below** (about 1600 lines with their tests) live in the lever-extent module. Move them to a module of their own, as a reshuffle with no design change (R1 `sure`, R2 `likely`).
- **`halved` and `cut_halved`** are twins: make them one.
- Remove:
  - `probe_the_fixtures` (`rows.rs:904`, an ignored probe that asserts nothing);
  - `let _ = lo_signed;` (`part_distance.rs:1221`);
  - the `read_pair_whole` alias (`rows.rs:987`).
- Public items with no reader outside `extent.rs` tests: `NearRunState`, `SpanBrackets` and `NEAR_RUN_START_HALVINGS`. Narrow their visibility, or name their reader. `RunPart::Unread` has no production constructor: say why it stays.

## NOT TAKEN

- **`FaceRead` as a trait instead of a closure-typed reader** (R1 `unsure`). Its mismatched arms are unreachable. Take it only if item 11's fail-loud work reshapes it anyway.
- **Two spellings of "seam"** (`near_run.rs:56` against `injective.rs` `seam()`; R1 `unsure`).
- **The `with_near_run_start` test door** (R2 `unsure`): it pins a structure constant, and item 11 asserts what it guards.
- **Deferring the asks to after a cheap walk**: it is against ruling B's order, and so a design question.
- **The third distance built in this unit**: see item 3.

## Merge, then freeze

Merge main at the end. Then re-run, each on the new head:
- topo and geom-brep whole at ε 1e-9, 1e-6 and 1e-12, with each red run alone on main;
- sweep's embedding modules with the slow set;
- the tour;
- the mutant table, with item 2's and item 5's mutants added;
- every gate, the census included, and the fast-set bars.

Push, and report with `send_message` to the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`). Send the body whole, since more than three sections change, and the commits by sha. That head is frozen for the delta review by the same two reviewers. Put no trailer on commits. Push nothing to `embed/no-run-gate`.
