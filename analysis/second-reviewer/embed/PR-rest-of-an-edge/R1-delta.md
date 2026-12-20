R1's delta check of the fix pass, as delivered to the orchestrator's session by cross-session message (queued 2026-12-20T22:17:56Z), verbatim:

9669 DELTA CLOSED
Head `e76042ece5`, read as `git diff b1804a8b4e e76042ece5`. M1 is closed: every one of my survivors is red on a committed row. One MINOR stays open and does not block (the idle definition's own behaviour is unpinned). Probes: `embed/rest-of-an-edge-review-35e4ab-delta` @ `3d5bf3aa50` (my switches ported onto e76042ece5; no PR).

## M1 (pins nearly empty): CLOSED
Mutants as runtime switches (`REVIEW_MUTANT=…`), ε 1e-9, against the committed rows. FAST = `rest_rows` (less the slow oracle row), `injective::near_run::rows`, `clearance::part_distance::rows::an_edges_heads_end_where_it_leaves_the_level_and_its_rest_runs_between_them`. SLOW = `rest_rows::oracle::every_rest_of_the_planar_bodies_holds_against_the_closed_form_distance`.

| mutant | was | now red on |
|---|---|---|
| `carrier` (cell and station without the trim test) | survived | SLOW only: "pyramid s = 1e-3: EdgeKey(1v1) … a head point … 1.1019e-8 from the face, past the level 1.1e-8" |
| `carrier_cell`, `carrier_station` (each alone) | survived | SLOW only, same assertion |
| `foot_unclamped` | survived | SLOW only: pyramid s = 1e-3, EdgeKey(16v1), 1.10057e-8 past the level |
| `reach_half` | survived | FAST: neck row at f64 and Interval, the part_distance synthetic row, `oracle::the_cubes_rests_hold_against_the_closed_form_distance` |
| `level_band` | survived | FAST: the same four |
| `norest_always` | survived | FAST: the same four |
| `norest_near` | survived | FAST: the part_distance synthetic row |
| `rest_on_touch` | survived | FAST: the part_distance synthetic row |
| `convex_any` | survived | FAST: the part_distance synthetic row |
| `head_never_stops`, `rests_shared`, `rests_off`, `rests_swapped` | red | still red (4 to 6 fast rows each) |
| `stops_dropped` (new: `Split::Rest` stops set to None) | n/a | FAST: the synthetic row and the cube oracle row |

- The committed oracle takes its level from the band itself, not from `head_level`, and the soundness bound is now `level + 1e-14`.
- The neck row now asserts the pinch read in the band.
- `carrier` and `foot_unclamped` are caught only in the slow set, as the lane said. That is a per-PR hole only for a diff that touches neither `oracle.rs` nor a line that spells the row. NOTE, not a finding.

## My other findings
- **m1 (BandGap's text false for its pair): CLOSED.** `BandGap` carries `near: Option<Box<NearPart>>`. Both renderers branch on it (`clearance.rs` Display, `shell.rs` `cavity_refusal_said`), the variant and `separation` docs say which distance it is, and `editor-core`'s `clearance_refusals_say_what_they_found` pins the sentence and the payload.
- **m2 (`STALL_CUTS` unpinned): CLOSED.** The slow oracle row asserts the longest paid-ended idle run is in `32..=STALL_CUTS/2`. At ε 1e-9 that run is 75, so the constant cannot go under 150 without the row going red; at 1e-12 (105) not under 210. Behaviour check by `REVIEW_STALL=n` on that row: n=64 red (pyramid s=1e-3 reads 14 AtBand), n=100, 128, 200 green. The slit ring row holds the other side.
- **m3 (the near_run row's missing case): CLOSED.** The row builds both ends shared, a second edge between a shared edge's ends, a closed edge and a seam; the comment is corrected. Still no real body with a both-ended rest, but the synthetic half circle in the part_distance row reads two heads meeting a rest, and `norest_near` goes red on it.
- **N3 (`split` dropped the head's stop): CLOSED** as the fix list scoped it: carried in `Split::Rest { stops }` and `RestLine`, pinned by `stops_dropped`. The refusal mapping rides the wiring.
- **Style items taken:** module doc, `ask`'s doc, `within_band_from`'s sets, the nextest note, `descent.rs`'s census, the `probe` module and the `Pair` field out, one measurement row, the slit arm's `zero < lo`, shared builder. All present at the head.
- **Retracted:** my "bounds: quadrature — M5 PR 11" item. It is a marker used some 25 times in `clearance.rs`; it applies.

## `idle_old` not pinned at the default ε: a gap. MINOR, test gap, OPEN, non-blocking
- Run: `idle_old` (the reviewed head's idle: neither end of the bracket moved) passes all 10 fast rows, the slow oracle row and the slit ring row at ε 1e-9 and at 1e-6. It goes red only at ε 1e-12, on the oracle row's margin assert: "the longest idle run that then paid, 133 cuts, against the stall at 256". That is 5 cuts over the bar of 128.
- So the catch is incidental. No row holds a frontier of tied pairs that the old idle stalls on and the new one works through, which is the behaviour fix-list item 4 asked for. The definition could go back to the old one and only a count at one nightly ε row would notice, by 4%.
- Why it does not block: by inspection the new idle is a subset of the old (a cut that leaves a half at the pair's low cannot raise the least low, and a lowered high pays under both), so it never stalls sooner; and a stall only refuses. The wired verdicts are the same either way on everything I ran.
- What would close it: one synthetic reading with more than `STALL_CUTS` pairs tied at the least low that then decides, asserted not `AtBand`.

## New in the delta
- **Style, likely.** `part_distance.rs:646-672`: `distance_to_face` now threads a `longest: &mut u32` counter through the production loop for the measurement rows (`read_to_face`, `read_with`). Smaller than the `probe` module it replaces, but it is the same kind of thing fix-list item 6 took out.
- Nothing else found in the delta. The fast lib set on the head: 4,342 of 4,342.

## The control tongue at ε 1e-12: not this diff's. CONFIRMED on the base
`tongue_rows::at_interval::rows::the_control_tongue_is_never_told_it_crosses`:
- base `c06d756d19` (the PR's merge base with main, built here): ε 1e-9 passes; ε 1e-12 FAILS with `A, G at Interval: Refused(Uncertified { a: FaceKey(7v1), b: FaceKey(9v1), shared: Edge(EdgeKey(17v1)), arm: Departure })`;
- reviewed head `b1804a8b4e` with the stall off: the same failure, same payload;
- `e76042ece5`: the same.
The payload is the walk's certificate (`Uncertified`, arm `Departure`), not a reading of the part ask. Not built: today's main `553da751c4`.

## Executed, against read
- Executed (opt 1, line tables, incremental on): 17 mutants × the 10 fast rows; the slow oracle row for the 6 that stayed green there; `idle_old` and the unmutated head on the oracle and slit ring rows at ε 1e-6 and 1e-12; `REVIEW_STALL` 64, 100, 128, 200 on the oracle row; the fast lib set once; the tongue row at two ε on three trees, the base built for it.
- Read: the delta whole for `part_distance.rs`, `near_run.rs`, `shell.rs`, `descent.rs`, `oracle.rs`, `rest_rows/mod.rs`, `share_nothing_rows.rs`, the nextest note and the editor-core row; added lines only for `clearance.rs`; `rows.rs` by its header and assertion list; the fix list. Not read: `neck.rs` and `near_run_bodies/rows.rs` beyond the builder import, the work items, hosted CI.
- Not run: clippy, the no-feature build, sweep, the slow part-ask rows on the new head (the new idle is a subset of the old, which I ran them under).
- Wall clock: about 45 minutes, most of it three builds.
