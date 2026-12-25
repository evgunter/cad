# Review: of PR 11045 at `4fe5c936e16`: APPROVE-WITH-FIXES

The chain (`crossing_run`) held against everything I threw at it. The fixes are in the tests and in the curve-pair table's half, whose "→ 0" holds only for edges up to a metre. No MAJOR.

## MINOR

**M1. The table still reads a T contact as a crossing once the edges are longer than 1 m. DEMONSTRATED.** `crates/geom-brep/src/curve_face/carrier_distance.rs:1061-1069`.
- Probe `probe_probe_t` (the PR's T shape, 2,000 pairs a line, `CAD_FUZZ_SEED=4242`), table at `f64`, crossings read:

  | lengths up to | ε 1e-9, 1 m | ε 1e-9, 900 m | ε 1e-12, 1 m | ε 1e-12, 100 m |
  |---|---|---|---|---|
  | 1 m (the PR's range) | 0 | 0 | 0 | 0 |
  | 10 m | 0 | 1 | 1 | 0 |
  | 100 m, `a`'s start on `b` | 5 | 6 | 8 | 4 |
  | 100 m, `a`'s far end on `b` | 7 | 2 | 3 | 6 |

- The chain and the table at `Interval` read 0 on every line; ε 1e-6 read 0 too.
- Every printed case has φ below Kε taken as a bare number (e.g. φ 9.6e-12, lengths 8.1 m and 5.4 m, ε 1e-12).
- Cause, BY-INSPECTION (likely): `EndRunRead::Plane` decides `turn.norm()`, a bare sine, against a length band. With the shorter edge over 1 m, sine times length passes the parallel screen while the sine alone does not, so the run is "not certified" and the crossing stands.
- The guard is main's, carried into the lines this PR rewrote. The PR body and the row say "table → 0" with no length qualifier, and `a_pair_far_out` draws 1 mm to 1 m only (`segment_fuzz.rs:488`).
- At body level this is a refusal beside the end's own `VertexOnEdge`. A recorded T contact would be refused for it; that part is by inspection.
- `EndRunRead::Plane` has no row in `docs/predicate-dimension-audit.md`.

**M2. No test pins the far ends. DEMONSTRATED.** `census.rs:8137`.
- Mutant 9 skips `x.ends[1]` in the `EdgesSpan` loop. All 474 `census::` lib tests stay green, in two runs.
- Under it my wide probe reads 101 to 194 wrong crossings per 1,500 chain readings in every regime.
- Every T in the PR's tests puts `a`'s start on `b` (`segment_fuzz.rs:488-512`, and the seven pins at `:595`).

**M3. Nothing goes red when the chain decides a crossing with a distance in the band. DEMONSTRATED.** `census.rs:8153`.
- Mutant 10 drops `held.is_empty()`. All 474 `census::` tests stay green.
- `Stands::refutes` (`segment_fuzz.rs:457`) never refutes a decided answer with a distance in the band. The fuzz asserts "undecided only with a distance in the band" and not its converse.
- The straddle rows that were re-stated (`a_gap_straddle_on_lines_apart_escalates`, `..._are_never_read_apart`) were the pins of an escalation. This is the coverage claim 8 asks about, and it is lost.

**M4. `EdgesBeside` is pinned only by a random draw. DEMONSTRATED.** `census.rs:8159-8170`.
- Mutant 4 (skip the loop) passed the 61-test set and failed one of two `census::` runs, on the fuzz's idle assertion alone.

## NOTE

**N1. The table decides a crossing with an end in the band, where the chain is undecided. DEMONSTRATED.**
- 63 prisms (`probe_body_probe2`): at "E 3ε through `a`", the chain is undecided on 9 of 9 and the table reads a crossing on 9 of 9. The door answers a definite `LoopCrossesItself` on 6 and `LoopSelfMeetingUndecided` on 3.
- Wide probe, lengths 1 mm to 1 m, 3,000 pairs a line (`CAD_FUZZ_SEED=12345`): the table at `f64` reads a crossing on 1 to 11 pairs a line where two ends stand within the band of each other and one is in the zero of the other's line.
- Two Apart/Cross flips under reversing an edge at the `Interval` table, 900 m out. One order flip at `f64`, on M1's ground.
- All of these are refusals either way. But "not joined, so the crossing stands" does give a definite crossing on a pose the band cannot tell (claim 5), and the two carrier paths differ (claim 6).
- The PR body's "the table's 16 … are now that end's" does not hold in general.

**N2. Three statements of the dispatch and the PR are wrong in letter.**
- Claim 4's "the rounding is charged": `crossing_run` charges nothing at `f64`. It is sound to about u·L of the band's edges, with the stored ends taken as truth.
- "Divides by no sine": `nearest_to_line` (`census.rs:8191`) divides by sin² to place the foot that `EdgesGap` decides on, and to give the crossing's reported point. The decided offset is insensitive (0 wrong in my probes), but the sweep table omits its own quotient.
- "Read at its two ends, the greater": mutant 3 (`max` → `min` in `run_on_curve`) changes nothing in 474 tests or in my probe. The end's reading adds nothing beside the hit that made the run.

**N3. One line of the fuzz can catch only one of its three wrongs.** `segment_fuzz.rs:548`. BY-INSPECTION (sure).
- At ε 1e-12 and 900 m the slack is 1.6ε, so `near < eps - slack` and `apart < eps - slack` are never true. That line cannot flag a crossing at an end or a missed crossing.

## Deviations

None from DL5.2, C2, C3 or C5 that I found. The changed readings are disclosed under "What reads differently". Not disclosed: M1's length limit, the coverage in M3, and S3.

## Claims

1. **Held.** 0 wrong chain readings over 1,500 pairs × 8 regimes × 5 orders and directions × 2 scalars, lengths 0.1 mm to 100 m, 0 to 900 m out, skew gaps, ends at, in the band of, or far past the crossing (`CAD_FUZZ_SEED=20261225`). Slack 1e-3·ε + 4u·reach, which is still about 1.5ε at 900 m and ε 1e-12, so that line refutes little.
2. **Held on what I ran.** `line_segments_meet` (passes 1 and 2, then the chain): 0 lost meetings and 0 false ones over the same draws. Every "chain undecided, passes 1–2 all no" case had the lines' gap in the band. `interiors_meet` has that one caller. `planar_interiors_meet`, `edges_meet` and `ContactPlace::of` by inspection only.
3. **Held.** By argument (ends past Kε and least ≤ ε put the unclipped foot inside each, and those feet are the lines' mutual closest points) and by the skew draws.
4. **Held, framing corrected** (N2).
5. **Partly.** Line against line only reaches the new arm; an arc takes the old path. A root placed by a quotient is harmless there. "Gives no wrong crossing" fails by M1 and N1.
6. **Chain: held** (0 definite flips). **Table and chain-against-table: not** (N1, M1).
7. **Held on one family.** Of 63 prisms, the 9 valid ones finish, the 27 touches refuse with `VertexOnEdge` (9 of them main's "crossing"), and none passes that should not. I built no finished solid that main gets wrong.
8. **Rows read correctly; coverage lost** (M3, S4).
9. **Not quite.** N2's quotient and M1's bare sine are on the path and in neither table. I did not re-take the numbers in the filed rows.
10. **Mutants** (`MUT`, one binary):
    - killed: swap Zero and Positive at the ends (1); drop one edge's ends (2); one least distance for both (5); never join (6); a Zero gap is no crossing (7); unclipped least (8); an end in the band is "nowhere" (11, by a fuzz test).
    - survived: 3, 9, 10, and 4 in two of three runs.

## Ratings

- **Idiom and structure: 4.** One door question, one run of readings, the two enclosure readers gone; `nearest_to_line` shared with `overlap_gap`.
- **Tests: 3.** Exact oracle and both scalars, and the table's revert is killed (mutant 6), but M2, M3, M4 and N3.
- **Honesty of docs and comments: 3.** "Not checked" is candid; "table → 0" and "divides by no sine" overstate.

## Style

Questions exercised: Q1 to Q8. ★ marks the ones that matter most.

- ★ **S1 (Q1, likely).** The part of a vector square to an axis is spelled again twice: `census.rs:8175` `off_axis`, and the `square` closure at `carrier_distance.rs:1061`. It is already at `lean.rs:178`, `cover.rs:834`, `cone_search.rs:237` and `square_search.rs:92`. `run_on_curve`'s three lines and `nearest_to_line` are two homes for a line's offset from a line. Class: look wherever a fix re-poses a reading in both crates.
- ★ **S2 (Q6, likely).** The sweep's pattern could not see the PR's own quotient or the bare sine. A sweep by dimension (a sine decided against a length band) would have found M1. Class: other `decide(..Plane.., norm of a cross of two unit vectors)`, such as `carrier_distance.rs:1089`.
- **S3 (Q4/Q6, unsure).** `EdgesSpan` and `EdgesGap` now measure other quantities. `docs/K-REPORT.md` (about `:1550`, `:3102`, `:3203`) and `tools/k-lint/tests/threshold_provenance.rs:748-861` rest the zero-side ceiling on `pm_census_ee_span`'s 5.32907e-15. I did not find the name mapping, so this may not bite.
- **S4 (Q3, likely).** `a_crossing_is_where_the_reading_placed_it` (`census.rs:31038`) lost its "computed again is wider" assertion and its "red where" sentence. What is left cannot go red for a reader that computes its own point.
- **S5 (Q1/Q4, sure).** `shared_end` (`census.rs:7985`) stands beside `shares_an_end` (`:7239`). `on_one_point_key`'s list of "the census's one test of it" (`:7227`) does not name it.
- **S6 (Q5, likely).** `boolean/mod.rs:1050` words `EdgesGap` as "how far apart two straight edges pass where they come closest". It is now one edge's least distance from the other's line.
- **S7 (Q4, likely).** `scripts/oracles/near_tangent_census_classify.py:126,390` still models `ee_span` as the four reaches.
- **S8 (Q2, unsure).** `crossing_run`'s doc (`census.rs:8100-8128`) is nearly as long as its body, and its share `u·|p|/(Kε)` is the PR body's `u·L/(Kε)`. One is misstated.
- **S9 (Q5, likely).** `run_on_curve`'s doc says "within the zero"; the code refuses in the band too. "The plane through it square to a conic run's" reads wrongly to me (unsure).
- **S10 (Q7, unsure).** `Err(held)` is non-empty only by the flow, so the `AttemptEnd::Unsettled` arm in `crossing_reading` is dead. `let [at, _] = meets[..]` rests on the same convention.

## Executed

- Four local builds of `topo`'s lib tests, with probes appended to the frozen head.
- `probe_probe_wide`, three seeds; `probe_probe_t`; `probe_body_probe2`.
- Baseline `census::`: 474 pass, 3 ignored.
- Eleven mutants: nine over the 61 named tests (`segment_fuzz`, `own_pairs_rows`, `shallow_runs`, `edge_pairs_as_segments`, `edges_meet_rows`, `parallel_reading_rows`); five over all of `census::` (3, 4, 9, 10, 11); three under my probe (3, 4, 9).
- Probes are on `censusread/small-sine-review-X-probe` (two commits, no trailer). Nothing posted. Target directory deleted. `probe.yml` not used.

## Not checked

- Main against head on any suite; the integration tests; ε other than the default at body level.
- The boolean's use, point-in-solid and `edge_gap` (its change is a comment).
- Shared-vertex pairs and `Sym` by execution; `geom-brep`'s own tests under mutants 3 and 6.
- Two bodies on one plane record: `probe_body_probe` is void, because the merged surface key fails `DescriptionNotAdjacent` before the census runs.
- Whether M1 and N1 are exactly main's behaviour.

## Isolation

One `ps` listing showed another lane's command line, a script path under `small-sine-review-X/`. I opened nothing of theirs.

