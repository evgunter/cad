# Review R1: `embedcorner/coincident-tie-to-gate` (PR 8844) at `313c60c87b`

**Verdict: APPROVE-WITH-FIXES.** MAJOR 0 · MINOR 3 · NOTE 6.

The ruling is enacted as stated. Every row the verdict table names
behaves as the table says at ε = 1e-9, 1e-6 and 1e-12, the five mutants
asked for go red where the PR says, and the ci set of topo and sweep is
green at the head. The fixes are a PR-body description that is narrower
than the code, a census row that is red once today's main is merged, and
four test-shape points.

## What I ran

All of it in a private worktree and target directory, at the frozen
head. The probes, the env-switched mutants and the trace are on
`embedcorner/review-coincident-tie-to-gate-R1-probes` (`6956c1e747`);
with `R1_MUT` unset that tree behaves as the head.

| run | result |
|---|---|
| topo + sweep, `--profile ci`, head | 8061 passed, 0 failed |
| the witness set (37 rows: both new topo rows, the keel rows ×5, the floor keel ×2, the closed rim, the rim row, both K-probes, both dimple rows, `tied_vertex::rows`, the M3 row), default ε | 37 passed |
| the same set plus `p10_the_sliver_family`, `CAD_TOLERANCE_EPS=1e-6` and `1e-12` | 20 + 20 passed |
| `p10_the_sliver_family`, default ε, traced | passes; `A ∖ B` refuses `UnrecordedContact` at h = 3e-5, 1e-5, 3e-6, 1e-6, witness `(2, 0, 0)` |
| geom-core endpoint census, head alone | passes |
| geom-core endpoint census, head merged with main `e7c122d35b` | **fails** (MINOR-2) |
| sweep `offer_rows::every_sphere_offer_passes_just_below_it` (slow), head and merge base | fails on both (NOTE-1) |

I did not run the slow set whole, nor editor-core or pncad; the PR's
hosted probes are the only evidence for "no other mover" there.

## Claims

| # | claim | verdict | confidence |
|---|---|---|---|
| 1 | The verdict table is complete and right | HOLDS for what I could run | likely |
| 2 | Tier 3 hands on exactly the coincidences | HOLDS, with the in-band pair of MINOR-1 passing silently as on main | likely |
| 3 | The straight-pair rule (a) is as stated | HOLDS in code; the PR body states it narrower than the code | sure |
| 4 | The gate's reading is sound | HOLDS | likely |
| 5 | The bar | HOLDS, both halves | sure |
| 6 | The test gaps were gaps | HOLDS | likely |
| 7 | The mutant table | HOLDS; the M10 pair can be built | sure |
| 8 | The endpoint census on head merged with main | FALSIFIED against today's main, by main's own change | sure |

**Claim 1.** Every named row passes at three ε rows. For p10 the
refusal is a real coincidence: `A` is the disc of radius 2 and `B` the
bore of radius 1 about `(1, 0)`, so both walls' seams are the ruling
through `(2, 0)`, and the trace shows tier 3 reading that pair the same
way with a line overlap, at every refusing `h`. The refused → built
rows assert their own records, bar and (keel, floor keel, closed rim)
volumes; the closed keel ring is the exception (MINOR-3). I found no
mover outside the table in the ci set. One class I looked for and did
not find: a sweep leaf whose profile has a sliver corner. The profile
door refuses it first (`NonSimple { Touch }`, or `Escalated` at
`chord_side`), so extrude never reaches tier 3 with one (probe E).

**Claim 2.** By inspection: a line with an arc is never handed on
(`settle` asks both sides to be of one kind), and two curves are handed
on only where `census::curved_overlap` reads one curve, which M3's row
and `an_ellipse_and_its_osculating_circle_tie_at_higher_order` pin. I
did not build two arcs of different circles inside the band. A
one-carrier pair still refused `CurveAlike`: one whose curved reading
escalates, as the PR says. A pair passed silently: MINOR-1.

**Claim 3.** `SubBand` is a subset of main's `StraightPair` pass: it is
reached only from a straight pair read `CurveAlike`, which main passed
whole, so nothing main refused reaches it. On the K-probe, M9 (no
`same_way`) hands on `(2v1, 6v1)` and `(7v1, 10v1)`, so
`line_overlap` does read ε-scale corner edges as overlapping. That is
the parallel screen's lever, sine times the shorter span, reading Zero
for any angle on a span near the band; `same_way`'s cosine at the same
lever is what excludes them. Together the two admit only a shorter edge
within the band's zero of the other's line and pointing along it, which
is a coincidence in the tolerance model. Sound as a pair; neither alone
is a carrier test (NOTE-5).

**Claim 4.** `unbacked` matches the pair exactly in either order (M7
red). Shared bounds back nothing (M5 not re-run; M1's rows cover the
same refusal). A backed wrong-side pair refuses
`CoincidentWedgesOverlap`: lines in probe B (the slit reverted in the
pinch, its keel recorded beside the pinch's records, five poses), curves
in the PR's reversed-keel row. The `⊔` gate: probe C, NOTE-4.

**Claim 5.** Tied: probe B above, and the PR's row. Untied: probe A,
the unequal pinch grafted as a cavity, finishes `Tier3` with no record
and `Tier3Prime` with its vertex–edge record alone, and refuses
`CoincidentWedgesOverlap` once the overlap is recorded. Its two edges
sit on two vertices, so tier 3 has no tie to find; it is the gate-search
row's case as the PR says.

**Claim 6.** Each of the ten changes swaps
`finished(.., Body::clone(..))` for the finished body the door
returned, and keeps the assertion that followed (the volume, the entity
counts). None weakens one.

**Claim 7.**

| mutant | red, as run here |
|---|---|
| M1 | both new topo rows, four keel rows, the rim row |
| M4 | four keel rows, the floor keel, the closed rim, the rim row, and both dimple rows |
| M7 | `the_slit_keel_handed_no_record_refuses_unrecorded_at_the_gate` |
| M8 | both K-probe rows |
| M9 | both K-probe rows |
| M10 | none |
| M3 | `an_edge_spanning_less_than_the_band_reads_at_the_pairs_reach` |

My M4 and M8 mutate the caller's closure, not `settle`, and do not red
"the unit row" the PR lists for them (MINOR-3). The M10 pair: MINOR-1.

**Claim 8.** MINOR-2.

## MINOR

**MINOR-1. `Settled::SubBand` is not only the sub-band pair, and the PR
body says it is. DEMONSTRATED** (probe D, `sure`).
`crates/topo/src/tied_vertex.rs:481-487`, `:599-606`.
A prism over `[(0,0), (2,0), (2,2), (1e-3, η)]`, described as
intersections, finished bare:

| η | tier 3 | `finish` at head | `finish` under M10 |
|---|---|---|---|
| 5e-10 (Zero) | Ok | `UnrecordedContact` ×2 | `UnrecordedContact` ×2 |
| 5.5e-9 (in band) | Ok | **`Ok(Tier3)`** | `UnrecordedContact` ×2 |
| 3e-8 (decided apart) | Ok, no tie | `Ok(Tier3)` | `Ok(Tier3)` |

The middle row's shorter arm is 1e-3, a million bands long, and its
sense is decided the same way; it reaches `SubBand` because the census's
parallel screen escalates. So the undecided reading finishes silently
between a refusal and a decided pass. That is main's pass and inside
ruling (a), and the lane's P3 row describes this pair, so I do not rate
it higher. What is owed:
- the PR body's "two straight sides on an arm shorter than the band,
  whose sense is undecided" names one of the arm's two cases, and the
  open P2 row's title names the same one;
- the variant's name says sub-band for a pair that is not;
- this fixture is the row the P3 file asks for. It is hand-built: the
  profile door refuses the same sliver, so "otherwise legal" may mean a
  body no sketch door makes.

**MINOR-2. The endpoint census is red on the head merged with today's
main. DEMONSTRATED** (`sure`).
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
passes at `313c60c87b` and fails on its merge with `e7c122d35b`:
`crates/topo/src/injective.rs` counts 366 reads against 364 pinned. The
PR does not touch that file and main changed it by 140 lines without
moving the pin, so the move is main's. The PR's claim was true when
written and is not now; the merge will meet it.

**MINOR-3. Four test shapes that pin less than they read as pinning**
(`likely`).
- `crates/sweep/tests/review_4831_probes.rs:623-634`: `seams_unrecorded`
  admits the refusal for `A ∖ B` at any `h`, including 1e-2 and 1e-3
  where it builds today. A regression that refused every `h` this way
  passes.
- `crates/sweep/tests/bool5r2_wedge_reach.rs:163-168`: the assertion
  went from "tier 3 refuses, naming `CurveAlike`" to "no finding is a
  `TiedVertexUnread`", which `Ok(())` and any other refusal both satisfy.
- `crates/topo/src/tied_vertex.rs` `rows::a_pair_along_one_carrier_is_handed_on_and_two_curves_refuse`:
  it hands `settle` a constant closure, so it cannot go red on what
  `tied_vertex_errors` composes (`same_way && line_overlap`, or the
  curved reading). Its doc says "Red if the one-carrier reading is
  skipped".
- `crates/sweep/tests/a_curved_keel_in_the_plane.rs`
  `a_curved_keel_closed_at_both_ends_records_its_ring`: a refused →
  built row that reads the record and the bar and no volume.

## NOTE

**NOTE-1** (`sure`). sweep
`offer_rows::every_sphere_offer_passes_just_below_it` (slow set) fails
at the head and at the merge base `7f7d3e3258` with the same four
`apart_*_in_the_zero_band` offers. It is main's, and the PR body's list
of reds on the base does not name it.

**NOTE-2** (`unsure`, by inspection). `census::unbacked` asks for an
edge–edge record of the pair. The census's own overlap lanes also let a
confirmed face pair that holds both edges answer for the meeting
(`Declared::confine`, `census.rs` `pair_edge_edge` and
`pair_curved_edge_edge`). A tied coincidence inside a recorded coplanar
face pair would then refuse at the gate where tier 3′ accepts it. No
ci row does this.

**NOTE-3** (`sure`). The standalone tier-3 doors drop the hand-off:
`validate_geometric`, `geometric()` (`validate.rs:7204`, whose
`Geometric` keeps the untaken list) and pncad-py's `validate_geometric`.
For a curved coincidence that is a new pass where main refused
`CurveAlike`. The dimple rows in the table show it; the PR's sweep of
"readers of a tie that is not a fact" does not list these doors.

**NOTE-4** (`sure`, probe C). Through
`finish_assembled(Assembled::of_solids(..))` the slit, and the slit
reverted with its wedges overlapping, both finish `Ok` at `Bar::Tier3`
with one `UnrecordedContact { EdgeEdgeOverlap }` finding and no side
read. So "its census reads every overlap" holds as finding it, and the
join refuses nothing, as `[assertions]` has it; step-import refuses on
the finding. The `Tier3Prime` claim is unaffected.

**NOTE-5** (`likely`). `census::line_overlap` alone reads any two line
edges near the band's length as overlapping (claim 3). Its doc calls it
"whether pass 5 reads line edges overlapping along a length" with no
word that the answer is meaningful only beside `same_way`.

**NOTE-6** (`likely`). The two orderings of a pair are normalised three
ways: `tied_vertex.rs:612-616` by hand, `census::ordered`, and
`unbacked` testing both orders of an already ordered pair.

## Spec deviations

- Reported by the PR: the stale shared-bounds premise; ruling (a); p10.
- Silent: none found. The PR body's description of `SubBand` is narrower
  than the code (MINOR-1), which is a description gap and not a change
  of behaviour against the ruling.

## Rubric

- **Idiom and structure: 4.** One `Coincident` arm, the decider passed
  as a closure, the list taken once at each gate; the hand-rolled pair
  ordering and a third line reader are the marks against.
- **Test quality: 4.** The witnesses pin the contract in both directions
  (recorded, bare, reversed) and nine mutants have a red row; MINOR-3's
  four shapes and M10's missing row are what is short.
- **Doc and comment honesty: 3.** The module docs match the code, but
  the PR body and the variant name understate `SubBand`, and two
  standing texts were left saying the gate searches nothing.

## Style

Exercised: Q1, Q2 (the reconcile-two-spellings half), Q3, Q4, Q5, Q6,
Q7. **Q8 not done as written**: the largest touched files are
`census.rs` (24.7k lines) and `validate.rs` (21.5k); I read
`tied_vertex.rs` through its production half and the touched regions of
the rest, not a whole file end to end. Q2's blame half not exercised.

- **Q1, a third reader of "do these two lines overlap".**
  `crates/topo/src/census.rs:5669-5683` (`line_overlap`, at `:5674`) calls
  `ee_meeting` and matches `Meeting::Overlap`; `parallel_overlap`
  already reads one pair that way for `collinear_overlaps` and
  `line_holds_another_edge`, and settles an in-band screen differently.
  The new doc calls itself "the line twin of `curved_overlap`", while
  `collinear_overlaps` calls itself "the curved twin" of the other
  family. Two twin claims over three readers. `likely`.
- **Q4, the bar's doc.** `crates/topo/src/validate.rs:11704` (`Bar`): "No gate
  yet searches a body for a meeting its records do not state". The gate
  now raises a tied coincidence no record states. The sentence rotted;
  the code is right. `likely`.
- **Q4, the gate-search row.**
  `work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`,
  "Where the code stands": "It searches for no meeting, so it raises
  none that no record backs". The PR leaves the row untouched and sends
  the untied case to it. Same class as the line above; I would look at
  every doc that quotes `Bar::of_gate`. `likely`.
- **Q5, "no finished body holds it".** True of `AtRestBody`.
  `Tier3Facts` is public and `geometric()` returns one with the list
  still in it; nothing reads it there. `sure`.
- **Q7, the fact struct as a courier.** `Tier3Facts` is documented as
  what tier 3 kept, and now also carries a list that is by definition
  not a fact and must be drained by each gate. Two gates drain it by
  hand, one with `drop(..)` and a comment. A return value beside the
  facts would not need the comment. `unsure`.
- **Q7, a silent empty witness.**
  `crates/topo/src/census/confirm_only.rs:119-121`: a vertex key that
  does not resolve yields `String::new()` for the witness. The key came
  from tier 3 a moment before, so it cannot dangle, and a fail-loud
  codebase would say so. `likely`.
- **Q3, the M7 row's message.**
  `crates/topo/tests/a_doubled_line_does_not_revert.rs:913`:
  `expect_err("… a record of one keel edge backs the keel")` states the
  failure as if it were the expectation. `sure`.
- **Q6, the M10 row.** The deviation is disclosed and filed as P3 with
  no unit named for it. It now has a fixture (MINOR-1). `likely`.
- **Q2.** `tied_vertex.rs:481-487`: the `SubBand` doc spends five lines
  saying what the variant is not and cites a work row by path; the
  variant itself is two words. Length of that kind is the mild evidence
  the brief asks to flag. `unsure`.
