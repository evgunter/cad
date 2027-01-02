---
id: a-reached-cap-has-no-typed-refusal-of-its-own
kind: issue
title: A cap reached has no typed refusal of its own: each cap types its own, some stand as Limit (the not-yet class), and the caps are fixed constants
status: dispatched
opened: 2026-12-11
priority: P1
cost: H
blocked_on: [work-is-counted-in-one-unit-where-it-is-done, whether-a-boxs-drive-and-a-range-search-are-one-question-each]
refs: [which-searches-does-no-question-hold]
---


## The finding

Every iteration or work cap in the kernel types its own refusal:
- the image function's knot-insertion cap: `IMAGE_ROUNDS`/`IMAGE_KNOTS`, `ImageRefusal::Miss`, in limb 2's words, on PR 7537's `carrier_image.rs`;
- the SSI sweeps' `CellBudget`;
- the box drive's `Budget`;
- the measurement door's budget (`[tolerance.measure]`, the only caller-stated one).

They stand under different classes:
- Some render the not-yet ending (`geom_core::ladder::Ending::NotYet` → `Refusal::Limit`; `geom_brep::recourse::not_yet`), which is for a way through the kernel has not written.
- Some read as something else entirely: `work/boxfinish/a-budget-refusal-drops-the-node-it-stopped-on.md`, `work/certread/a-gate-rejection-of-a-decided-enclosure-bisects-to-budget.md`.
- The image cap reads as a refusal of the edge.

Every cap but the measurement door's is a fixed constant.

## Decided (Ev, PR 8918, 2026-12-11)

- **A cap reached is a typed failure, never a panic.** "It will always be possible to have something complex enough that it exceeds iteration caps."
- **There is one consistent typed way to say a cap was reached.** "We should have a consistent way to indicate typed failures because of hitting a cap."
- **It is not "not yet".** "If 'not yet' is for things that aren't implemented, i don't want it here, if it's something that will always remain reachable in principle." A larger cap reaches it, so it is its own class, apart from the not-yet ending.
- **The caps become configurable.** "The caps should eventually be configurable."

## What is owed

- The design: one cap-reached refusal. It names the cap and its value and carries how far the work got. It gets a standing and an ending of its own, whose recourse is the cap. Caps are read from options rather than constants.
- A census of the kernel's caps, moved onto it.

The first user is SSIEDGE's follow-on to PR 8918: on a spline chart, an image whose refinement reaches its cap ends with this refusal and never refuses the edge.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  Ev decided on PR 8918 that there is one way to say it, and each new
  cap adds another.

## The design (2026-12-23)

PR 10010, approved by Ev on 2026-12-23. Weighed by two designers in three rounds, who agree. The rule is in
`docs/DESIGN.md` `[failure]`, with `[loud-failure]`, `[failure.taxonomy]`
row 6, `[tolerance.recourse]` and `[tolerance.measure]`. It changes one
thing in what this row asked for: a search that *stalls* is not a cap
reached, since a larger cap would not help it.

**The means, for whoever builds it:**

- One counter in `geom_core`, which grows out of `bisect::Budget` and
  `descent::Work`. When it runs dry it leaves a token in the refusal: the
  cap's name, its unit and the amount allowed. What was reached rides in
  the question's own refusal, as its own kind of reading.
- `Refusal::Capped`, the standing, is made only by a loop that has a
  floor or a stall rule, which speaks first. A loop that has neither keeps
  its kernel-limit ending, with the token as its payload. So a script
  retries on the standing and never on the token.
- The standing ranks first among a ladder's kept refusals.
- The factor is a whole number, at least 1, and an argument from the
  public call down to the question that makes the counter: a refusal that
  depends on it is part of what a function returns (`Tol`'s docs give the
  same rule for ε). It is no part of `Band` or `Tol`, enters no key, and
  does not touch a budget that a caller states itself.

**Units, each right by itself:**

1. The class, the factor and the offset fit, about 24 signatures. The fit
   has every part already: its stall is an arm of its own, and more work
   continues the same rounds. `validate::classify_offset_fit` files its
   `WallReached` as in band today, though no band decided it.
2. The suites run with every cap halved and doubled, comparing the bits of
   whatever answers at both. It says which sites unit 3 has to cover.
3. The sites where a spent bound starts another construction. Read in the
   code and not run; no input is known that shows one:
   - `carrier_image`'s second build, with breaks where the path lands on a
     side: the first build's bounds are part of the construction, with
     constants of their own (`UNBROKEN_ROUNDS`, `UNBROKEN_KNOTS`), and their
     docs say so. The two builds stay until limb 3 links a tube along a side
     (`work/sectarms/a-rim-arc-standing-off-its-wall-misses-its-own-corner-at-1e-12.md`),
     since a break at every landing makes edges refuse that certify;
   - limb 2's `BoundStop::Work`, which `ssi/refine.rs` answers with a refit
     and `ssi/ends.rs::branches` with the march: part of the construction,
     so its docs say so;
   - limb 3's cover, whose spent bound passes on to a narrower tube: the
     same;
   - `spline_implicit`'s `Declined::Budget`, which hands over to the whole
     reading, though more cells might have found the section in the band:
     the same, with a constant of its own, since it shares `SSI_MAX_CELLS`;
   - whatever refuses a section's Hermite candidate, which `ssi/ends.rs::branches`
     answers with the march, and `Banked::closed_loops` with a later seed:
     `IMAGE_ROUNDS` and `IMAGE_KNOTS`, `chart_cover/laps.rs` `LAY_ROUNDS` and
     `LAY_PIECES`, and `geom`'s `INVERT_MAX_CELLS`, spent where the image's path
     is entered (`carrier_image::entry`).
4. The bounds that mix a stall with a cap: `carrier_image::capped`,
   `ruling::spent_on`, the `Resolution` arms.
5. A floor for each piece walk that has none, after which it takes the new
   standing.
6. The other sites, by census (about 150 constants, of which about a third
   can end in a refusal), and then a gate: no counted loop outside the
   counter. Each bound gets its class there, the 418 of the list below
   ("Units 2 and 3"), and the sites that "What the reading finds" names go
   first. First among those, the ones where a larger cap can turn an answer
   into a refusal: `validate.rs` check 6 with `spline_trim`'s `CHART_RUNGS`
   and `AREA_PIECES`, whose exemption for a spent budget is disclosed on
   `CurvedSenseInverted`, with `TILE_READS`, and the symbolic tier's caps.
   A bound that is part of the construction says so in the one phrase that
   the gate can look for: "**Part of the construction, and no cap**
   (`docs/DESIGN.md` `[failure]`)".
   The phrase is prose, and nothing checks it until that gate stands: a bound
   with neither the phrase nor "A cap" looks like one that nobody has read.
   `CLOSE_DEPTH`, `RAY_STEPS` and `RIM` were three such until a review found
   them.
   A cap beside a construction bound of the same size has to be a type of its
   own, `geom_core::work::Cap`, or a reader handed the wrong one of the two
   gives the same answer until a factor scales the caps. Still a plain number,
   since `Cap` counts in `usize` and a depth here is a `u32` that
   `Budget::implied_by_depth` takes too: `ssi/four.rs` `ROW_DEPTH`, beside
   `COVER_ROW_DEPTH`. It is for the unit that hands the factor there.
   When a question under a ladder first reaches a cap, look again
   at what unit 1 left ("Left for unit 6", below).
7. An evaluation reports the factor that its answers needed.
8. **Weigh one shared cap** in place of a cap for each question. Ev on
   PR 10010: "a shared pool is fine and may be better; it's totally
   legitimate for whether a face runs out of budget to depend on how much
   budget was used before it started (since, per 2, it doesn't affect
   geometry)". That was the only reason the PR gave against one.
   - *For it:* a hard face gets what the easy ones leave, so fewer
     refusals for the same total; and the total is what bounds the wait.
   - *What it has to meet:* which questions are refused is an output, so
     no thread schedule may reach it (`[determinism]`): faces walked in
     parallel take fixed shares, or settle in slot order. The caps count
     in unlike units (samples, cells, rounds), so they need a common one.
     One operation is the widest it can span as it stands, since an
     evaluation takes finished operations from its cache, and a wider
     pool would answer by what was cached. A budget that a caller states
     for a measurement stays its own.
   - *When:* after unit 2, whose runs show how far the questions stay
     from their caps. Until then unit 1 hands the allowance down as one
     opaque value, so that a pool changes what is in it and no signature.
   - *Weighed 2026-12-25* by three designers, who agree: a cap for each
     question, shared by its parts and by no other question. Asked on `[ev]`
     PR 11000. What the weighing gives the units under either answer is below
     ("What the weighing of a shared cap gives the units").

## What the weighing of a shared cap gives the units (2026-12-25)

From the second reports of the three designers (`briefs/fork-pool/` on
`scalar/briefs`). None of it waits on PR 11000's answer. The reasoning about
kept answers was read off the code and shown by no run, since no factor
reaches a memoized reading today.

- **What is stored, compared or keyed holds the factor.** `WorkAllowance` is
  only handed down by value, and loses `PartialEq`, `Eq` and `Hash`, so that
  the compiler keeps the way open for it to borrow a stop, or a shared count.
  `RanOut` then cannot hold an `Allowed`. The sites: `Replay::gate`
  (`finish.rs`), `injective.rs`, `bound_side.rs`, `solid_contain.rs`.
- **A kept answer keeps its need**, and is served only where the allowance
  covers it. Otherwise a run at 4 leaves an answer in a thread's memo
  (`geom_brep::memo`) that a run at 1 gets on that thread and is refused on
  another, against `[determinism]`.
- **A kept refusal keeps its factor**, and is served at that factor alone.
- **A hit costs the question what a miss would**, as a decision replayed from
  a memo is counted already. Otherwise what a question spends, and so whether
  it is refused, follows what was kept.
- **A depth is a floor only where a finer reading could not narrow the
  question.** Any other depth is a cap in disguise, and becomes the count that
  it implies: halvings that keep one piece add up, and halvings that keep both
  do not (`PAIR_BOUNDARY_DEPTH`, `patch_halvings`, `ROW_DEPTH`). To call one a
  floor would tell the caller that more work cannot help, which is false.
- **Where a step asks searches of its own, the outer cap counts what they
  spend.** Otherwise a factor of 2 doubles both counts, and the worst case
  grows fourfold. The case met is on `embedgate/gate`
  (`the-at-rest-gate-grows-without-bound-on-a-near-tangent-sliver`), whose
  answer is `Budgets::max_decisions`.
- **A refusal within one question names what is undecided**, and says what
  spent the cap where that is another part. It does not name the first part on
  the list (`a-budget-spent-before-the-walk-names-the-first-pair-not-the-one-that-spent-it`).
- **The docs of `work_factor` say that a run at 2 may take far more than twice
  as long.** The twisted loft was refused in 2 s at 1, and built in 400 s at 2.
- **Order:** the ruling sweep goes first. The roughly 750 signatures under the
  wall's image wait until a caller is shown to meet those caps, or until a stop
  inside an operation has been weighed: doubling every cap gained very few
  answers in the runs above, so the stop may be the better reason to thread
  them at all.
- **A stop inside an operation** is
  `work/doctail/a-long-operation-reports-no-progress-and-cannot-be-cancelled.md`.
  Its P2 rests on nobody being known to need it. If PR 11000 says that the wait
  is the caller's to end, the rule rests on it, and its band is looked at again.

## Unit 1 (built 2026-12-23)

The class, the factor and the offset fit are in. The names later units
build on: `geom_core::work` (`Cap`, `WorkAllowance`, `Counter`, `RanOut`)
and `geom_core::descent` (`Descent`, `Capped`), and the standing
`Refusal::Capped`. A question that takes the factor asks
`WorkAllowance::of` for its cap; one that no call hands an allowance yet
states `Allowed::fixed`, which is how the hull subdivision, the cover, the
section refinement and the quadrature stand.

Decided on the way, for the units after it:

- **A cap met on an idle round is not a reached cap.** The stall rule lets
  one idle round pass, so a cap there is neither finding: nothing shows
  that refining still narrowed the bound. The fit refuses it as
  `IdleAtWall`, the kernel's limit, with the cap as a payload. More work
  can answer such a fit all the same: a ruled patch that twists by 0.2, a
  megametre from the origin, is `IdleAtWall` at 1 and fits at 2
  (`d = -0.05`, a tolerance of 1.07e-9).
- **A fit with no finite bound yet can still be narrowing.** A round's
  progress (`geom_core::descent::Reach`) is the share of the question with
  no bound yet, and then the bound. So the fit has two refusals for a cap
  met with cells still open: `OpenAtWall`, a reached cap, where the last
  round closed some of the chart, and `BoundNotFinite`, the kernel's limit
  with the cap as a payload, where it did not. The share is of the question
  itself, by a measure that cutting it finer leaves unmoved: the chart's
  area, not a count of cells, which one marking moves with nothing newly
  bounded.
- **What that costs:** where no cell has closed when the work runs out, the
  loop cannot tell a fit that more work answers from one that none does,
  so it claims no cap and a script that retries on `Capped` alone stops.
  The quarter cylinder at a tolerance of 1e-3: `d = 1e-8` is a reached cap
  at a factor of 1 and fits at 2; `d = 1e-9` is refused as the limit at 1
  and 2 and fits at 4; `d = 1e-12` has every cell open up to a factor
  of 32.
- **A `Capped` comes out of a `Descent` and a token whose cap the factor
  reaches**, and is never a literal. `Descent::ended` asks the stall
  first. That the `Descent` is the loop's own is a rule for whoever writes the loop: a
  `Descent` of one round made on the spot would claim one too. A loop with
  no stall rule gets one first (unit 5).
- **A refusal crosses no factor, and an answer crosses any.** A prior
  serves no refusal, nor a part's row that holds one, a drive's store is of
  the factor that it was filled at, and a build of record that refused anything, a cap reached or not,
  is the record of runs at its own factor alone.
- **A refusal that holds another answers for its cap.** Which refusals of a
  node hold one is one list, `NodeErrorKind::holds`, which `capped`, the
  chain of carried refusals and the viewer read.
- **A fitted face is measured at rest, not fitted again**, so its check
  takes no factor. That is the fit alone: the injectivity question and the
  clearance walk are asked at rest too, each with a pair budget of its own
  that a later unit takes up.
- `bisect::Budget` stays (unit 6): its loops have no stall rule to speak
  before it.

Measured, for whoever sizes the caps:

- A shell whose walls are fitted costs far more after the fits than in
  them. The twisted loft of `sweep`'s rows, shelled at 0.05 m in a release
  build: about 3 s for a wall's fit to reach its cap, and one to four
  minutes for the shell where the fits certify, in the sections between
  them.
- A shell refused at the fit's cap and built at a larger factor: `sweep`'s
  twisted loft turned by 0.6, shelled at 0.05 m at ε 1e-9, on main as merged
  on 2026-12-24. At 1 it is a reached cap after 2 s, and at 2 it builds in
  400 s of a release build, so no test runs it. Others whose walls fit at 2
  stop at a section of the fitted walls instead, as some that fit at 1 do
  (turned by 0.5, or by 0.3 at ε 1.3e-10):
  `work/shell/a-shelled-loft-stops-at-a-section-of-its-fitted-walls.md`.

Left for unit 6, none of it reached while the offset fit is the only
question that is capped, since no ladder asks it:

- **These file a reached cap with another class**, and each has to say which
  is right once one can arrive. With an abort: `boolean/join.rs`,
  `boolean/shell_witness.rs` and `solid_contain.rs`, in their match on
  `Ranked`, and `link.rs` in the second of its two. With a limit:
  `chord_join.rs`, and `link.rs` in the first. With an unsettled question:
  `ray_walk.rs` (twice), `stands.rs` and `boolean/stretch_reading.rs`.
- **`topo`'s `clearance.rs` has a bound of its own**, `NEAREST_STEPS`, added
  after unit 1 was built and not on the counter. It is construction ("What the
  reading finds").
- **That list is from a search for `Ranked::Capped` and `Refusal::Capped`**,
  so a `_` arm or a `matches!` that names neither is not on it.
- **A ladder can keep a reached cap and answer at a later rung.** Its answer
  is the same at any factor, but the evidence kept on the way is not, so a
  log that prints it differs by factor.
- **At the largest factor there is no larger one**, and the recourse still
  asks for one (`Capped::lever`). A token with no factor would claim no cap
  there, which makes `IdleAtWall`'s and `SeedOverCap`'s words untrue in
  turn, for a factor of four thousand million.

## Units 2 and 3: the list and the runs (2026-12-24)

Both at main `101e25b51`. The switch and the recorders are on the branch
`scalar/cap-switch-scratch`, which is never merged: unit 6 can reuse them.

### What the runs show

Every cap that the switch reaches (177 names) was scaled by `CAP_SCALE`,
first all together and then one at a time to name the one that moved an
answer. 21 doors (sections, curve pairs, images, fits, booleans, splits,
shells, blends, lofts, tessellation, a document's nodes) each record a digest
of what they were asked and of what they answered. A **hit** is a door that
answers at both sizes with different bits.

**Two unchanged runs agree**: 581,655 calls answered in both, no hit. Two
rows were set aside, `valid_bodies_shell_at_both_certifying_scalars` and
`the_certified_doors_form_at_the_symbolic_tier_and_answer_the_base_bits`:
every number agrees, and the name of a `Sym` minted outside a session does
not, as `sym/mint.rs` says it will not. It repeats on one thread.
So it is no `[determinism]` finding.

| Run | Answered at both | Hits | Rows with a hit | Answers lost | Answers gained |
|---|---|---|---|---|---|
| Fast rows, half | 108,100 | 120 | 18 | 2 | 0 |
| Fast rows, twice | 108,329 | 26 | 6 | 0 | 4 |
| Slow rows, half | 470,703 | 355 | 72 | 188 | 0 |
| Slow rows, twice | 472,973 | 54 | 20 | **2** | 11 |

A lost answer at half is what a cap is for. A lost answer at twice breaks the
rule as much as a hit does.

**At twice**, by the one cap that moves it, with what differs:

| Cap | Calls | What differs | An input |
|---|---|---|---|
| `carrier_image::IMAGE_ROUNDS` | 12 | **another construction**: 24 rounds build the image with a break, 48 clear the first build with more spans and no break | `carrier_image_rows::a_line_overrunning_an_open_side_is_pressed_against_it_within_the_band`, `::an_arc_starting_short_of_a_seam_is_pressed_against_it_within_the_zero` |
| `one_foot::SEARCH_STEPS` | 2, and 2 lost | a foot's parameter by 1e-15, and so two meetings that answer at 32 steps **refuse at 64** (`Straddle`) | `thin_far_rows::a_thin_far_ellipses_level_reads_no_definite_verdict_against_the_truth` |
| `ssi/node::KRAWCZYK_ROUNDS` | 1 | the node's point, and with it the carriers that end there, by up to 5e-12 | `node_rows::a_nearly_osculating_node_is_carried_to_and_certified_at_rest` |
| `one_foot::REFINE_STEPS` | 43 | parameters and margins whose value is zero, by at most 1e-34; they reach the knots and vertices of built bodies | `curve_pair::meet_rows::coplanar_conic_rims_tangent_at_a_vertex_meet_once_there`, `rim_star_nodes::a_trace_between_two_edges_in_one_sector_answers_as_seams_off`, `a_lofted_cylinder_less_a_ball_on_its_axis_holds_its_closed_form` |
| `projection_policy::PROJECT_MAX_ITERS` | 5 | coordinates whose value is zero, by at most 1e-20 | `verbs_offc_consumer::a_micro_edit_of_an_interior_control_point_is_refused_at_rest`, `m5_pr7_ssi::a_branch_beside_a_close_crossing_is_sampled_by_its_own_curvature` |
| `carrier_image::CROSSING_HALVINGS` | 6, of which `IMAGE_ROUNDS` moves 2 as well | a break knot, by 1e-20 | the second row of `IMAGE_ROUNDS` |
| `pair_section/spline_implicit::BRACKET_HALVINGS` | 7 | a pad alone, by 2e-29 | `node_rows::a_generic_node_is_listed` |
| `compose/patch.rs`, `frank_wolfe`'s 64 | 5 | a certified sup alone: an enclosure, so allowed | `offset_fit::the_bumpy_patch_certifies_a_micron_offset_below_a_nanometre` |

One more call moves at twice, a boolean at boxed `Sym` under `SEARCH_STEPS` or
`BRACKET_TRIES`: its intervals are the same bits, and only its nodes' names
differ.

**At half** these move besides, and none of them moves at twice, so the size
stated today is past the point where they stop changing on every input run:

- `pair_section/ruling::SETTLE`, 77 fast calls and 19 slow ones: a cut end or a
  touch's angle, mostly by 1e-15, and by 8e-5 at one end near infinity;
- `CROSSING_HALVINGS`, 95 calls: a break misplaced by 1e-11, and then other
  knots;
- `ssi/boundary::STRIP_PIECES_LOG2`, 3 calls: another strip's reach, and one
  answer lost;
- `STEP_HALVINGS` and `BRACKET_TRIES`, one call each, and two answers lost.

One row at half is moved by two caps together and by neither alone,
`SEARCH_STEPS` and `REFINE_STEPS`, both construction (below):
`curved_coincident_fates::a_slanted_rod_and_a_coaxial_rod_are_cut_alike_in_either_order`,
2 calls of `curve_meet`.

**Of the four sites that unit 3 names, the runs show the first alone.** The hull
subdivision (`SSI_HULL_WORK`, spent in 8 of the rows compared) and the
section's cells (`SSI_MAX_CELLS`, in 3) moved no answer. The cover's work is scaled
and its spending is not measured.

### What the runs do not see

- **Left out:** the slow rows of `editor-core`, and the 370 slow rows that fail
  on main, take more than 12 s, or outrun 30 s, since each says less about
  a section or a fit than it costs. 1,128 slow rows reach no recorded door.
  13 of the slow rows ran out of their minute at twice: what they had
  recorded by then is compared.
- **164 of the 370 outran their 30 s in the base run, and were compared
  nowhere:** 92 of `sweep`'s, 38 of `topo`'s, 21 of `geom-brep`'s, 12 of
  `mesh`'s and one of `geom-core`'s. They are named in
  `capscale/timed-out.txt` on the scratch branch. One of them,
  `rest_rows::a_leaning_rims_answer_does_not_turn`, is a row that the single
  build of `carrier_image` broke ("What unit 3 did").
- **An image was recorded at one door of four:** `pcurve_cache`'s mint. The
  images of an edge certified at rest (`edge_nurbs.rs`), of a node's end
  (`ssi/ends.rs`) and of a section's branch (`ssi.rs`) show only through what
  a recorded door around them answers, and a row that certifies an edge
  directly has none around it.
- **The rows are the inputs.** A cap that no row spends is not tested by this.
- `mesh` is thin: 71 calls of `tessellate`, since most of its rows ask an inner
  function. `MAX_PIECE_ASKS` and `MAX_CORRECTION_ROUNDS` are untested by it.
- Doors that measure (mass, a fitted bound, a node that measures) are recorded
  and are not in the counts, since more work may narrow what they answer.
- Not scaled: patience, ladders and schedules, exact degrees, `RETRY_FORMS`, budgets that a caller states, and floors that are lengths.

### How close each cap came (for unit 8)

The largest share that one question spent, over the fast rows and the slow
rows, rows that hand a loop a small budget of their own included. 118 of the
177 are measured. 82 were reached:

`clearance::coincidence`; `compose/patch::frank_wolfe`; `editor-core/range::STALL_LEVELS`; `geom-brep/carrier_image::CROSSING_HALVINGS`; `geom-brep/carrier_image::IMAGE_KNOTS`; `geom-brep/carrier_image::IMAGE_ROUNDS`; `geom-brep/chart_singularity::WALK_BUDGET`; `geom-brep/contact::DEPTH`; `geom-brep/contact::READS`; `geom-brep/curve_face/composite/walk::BISECTIONS`; `geom-brep/curve_face/composite/walk::DOUBLINGS`; `geom-brep/curve_face/cross::EACH_SCALARS`; `geom-brep/curve_face/end_root::HALVINGS()`; `geom-brep/curve_face/line_patch::CELL_DEPTH`; `geom-brep/curve_face/line_patch::CELL_VISITS`; `geom-brep/curve_face/line_patch::ROW_DEPTH`; `geom-brep/curve_face::MAX_TURNS_READ`; `geom-brep/edge_wedge::SPAN_HALVINGS`; `geom-brep/offset_fit::OFFSET_FIT_SAMPLE_CAP`; `geom-brep/offset_fit::OFFSET_FIT_WORK`; `geom-brep/pair_section/gap::GAP_CELLS`; `geom-brep/pair_section/gap::GAP_FINEST`; `geom-brep/pair_section/ruling::BUDGET`; `geom-brep/pair_section/ruling::COVERAGE_DEPTH`; `geom-brep/pair_section/ruling::SETTLE`; `geom-brep/pair_section/cells::FIRST_CUTS`; `geom-brep/pair_section/spline_implicit::BRACKET_HALVINGS`; `geom-brep/pcurve_cache/projected::MAX_REFINE`; `geom-brep/pcurve_cache/speed::HALVING_DEPTH`; `geom-brep/pcurve_cache/speed::PART_RESTRICTIONS`; `geom-brep/pcurve_cache/spline_incidence::CELL_VISITS()`; `geom-brep/pcurve_cache/spline_incidence::STEPS@575`; `geom-brep/pcurve_cache/trig::MAX_WINDING`; `geom-brep/pcurve_cache::DEPTH@5474`; `geom-brep/ssi/boundary::STRIP_PIECES_LOG2`; `geom-brep/ssi/certify::ESCAPE_ROUNDS`; `geom-brep/ssi/certify::SSI_HULL_WORK`; `geom-brep/ssi/certify::SSI_TUBE_RUNGS`; `geom-brep/ssi/ends::NODE_GRADE_LEVELS`; `geom-brep/ssi/exhaust::SSI_MAX_CELLS`; `geom-brep/ssi/four::ROW_DEPTH`; `geom-brep/ssi/march::SSI_NEWTON_ITERS`; `geom-brep/ssi/node::KRAWCZYK_ROUNDS`; `geom-brep/ssi/one_arc::EXIT_DEPTH`; `geom-brep/ssi/one_arc::EXIT_PIECES()`; `geom-brep/ssi/one_arc::NARROWINGS`; `geom-core/bisect::PIECE_BUDGET`; `geom-core/sym/signed::ENCLOSE_DEPTH`; `geom-core/sym/trig::MAX_HALVINGS`; `geom-core/sym::EARLY_AB_TERMS`; `geom/curves/conic/polynomial/norm::MOST_HALVINGS`; `geom/curves/one_foot::BRACKET_TRIES`; `geom/curves/one_foot::REFINE_STEPS`; `geom/curves/one_foot::SEARCH_STEPS`; `geom/curves/one_foot::STEP_HALVINGS`; `line_incidence::bisect`; `sweep/blend/build::HALVINGS`; `sweep/blend/reach::CELL_BUDGET`; `sweep/blend/reach::EDGE_PIECES`; `topo/boolean/insert::CHOICE_PAIRS`; `topo/boolean/trace::TAKEN_HALVINGS`; `topo/cell_region::NEAR_CUTS`; `topo/census::MINTING_PASSES`; `topo/chain_parity::PIECE_DEPTH`; `topo/chart_region::WITNESS_CELL_CAP`; `topo/chart_region::WITNESS_SEGMENT_CAP`; `topo/clearance/part_distance::FIRST_LOOK`; `topo/clearance/part_distance::FOOT_PIECES`; `topo/clearance/part_distance::FOOT_STEPS`; `topo/clearance/part_distance::LOOKS`; `topo/clearance::CUSP_DEPTH`; `topo/clearance::DEFAULT_MAX_CELL_DEPTH`; `topo/clearance::SEARCH_ROUNDS`; `topo/injective::DEPTH@26693`; `topo/injective::END_READINGS`; `topo/injective::LEAVES`; `topo/injective::NARROW`; `topo/pcurves_rings::HALVINGS`; `topo/pcurves_rings::SHIFTS`; `topo/spline_region::CELL_DEPTH`; `topo/spline_trim::AREA_PIECES`; `topo/spline_trim::TILE_READS`.

(2026-12-24: the last two are gone, and `CHART_RUNGS` with them. What
replaced them is `topo/spline_trim/side::PIECES`, a counted cap whose
reaching is `ChartSideUnread::RanOut`, apart from the floors that end a
reading as `Thin`; and `topo/clear_point::LOOKED`, how many places a search
looks from, on which no answer rests.)

The rest:

`geom-brep/curve_face/carrier_distance::RUN_BUDGET` 62/64; `geom-brep/curve_face/line_patch::CLOSE_DEPTH` 116/128; `offset_derive::bisect` 54/64; `geom-brep/pcurve_cache/projected::LEVER_DEPTH` 20/24; `geom-brep/pcurve_cache/patch::MAX_PIECES` 207/256; `geom-brep/pcurve_cache::TOUCH_ROUNDS` 9/12; `topo/clearance/part_distance::LEAVE_STEPS` 55/80; `topo/clearance/part_distance::TRIM_STEPS` 55/80; `topo/injective::CHAIN_HALVINGS` 14/24; `geom-brep/pair_section/spline_implicit/sweep/critical::REGION_ROUNDS` 36/64; `geom-core/sym/manifest::ATOM_DEPTH` 2/4; `geom-brep/chart_singularity::SAMPLED_DEPTH` 25/60; `min_norm::minor` 3/8; `topo/cell_region::LEADS` 3/8; `sweep/blend/surgery::MISSED_LAYERS` 3/8; `geom-brep/chart_singularity::WALK_DEPTH` 18/50; `geom/surfaces/inversion::INVERT_MAX_CELLS` 20480/65536; `geom-brep/curve_face/spline_face::NARROWINGS` 20/64; `geom-brep/pcurve_cache::WORK@5466` 72/256; `geom-core/sym/turn::STEPS` 1152/4096; `geom-brep/chart_cover::WINDOW_COPIES` 1/4; `geom-brep/ssi/ends::NODE_SETTLES` 12/48; `geom-brep/ssi/certify::NODE_END_HALVINGS` 20/128; `geom-brep/intersect/conic_arc::MAX_HALVINGS` 2/16; `topo/boolean/carrier_touch::CLUSTER_BUDGET` 1/8; `min_norm::major` 6/64; `topo/shell::ARC_SPLIT_BUDGET` 64/1024; `geom-brep/ssi/pair::WITNESS_HALVINGS` 3/48; `geom-core/sym::ALIAS_DEPTH` 2/64; `geom-brep/chart_cover/laps::LAY_PIECES` 2/64; `geom-brep/curve_pair/pose/window::MAX_TURNS` 1/64; `geom-brep/ssi/section::SECTION_SETTLE_ITERS` 1/128; `geom-brep/ssi/four::COVER_CUTS` 1/256; `geom-brep/props/quad/rotational::MOST_SPAN_PIECES` 1/1024; `topo/injective::CHAIN_VISITS` 1/8192; `geom-brep/ssi/four::PAIR_BOUNDARY_PIECES()` 1/262144.

### What unit 3 did

**`carrier_image` keeps its two builds.** The first takes no break where the
path lands on a side; its bounds are now `UNBROKEN_ROUNDS` and `UNBROKEN_KNOTS`,
construction, at the values it shared. `IMAGE_ROUNDS` and `IMAGE_KNOTS` cap the
second build alone, where spending them refuses. No image moves. The runs above
name both builds' rounds `IMAGE_ROUNDS`; what moves there is the first build's.

A single build was tried, with the break taken in the round that finds the
miss. It made edges refuse that certify, and it is out: the readings are on
`work/sectarms/a-rim-arc-standing-off-its-wall-misses-its-own-corner-at-1e-12.md`,
whose end is when the second build can go.

**Said to be construction**, each in its own docs: `SEARCH_STEPS`,
`REFINE_STEPS`, `STEP_HALVINGS`, `BRACKET_TRIES`, `PROJECT_MAX_ITERS`,
`UNBROKEN_ROUNDS`, `UNBROKEN_KNOTS`,
`KRAWCZYK_ROUNDS`, `CROSSING_HALVINGS`, `SETTLE`, `STRIP_PIECES_LOG2`,
`SSI_HULL_WORK`, `SSI_HULL_CUTS`, `COVER_PER_BOX`, `COVER_FLOOR`, and
`REGULARITY_CELLS`, which is the regularity sweep's own constant, no longer
`SSI_MAX_CELLS`. The two-operand touch rounds stopped on `SSI_HULL_WORK` too,
where more work only narrows the enclosure they answer with: that is a cap, and
has a constant of its own, `TOUCH_WORK`. `frank_wolfe`'s 64 and `BRACKET_HALVINGS` move an enclosure
or a pad alone, and need nothing.

### What the reading finds

418 bounds, each with what happens when it is spent: 106 refuse, 91 are counts
and no caps, 84 return what they had reached, 72 leave a question undecided
for the caller, 35 cannot be spent, 16 go on to another route, and 14 are the
size of a format or of a cache. Each that the list marks as able to move what is
built, stored or decided is below, followed as far as its line says. *Construction* below means
that its docs say so in the phrase, and what spending it picks. Every value is
the one it had.

Construction:

- `carrier_image::FOLLOW_HALVINGS`: a middle knot in place of the break, or a
  refusal that a trace answers with a finer fit.
- mesh `MAX_CORRECTION_ROUNDS` (the body is read again, a chord finer) and
  `MAX_PIECE_ASKS` (the pieces it leaves uncut are chorded as they stood).
- `ssi/one_arc::EXIT_DEPTH` and `EXIT_PIECES`: another rung or layout, so
  another stored tube. The pair's boundary pass read `EXIT_DEPTH` as a cap, and
  has `PAIR_BOUNDARY_DEPTH`.
- `ssi/four.rs` `COVER_CUTS`, split: `SKIP_CUTS` for the boundary pass's walk (a
  solution listed as a crossing of its own) is construction, `ACCOUNT_CUTS` for
  the accounting a cap.
- `ssi/four.rs` `ROW_DEPTH`, split: `COVER_ROW_DEPTH` for the pair lane's cover
  (another width) is construction, `ROW_DEPTH` for a row's crossing a cap.
- `ssi/march::SSI_NEWTON_ITERS` and `ssi/section::SECTION_SETTLE_ITERS`: the
  settle keeps the best state it had, where that is within ε. One not kept ends a
  branch, skips a seed or leaves a gap whole.
- `ssi/ends::NODE_GRADES`, `SSI_TUBE_RUNGS`: another grade, layout or reading.
- `SSI_MAX_STEPS`, and `ssi/ends::NODE_GRADE_LEVELS`: spent for each seed. In
  `handle.rs` `Banked::closed_loops` a seed whose march, refinement or grading
  is refused gives way to a later seed on the same arc, whose carrier is
  stored. Shown by running, for a closed loop: a biquadratic dome cut by a
  plane is refused up to 36 steps, and answers at 37, 38, 39, 40, 41 and 46
  with six different knot vectors (`probe_the_step_budget` on the branch
  `scalar/review-a-spent-bound-picks-nothing-r`). A larger count can refuse
  as well: a march that now closes is certified, and a refused certificate ends
  the section there. The last triple of `trace_plane_nurbs_uncertified` turns on
  the steps too. On the ℝ³ lane every one of these refuses, so a factor could
  reach them there once they are split from the chart lane's.
- `ssi/ends::NODE_SETTLES`: the samples that a node end is fitted to.
- `ssi/certify.rs` `ESCAPE_ROUNDS` (a refit, or the march) and
  `NODE_END_HALVINGS` (the tube's next rung).
- `ssi/one_arc::NARROWINGS`: where a listed witness stands.
- `curve_face/line_patch.rs` `CLOSE_DEPTH` (a crossing's stored parameter) and
  `ROW_DEPTH` (the region that it is found in); `spline_face.rs` `NARROWINGS` and
  `composite/walk.rs` `BISECTIONS` (a stored parameter); `store.rs`
  `PART_HALVINGS` (the length of a part, which the record feels).
- `lean.rs` `RIM`: the points inside a face at one count are not among those at
  another, so more of them can lower the bound from below. Shown by running: 43
  of about 950 faces a few band widths across, told to lean at 16, are left in
  the band at some count from 17 to 128 (`probe_rim`, on the same branch).
- `pcurve_cache/speed.rs` `HALVING_DEPTH` and `PART_RESTRICTIONS`: a looser
  speed, so another count of chords.
- `offset_derive.rs` `NEWTON_STEPS`, and the 64 of its bisection, now
  `ROOT_HALVINGS`: the last is built. The Newton steps all run; the bisection
  stops where its ends are adjacent floats.
- `boolean/trace.rs::TAKEN_HALVINGS`: the longest prefix it reaches is built.
- `curve_pair/pose/window::MAX_TURNS`, and the window's walks, which read
  `PIECE_BUDGET` and now read `WINDOW_PIECES`: the root is polished as one with
  no meeting found.
- `carrier_distance::RUN_BUDGET`, split: `JOIN_BUDGET` for `run_on_curve` (two
  meetings listed where one run joins them) is construction; the rest keep the
  name, a cap.
- `curve_face/end_root.rs::HALVINGS`: goes on to the next pivot. The spread's
  bisection has `SPREAD_HALVINGS`, which always run in full: no cap.
- `surfaces/inversion.rs` `INVERT_FLOOR` and `INVERT_DEPTH`: which feet are found.
- the symbolic question's `BUDGET` through `proves_zero`: a direction or a
  coordinate spelled otherwise, at `Sym` alone.
- the clearance `coincidence` loop's 32, now `COINCIDENCE_STEPS`: where a
  coincidence is reported.
- `sweep/blend/build.rs` `HALVINGS`, `MOST_EDGES` and `MOST_PARTS`: the size, or
  the split, that a refusal states as one that builds.
- `pair_section::polished` with `BRACKET_TRIES`: its phrase covers it.
- `ruling`'s `BUDGET`, split: `WINDING_CELLS` for the winding (a loop is left
  unclaimed and the section answered) is construction, and `CELLS` for the sweep a
  cap, which refuses by name.

Caps:

- `ssi/pair::WITNESS_HALVINGS`: no witness, which `section_cert` refuses.
- `END_READINGS`: a wider interval, which can only withhold a crossing.
- the clearance walk's pairs: refuse. A violation verified elsewhere outranks
  them.

Not settled:

- **`carrier_image::IMAGE_ROUNDS` and `IMAGE_KNOTS` under a section's branch.**
  Spent, they refuse the image. But `ssi/ends.rs` `Ends::branches` marches where
  it is the Hermite candidate that is refused, whatever refused it, so a larger
  count can store that candidate's carrier in place of the marched one. And
  `Banked::closed_loops` reads a refused arc's image as it does its march,
  above. By reading alone: no input is known. Whichever cap a candidate's
  certificate comes to refuse on is in the same place. *Classed since*
  (unit 6): construction, and the refusal is the other half.
- **The clearance walk's depth** (`Budgets::max_cell_depth`). It sets where a pair
  is probed, and a probe declined as `BoxDependent` ends an upper bound's walk
  that would have split on (`clearance.rs`, "The exhibit arm"). So another depth
  can turn an answer into a refusal, or report another witness. One fixture run
  at depths 0 to 13 showed neither.
- **`spline_region.rs` `BALL_VISITS`.** Spent, it proves nothing, and a ray's
  window that no point of the face is near is kept, which takes another ray.
  Dropped, the walk goes on, and can meet an odd meeting that is `Fatal` and ends
  the query. No input is known.
- **`cover/stretches.rs` `STRETCHES`.** Near its end it sets how many parts a
  stretch is cut in, and the parts of one count are not those of another. More of
  them leave less slack on a smooth image, and nothing here proves that they
  always do. Spent, the side is undecided and the cover is the carrier's.
- **`pair_section/gap.rs` `GAP_CELLS` and `GAP_FINEST` under `torus_gap`.** Each
  refuses its own sweep, and there `GAP_CELLS` is a cap and `GAP_FINEST` a floor.
  Under `torus_gap`, one order stopped at either has the other swept, and a
  tangency then reports the other sweep's margin. *Classed since* (unit 6):
  both construction, and the refusal is the other half.
- **`line_patch.rs` `CELL_DEPTH`.** On an undecided cell it is a cap, which refuses.
  In the narrowing of a found crossing it is construction: the cell reached holds
  the crossing, and its rectangle is placed against the trim. The band ends the
  narrowing first, at about 40 of its 64. *Split since* (unit 6): the narrowing
  has `NARROW_DEPTH`, at the same 64, and `CELL_DEPTH` is a cap alone.
- **`contact.rs` `DEPTH` and `READS`: a larger one turns an answer into a
  refusal**, since check 4 passes a spent one without a word:
  `work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`. What the
  cover itself decides is true at any count.
- **`PIECE_VISITS`, `PIECE_DEPTH`, `HALVINGS` and `COPIES` through
  `spline_region::carrier_walk`.** In and out are decided truths. The foot that
  comes with in is the first cell centre placed in, so a spent bound can give
  another place of the same point. Its one deciding reader is
  `boolean/slit.rs::spline_floor`, which takes the face's normal there, so it is
  `slit.rs` that has to be answered. The four are also read where spending them
  refuses, so to split them is to thread `Trim::place` with bounds of its own.
- **The drive's caps through stackup's worst case** (`editor-core/src/stackup.rs`,
  `worst_case`). The hull is taken over the leaves the drive certified. A
  larger cap certifies more of the box, so the hull widens: another answer, and
  neither a refusal nor a narrower enclosure
  (`work/certread/a-stackups-worst-case-is-a-hull-over-the-leaves-that-certified.md`).
- `spline_trim`'s `CHART_RUNGS`, `AREA_PIECES`, `TILE_READS` and the
  `take(COPIES + 3)` of `Tiling::of`: a larger cap can turn an answer into a
  refusal (`validate.rs` check 6 reads `if let Ok(side)`, so a spent ladder
  exempts the face), and a tile is dropped with no word. (Gone, 2026-12-25:
  the side is read at a point, by none of the four, and the one cap of that
  reading, `spline_trim::side`'s `PIECES`, refuses as
  `SplineSideWhy::RanOut`.)
- **`ALIAS_DEPTH` and `ENCLOSE_DEPTH` of the symbolic tier**, marked
  `unsettled`: whether more can lose a proof of the drive's is not known. The
  symbolic question (`sym/question.rs`) reads neither, since the rules that they
  bound are off in it. The tier's other ten constants are `construction`: the
  question reads them, and what it leaves unproved is built by its other
  spelling (`extrude.rs` `spelled`, `seg.rs` `axis_of`). That more can lose a
  proof as well as find one was measured for `COEFF_BITS`
  (`work/sym/coefficient-ring-width-is-not-monotone-in-reach.md`, closed), and
  matters now for these two and for what the drive reports.

**Bounds added since the list was read.** By the same search over the diff from
`101e25b51`:

- `clearance.rs` `NEAREST_STEPS`: construction. A gap is certified along any
  direction, but the next cut is chosen by it.
- `spline_trim/loops.rs` `PAIR_VISITS`: a cap, loops not shown apart refuse.
  `WINDOW_VISITS` is a price on it.
- `part_distance.rs` `RAY_STEPS`: construction, the nearest ray reached.
- `step-import/src/chart.rs` `SWEPT_DEPTH`: construction, the seam's azimuth. An
  edge still not shown clear of the axis there refuses the face.
- `BALL_VISITS`, `STRETCHES` and `RIM`: above.
- Caps: `one_net.rs` `TURNS` and `HALVINGS`, `part_distance.rs` `FEET_BUDGET`,
  `cover/stretches.rs` `TURN_HALVINGS`, `draft.rs`
  `PAIR_MAX_CELL_PAIRS`, `injective.rs` `CONTACT_PIECES`, `offset_derive.rs`'s two
  rankings, `lean.rs` `BALLS` (it keeps the farthest reached), and
  `text-outlines/src/run.rs` `CAPS`, `DEPTH` and `DEPTH_BYTES`, which refuse.
- Counts, always run in full: `extent/far_points.rs`, `props/cone_shape.rs`,
  `exact.rs` `TERMS`, `step-import/src/entities.rs` `PER_EDGE`, `lean.rs` `PIECES`,
  `cover/stretches.rs` `MOST_CUTS` (the cuts of one round, a cost).
- Cannot be spent: `loop_winding/turn.rs` `MOST_PIECES`, for want of more bits.
  Its other bounds search for a point, and every point found gives one turn.

**What was run, and what was only read.** On the switch's branch, over the fast
sets of `geom-brep`, `topo`, `mesh` and `sweep` (13115 tests), against its own
run at the stated values. The slow tests and `editor-core` were not run.

- At an eighth, `contact.rs`'s two, `WITNESS_HALVINGS`, `RUN_BUDGET` and
  `END_READINGS`: no recorded door answered otherwise. 11 tests failed, and one,
  the loft above, answered where it had refused.
- At an eighth, the four of `carrier_walk`: no recorded door answered otherwise,
  and 32 tests failed.
- At a quarter, the construction above that the switch names: no recorded door
  answered otherwise, eight refusals of a blend were worded otherwise, and 14 tests
  failed.
- No run spent `COVER_CUTS` (1 of 256), `EXIT_PIECES` (128 of 4096) or
  `MAX_TURNS` (1 of 64). Those, and the bounds that the switch does not name, are
  classed by reading.

### The list

The 418 bounds, each with its site, value, unit and what happens when it is
spent, are in `capscale/the-list.md` on the branch
`scalar/cap-switch-scratch` (at `39a4a2d2f`), beside the scripts that run and
compare. It was read at main `101e25b51` and is not kept up with the code: what
main has since added is classed above.
Its head says what the search does not see.

## Unit 4: a floor is not a cap (2026-12-24)

Each of the four stops is two by type, and the floor is asked first. Which of
the two a search that ends at both says is stated in `geom-core`'s `work.rs`.
No question answers anything else than it did.

| Site | The floor | The cap |
|---|---|---|
| `pair_section/ruling.rs` | `SectionError::Escalated`, the margin of the cell that can be halved no further | `SectionError::Spent`, with the token of `CELLS` |
| `topo` `clearance.rs` | `EngineRefusal::Floor`, at a `CellFloor` (`Cell`, `Run`, `Head`, `Witness`) | `EngineRefusal::Budget`, a `CellBudget` (`Depth`, `Pairs`, `HeadCuts`, `WitnessCells`) |
| `editor-core` `drive.rs` | `RefusalReason::Resolution` | `RefusalReason::Budget` (`Depth`, `Leaves`) |
| `carrier_image.rs` | `ImageRefusal::Miss`, where no span can take a knot | `WallImageStop::Spent`, with the token of the build's rounds or knots |

- **None of these is `Refusal::Capped`.** No factor reaches them, so a spent
  cap stands as the kernel's limit and carries the token. The two budgets that
  the caller states keep the caller's lever.
- **The winding is construction.** `ruling`'s `split_piece` went on past a
  spent count and the section was still answered, with the claim left unread.
  That bound is `WINDING_CELLS` now, marked as part of the construction, and
  `CELLS` is the sweep's own cap, whose spending refuses.
- **`carrier_image`'s first build can refuse too.** A path that lands on no
  side has no second build, so `UNBROKEN_ROUNDS` and `UNBROKEN_KNOTS` pick a
  construction where it landed and refuse where it did not. The token names
  the count (`image_rounds`, `image_knots`) and not the build. When the factor
  arrives, a path with no landing has to go on under the caps, and the first
  build's bounds must not be scaled.
- **A new variant reaches the catch-alls below it.** Taking the spent cap out
  of `Escalated` and `Miss` left it to every `Err(e) =>` that had been written
  when the variant could not hold work that ran out: STEP import called it a
  construction not written, the SSI door its own cell budget, the edge
  certificate a lane "not yet" there, and the Boolean's certificate a pair with
  no arm. Each now names it, and it stands as the kernel's limit from the sweep
  or the image to the public refusal. Where a door reads several refusals as
  one, `CarryError::ran_out` and `SsiError::ran_out` tell a cap from the rest.
  A unit that splits another stop reads the consumers that swallow it as well
  as the ones that branch on it.

### For unit 6: how far the allowance would travel

Counted by name with a script over the non-test source, through function
pointers by hand, up to the public doors and stopping where a function already
takes a `WorkAllowance`. Common names are not followed, so take each as "about".

- **The ruling sweep: about 125 signatures**, 23 of them in `geom-brep`
  (`pair_section`, `route`, `route_pose` and the cone and cylinder doors) and 52
  in `topo` (the section table, the section certificate, `node`, `join` and
  `interior_cuts`). The public calls it starts from are the booleans (`union`,
  `subtract`, `intersect`, `boolean_op_with`, `nary_boolean`), the offsets,
  which take an allowance already, STEP import, and a document's evaluation.
- **The wall's image: about 750**, 103 in `geom-brep` and 511 in `topo`. Every
  minted or certified edge on a spline wall asks for one, so the calls are the
  ones above with `split`, `revert`, `draft_faces`, `merge_coplanar_faces`, the
  grafts, the measurements and every `validate_*`. It crosses two tables of
  function pointers on the way (`FittedLane`, `NurbsLane`), whose types change
  with it.

So the first is a unit of its own, and the second is most of what unit 6 costs:
once the allowance reaches an edge's certificate, nearly every cap below it is
in reach.

### The sweep for a fifth

Searched `crates/*/src` for an `||` between a width and a count, for enums
named as a budget, cap or stop, and for each use of the constants in the list
above that compares one. **Blind spot:** a loop whose count runs out in a `for`
header and that falls through to the same `None` as its width, a bound with no
constant, and the crates' tests. None found is small: each hands its stop to
a refusal or a value that other readers share. They are left for unit 6.

- **One `None` for both:** `contact.rs` (`DEPTH`, `READS`).
- **An enclosure is answered with at either stop**, so a refusal made from it
  later cannot tell: `pcurve_cache.rs`'s touch rounds (`TOUCH_ROUNDS`,
  `TOUCH_WORK`), and `pcurve_cache/speed.rs` (`HALVING_DEPTH`,
  `PART_RESTRICTIONS`).

## Units 5 and 6: a stop says whether it was the floor or the cap

### Part G: `geom-brep`

No question answers anything else than it did. A search that ends at both says
the floor where what stands at it refuses whatever the rest would say, and the
cap otherwise: the test is what more work could change (`geom-core`'s
`work.rs`). A spent cap holds its token and stands as `Refusal::Unsettled`.

| Site | The floor | The cap | What is said now |
|---|---|---|---|
| `pair_section/gap.rs` | a cell whose reach is no more than a quarter of the band's zero, or `GAP_FINEST`, the grid the stations are numbered on | `GAP_CELLS` (`gap_cells`), asked after the floor, which leaves the bound open for good | the floor keeps its cell's margin (`GapRefusal::Undecided`); the cap is `GapRefusal::Spent`, and `Spent` on both poses, `SectionError::Spent` and `SsiError::SectionSpent` above. The three `*GapBudget` decisions are gone |
| `curve_face/line_patch.rs` | a cell no wider than half the band's zero, `Unsettled::Floor` | `CELL_DEPTH` (`patch_halvings`) and `CELL_VISITS` (`patch_cells`) | `Unsettled::Spent`. A cell with a side in the band's gap keeps its margin at either stop. The patch's count of cells says the cap over floors already met: a reader may drop a stretch that is off the trim, and the cells left unread are why the rest is not read. A net with a control point that is no finite number is refused whole, as unreadable |
| `line_patch.rs`, `CLOSE_DEPTH` | | | construction, as above |
| `line_patch.rs`, `narrowed` | | | nothing: its depth is construction, and `NARROW_DEPTH` since unit 6 |
| `chart_singularity.rs` | a span no longer than half the band's zero, or `SAMPLED_DEPTH`, below every carrier's resolution | the bisections (`sampled_carrier_cuts`) | `Unread::Carrier` holds a `CarrierUnread`: `Spent` wherever bisections were wanted past the cap, since a sample not read can stand on the point, else `Floor`, or `NoSpeedBound`. STEP import tells a spent one as `BuildSpent` |
| `edge_wedge.rs` | a span that its ends' own stored sines would not carry with nothing turned: no cut carries it. Asked only of a span that already stopped at a cap | `SPAN_HALVINGS` and `SPAN_STATIONS` | `WedgeRung::Span` as before, and `WedgeEscalation::ran_out` gives the cap where a cut could still carry the span. At the floor it is undecided at its margin and names no cap. A turn that was never bounded stays unread: no cut is known to bound it |
| `whole_reading_refused` | the cell's own, asked first in each cell | `SsiError::CellBudget` | `SectionError::Spent`, with `section_search_cells`. `SectionError::refusal` aborted on it before (`Unaccounted`) |
| a carried section (`CarryRefusal`'s `March` and `SideRow`) | | the same `CellBudget`, `wall_side_stretches` for a wall's sides, and `pair_boundary_pieces` for the boundary pass of two spline walls (`PairBoundaryCause::Budget`) | `SsiError::ran_out` is the one home of both: `Section::Spent` in the certificate, `GermSectionUnbuilt` unsettled, `BuildSpent` in STEP import, ending on the kernel's limit. It was `Section::Unmarched` |
| `composite/walk.rs`, `spline_face.rs` | | `ring_pieces`, `span_chart_boxes` | `Unsettled::Spent`, no longer `Exhausted` |

- **The bodies that end there.** The gap: nearly coaxial tori at a tight ε (the
  cap). The patch: a flank pinched to its tip, at 1 m (the floor), 10⁹ m
  (both), 10¹⁰ m (the halvings), and a bowl touched by a line (the cells). The
  sampled carrier: an ellipse of 10⁷ m past a pole (the cap). The wedge: a
  spline wall leaning off a cylinder along an arc they share, at a sine of 0.03
  (the stations) and 0.003 (the halvings). No body is known for the gap's floor
  and cap together, nor for the carrier's: rows on the loops have them, with a
  smaller cap.
- **Why no wedge verdict moves.** Tier 3 leaves an edge unmarked, with no
  finding, wherever the rung is `Span`, and the rim's routing reads the rung
  too. The rung is as it was, and the cap is held beside it.
- **Left as it is, on purpose:** `spline_implicit.rs`'s `crossing_refused`
  tells a `CellBudget` beside a point decided in the band as `Pinched`. The
  surfaces do meet within the band there, and more cells would not part them.
- **Tier 3 leaves a carrier that spent its cap unchecked, and says nothing**
  (`Undecided::of`). It did before.
- **No row holds the wiring** that takes a wedge's cap out of a must-carry read
  over an analytic pair: `dihedral.rs` `must_carry_over_edge`, and through it
  `split.rs`, `chord_join.rs` and `boolean/ops.rs`. Only a corner whose
  carrier the faces' identity does not decide comes to the walk there, and none
  was found that spends a cap: a cylinder and a cone along an arc spelled as a
  spline are decided down to a sine of 1.01e-8 at a band of (1e-9, 1e-8), and a
  plane and a torus along five spirics are carried. The row
  `span_ending_rows` reads the words of a refusal made by hand, and not the walk.
- **Still `Unsettled::Exhausted`, which names no count:** the walks of
  `half_angle.rs` and `curve_pair`, and `topo`'s `carrier_touch.rs`, each within
  `PIECE_BUDGET`.
- **Filed:**
  `doors-that-keep-only-a-wedge-escalations-margin-tell-an-uncarried-span-as-in-band`.
- **Found beside these, in `geom-brep`, and not done:** `chart_singularity.rs`'s
  loop walk (`WALK_DEPTH` and `WALK_BUDGET`, both an unread loop, standing
  `Limit`); `pair_section/ruling.rs`'s `coverage` (`COVERAGE_DEPTH` and its
  cells, both the uncovered cell); two spline walls' boundary pass
  (`PAIR_BOUNDARY_DEPTH`, told as the section touching a side, and
  `COVER_ROW_DEPTH` at the narrowest width, told as a row read neither crossing
  nor apart, both on a lever); and `pcurve_cache/spline_incidence.rs`
  (`CELL_VISITS` and a cell at its floor, both unsettled).

## Units 5 and 6: a stop says which it was, part S (2026-12-24)

`sweep` and `editor-core`. The floor is said where what stands at it refuses
whatever the rest would say, and the cap otherwise: the test is what more work
could change. Nothing that builds or refuses changes.

| Site | The floor | The cap | What is said now |
|---|---|---|---|
| `sweep/blend/reach.rs`, a face's clearance in space and in the sheet (`clearance`) | a cell as short as `escalate`, or that the grid does not halve | `CELL_BUDGET`, `blend_reach_cells` | `BlendError::FaceClearance` at the floor, `BlendError::ReachSpent` at the cap, with its token |
| the same, a face inside a band (`inside_bound`) | the same | `CELL_BUDGET` | the same: `Stop::Floor` or `Stop::Spent` up to the refusal |
| the same, an edge inside a band (`curve_in_core`), certifying | a piece as short as `escalate`, or that the grid does not halve | `EDGE_PIECES`, `blend_reach_edge_pieces` | the same |
| the same, an edge's depth, tightening | the piece is fine, or its depth is well clear of its size | `EDGE_PIECES` | the depth stands, and says whether pieces ran out (`Depth::open`) |
| `editor-core/range.rs`, a side of a range (`halves`) | `Unproven::Floor`, where the grid does not halve the interval | the caller's `max_depth` | `Unproven::Depth` at the bound, no longer a budget inside `Floor` |

- **The reach's cap is met long before its floor.** The walks go breadth first,
  so 4096 cells end about a dozen halvings deep, and a wall that plainly crosses
  the band was never seen at its floor. So a walk out of work looks for one
  below what it has left, depth first (`leads_to_floor`): one read for each
  piece left, and at most `FLOOR_READS` pieces after that, with the two middles
  of a piece it halves. Only a refusal that says the word asks for it. It can
  miss a floor, and then says the cap
  (`a-wall-shallow-in-a-band-is-told-as-the-cap-at-some-depths`).
- **A face is refused by several readings**, and any one of them may certify it.
  One left open by a cap makes the refusal the cap's. Between two faces of one
  request the floor is told first.
- **An in-band clearance whose walk ran out is `ReachSpent` too**, where it was
  `Escalated`: it is where the work stopped, and no margin of the face's. It
  refuses at once, as `Escalated` does, so a later face at its floor is not
  asked, and the word follows the order of the faces. To rank it with the rest
  (`Unclear`) could let that face's inside reading build the request, which
  would move an answer.
- **A face inside a band is refused by any one of its edges.** An edge that
  settled too shallow is told before one whose pieces ran out
  (`Depth::ran_out`). The reading ends at the first edge that does not certify,
  so an edge at its cap is told as the cap though a later one may stand at its
  floor.
- **`ReachSpent` is no `Refusal::Capped`**: no factor reaches it. It keeps
  `FaceClearance`'s recourse, the blend's own size.
- **What no row pins** (part S's 25 mutants: 18 red, 1 equivalent, these 6
  green), all in `sweep/blend/reach.rs`: the key of a poisoned middle,
  `at_floor` in the edge's tightening test, `pending`'s stop, and the three
  places in `band_reach` that collect what left an inside reading open.
  `narrower` as each walk computes it has no row either, and no row spends a
  cap on a body through `inside_bound` or `curve_in_core`: they are pinned at
  the function alone.
- **`Unproven::Floor` holds a `RefusalReason`**, whose type can hold a budget
  though none is put there now, so the budget arms in `pncad-py`'s `budget()`
  and in the viewer stay.

## Units 5 and 6: `topo` (part T, 2026-12-24)

No verdict moves. The bracket's two readings and the pair's refuse as they
did, and only the refusal's word or payload is another.

| Site | The floor | The cap | What is said now |
|---|---|---|---|
| `chain_parity.rs`, `PIECE_DEPTH` and a walk's visits | `ChainSideStop::Within`: a piece in the band of the point that no halving parts from it (`never_clear`) | `ChainSideStop::Work`, with the token of the halvings, the pieces or the copies | the floor is asked first at both bounds. A piece within ε of the point that did not touch it was told as work that ran out, and is `Within`; a piece at `PIECE_DEPTH` with both its ends past the band was `Within`, and is `Work` |
| `clearance.rs`, `least_distance` | `BandGap`: a pair on the `f64` grid, or a bracket that stalled with no budget holding it | `BracketBudget`, at a `BracketBudget::Pairs` or `BracketBudget::Depth` | a bracket that stalls with its lower end held by a pair at the depth budget was `BandGap`, and names the depth, and one that stalls as its pairs run out names the pairs. One that spent its pairs over a pair on the grid was the budget's, and is `BandGap` |
| `injective.rs`, a pair the certificate does not discharge | `Uncertified`, `spent: None` | `Uncertified`, `spent: Some(max_cell_depth)` | the refusal carries the depth budget where that stopped it, and its op's sentence then ends on the lever, as every spent budget's does |
| `spline_region.rs`, `CELL_DEPTH` and `CELL_VISITS` | a cell within half of ε | the depth, the visits | as it was, one `None`: below |
| `injective.rs`, `LEAVES` (`copy_misses`, `walk_from_vertex`) | the `f64` grid | 24 halvings | withholds a certificate, and the pair is split: its own stop is said |
| `cell_region.rs`, `NEAR_CUTS` | a step that cannot be taken | 64 cuts | withholds, and the cells are read: their own stop is said |
| `cover/stretches.rs`, `STRETCHES` | no width left | 512 stretches | an enclosure at either, which no refusal quotes |
| `spline_arc.rs`, `short_of_as` | an end that is not short | `MAX_DEPTH`, past the `f64` grid, and the piece budget | `false`, "it may run there", which claims nothing |

- **`never_clear` may miss a floor.** It asks the piece in hand alone, and of
  that its two ends: every halving leaves a part that holds each. A piece that
  comes within the band between its ends is not known to be at its floor, nor
  is one whose box holds a width that its ends' values do not (an arc rim's
  span off its arc reads the whole row's box). So `Work` means that the bound
  ran out and nothing it had read showed that more would be in vain. It costs
  two points' boxes, once, on a walk that stops.
- **Six readers drop which stop it was**, and stay as they are, since what
  each says holds of a floor and of a cap alike. `solid_contain.rs` and
  `spline_region.rs` hold any stop as a trim that did not settle. The other
  four:
  - `spline_trim.rs`, `with_rings`: a ring's shift that is not read leaves the
    face `SplineTrimUnread`;
  - `merge_faces.rs`, `SlotRead::of`: the lift "does not tell"
    (`AttemptEnd::Unsettled`);
  - `one_region.rs`: `ValidationError::LoopPlaceUnread`, "not read";
  - `props/quad_lane.rs`: the nesting is not decided.

  `tessellate`'s `DomainUnread` alone prints the stop.
- **A stop still yields to a step in band.** `stopped()` reports a pending step
  before either stop, as it did: changing that changes the records.
- **`Trim::copies` keeps the first copy's stop.** Where one copy stops at its
  floor and another at its cap, more work on the second could read in, so the
  cap should win. `spline_trim.rs` was another lane's (PR 10817).
- **`spline_region.rs` needs a design.** Its unsettled reading reaches the
  Boolean as `CurvedPlacement::Trim(None)`, which about sixteen consumers read.
  Some go on past it (`boolean/slit.rs`'s `spline_floor` answers `Ok(None)`), so
  a spent cap told ahead of a step in band would move an answer.
- **`CellFloor` can be claimed after a cap that withheld.** A pair at the
  `f64` grid is told as `CellFloor::Cell`, "no budget moves it", where `LEAVES`
  may have been what kept its certificate, and `CellFloor::Run` likewise after
  `NEAR_CUTS` or `FEET_BUDGET`. No body is known.
- **`CUSP_DEPTH` is told as the cusp**, `spent: None`: normals opposed at the
  edge read so at every depth. A deeper dial could find a violation beside the
  cusp first, and no word says so. And a pair that `keep_below` holds from unit
  4 keeps the depth's refusal.
- **Tests' docs in `sweep` and `editor-core` still say "depth floor"** for the
  depth budget, in about fifteen files, and some rows' names do.

## Unit 6: a bound says what it is, and a gate asks (2026-12-25)

`scripts/gates/work-bound-says-what-it-is.sh` asks every integer constant in the
crates that it covers what happens when it is spent, in a marker at its
definition: `// work-bound: CLASS — REASON`, with the class `cap`,
`construction`, `floor`, `unspendable` or `unsettled`. A loop that repeats a bare
number of times has to name it. The gate's `help_text` has the classes, and its
header what it cannot see.

- **The subject is the constant and not the loop.** Most bounds reach their loop
  as an argument: of the 282 rows of the list in the five crates that name an
  integer constant or a `Cap`, a search for loops sees 177.
- **Covered:** `geom-core`, `geom` and `sweep`, 98 constants, `geom-brep`, 210
  ("`geom-brep`", below), and `topo`, 97. The phrase "**Part of the construction,
  and no cap**" still stands in two of their docs, on numbers that the gate does
  not see: `question.rs` `BUDGET` (a struct) and `inversion.rs` `INVERT_FLOOR` (an `f64`).
- **A `Cap` takes a marker as well**, since some of them pick a construction
  (`UNBROKEN_ROUNDS`, `UNBROKEN_KNOTS`).
- **A site that is `unsettled` names this row**, and the gate reds when the row
  closes: whoever closes it settles them, or gives them a row of their own.
- **`topo` (2026-12-25)**, 98 constants, four of which name a loop's bare number:
  36 `cap` (all still a bare integer but `spline_trim/side.rs` `PIECES`, a
  `Cap`), 29 `unspendable`, 24 `construction`, 7 `unsettled` and 2 `floor`
  (`MOST_PIECES`, `HALVED`).
  - *The search for a point off a spline face's loops* (`clear_point.rs`
    `LOOKED`, `LEVELS`, `MOVED`; `side.rs` `FOOT_STEPS`) is construction, as the
    module says: another number is another search. No refusal names one of them.
  - *One route of two:* `PIECE_DEPTH`, `SHIFTS`, `PIECE_VISITS` and `HALVINGS`
    refuse for a ring. For a point on a spline face another cell answers, and the
    chart point handed back is that cell's, so they are construction.
  - *Taken for caps at first, and not:* `lean.rs` `BALLS`, `loop_winding/turn.rs`
    `LOOKED`, `GROWN_ON` and `CLIMBS`, and `clearance.rs` `DEFAULT_MAX_CELL_DEPTH`.
    The three of the turn's search say where it looks, as `clear_point.rs`'s do: a
    lobe not looked from is not seen. The depth picks the violation that is
    reported. More `BALLS` can lower the bound: a 3° cone, radius 0.05 to 1, with
    the pull 3.4e-9 rad past the half-angle, at ε 1e-9, is told to lean at 8 and
    left in the band at 16. If the best bound seen were kept, and not the one at
    the farthest advance, it would be a cap, for a reading of the bound at each
    ball.
  - `FOOT_PIECES` hands back the nearest foot found by then, as its doc says. The
    list says that it drops it.
  - *`unsettled`, refused where it is spent and taken for something else further
    on:* `CELL_DEPTH`, `CELL_VISITS` and `MAX_DEPTH` (two faces not shown apart
    are glued), on `work/scalar/a-reached-cap-picks-whether-two-faces-are-glued-and-how-a-rest-is-recorded.md`;
    `WITNESS_SEGMENT_CAP` and `WITNESS_CELL_CAP` (how a rest is recorded, and a
    wrong body built from it), on
    `work/scalar/a-rest-whose-area-is-not-read-finishes-with-no-finding.md`.
  - *`unsettled`, a cover left looser:* `STRETCHES` and `TURN_HALVINGS`, on
    `work/lever/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md`,
    since the one-carrier reading levers a tilt at the cover.
- **What is left to move onto `Cap`** is each `cap` that is still a bare integer.
  The gate's green line counts them by crate.
- **Classed by reading here, and not on the list:** `NEAREST_MAX_PIECES`
  (construction: the nearest run reached is returned, and a spline wall's path
  starts from its foot), `nearest_on.rs` `FOOT_STEPS` (construction), `PATIENCE`
  (a floor), `FLOOR_READS` (a cap), and two of the three counts of `min_norm.rs`
  (construction: a direction; the third is never spent). `PIECE_BUDGET` is a cap in `curve_pair/span.rs`
  too: spent there, it widens the stretch that a refusal leaves undecided.

### `geom-brep` (2026-12-25)

210 constants, `NARROW_DEPTH` among them and eight that named a loop's bare
number: 103 `unspendable`, 56 `construction`, 42 `cap` (32 of them still a bare
integer), 8 `unsettled` and 1 `floor`.

- **Classed otherwise than in this row above:** `IMAGE_ROUNDS`, `IMAGE_KNOTS`,
  `GAP_CELLS` and `GAP_FINEST` were not settled, and are construction, since one
  route goes on where they are spent and what it answers is stored or told.
  The first three are `Cap`s still, as `UNBROKEN_ROUNDS` and `UNBROKEN_KNOTS` are.
  Their readers hold them by `Allowed::fixed` (`carrier_image::Work::new`, the
  gap's sweep), and that is what says that no factor reaches them.
- **Split:** `line_patch.rs` `NARROW_DEPTH` from `CELL_DEPTH`, at the same value.
- **`GAP_FINEST` is no floor as its doc said.** At 50 halvings a cell is still
  some six ulps of the angle wide, so a further halving does read a new place.
- **`unsettled`, on the row of check 4**
  (`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`):
  `contact.rs` `DEPTH`, `READS` and `PAIRINGS`, `edge_wedge.rs` `SPAN_HALVINGS`
  and `SPAN_STATIONS`, `patch_bound.rs` `QUOTIENT_WORK_MAX` and `chart_cover.rs`
  `WINDOW_COPIES`. The last three are new there.
- **`unsettled`, on RESTFRONT's row of a sampled edge**
  (`work/restfront/a-sampled-edge-the-chart-singularity-reading-cannot-settle-is-exempt.md`):
  `chart_singularity.rs` `SAMPLED_CUTS`, since tier 3 passes a pole whose edge
  spent it.
- **Follow a `cap` to its last reader.** `None` or `Err` from the constant's own
  function is no refusal of the kernel's until a caller makes it one: that is how
  six of these were first marked `cap`.
- **`SIDE_SIGN_HALVINGS` is a cap alone**: the second reader that the list gives
  it, `stretch_clear`, is gone.
- **The two bisections of a residual to its root** (`line_incidence.rs` and the
  oracle's `exact.rs`) end on adjacent values, save about a root at zero, where
  the count ends them and the middle reached is the root: construction.

## Unit 7 (built 2026-12-24)

An evaluation reports the least work factor at which every answer it holds
would have been given: `Evaluation::work_need`, `Stand::need` for one node,
and `needed_work_factor()` in Python.

- **The need goes back beside the answer** (`geom_core::WorkNeed`), as the
  allowance came down: `Allowed::need` at the question, `StagedMove` and
  `Shelled` through `topo`, `VerbOut` through the verbs, and `NodeValue` at
  the node. A question that takes the factor later states its need where it
  answers and joins it (`WorkNeed::and`) to what its door already returns.
- **A node's need is its own operation's**, and none of what it reads. An
  instance's is what its part's whole run needed, since the instance holds
  that run's findings as well as its product. So it says too much for a node
  that no finding was read off, and never too little. What a cap refused in the
  part is still silent at the instance:
  `work/scalar/a-parts-findings-fall-silent-where-a-cap-refused-what-they-are-read-off.md`.
- **It is of answers alone**: a refused node adds nothing.
- For the offset fit it is a function of the input: no round reads the
  allowance, and no grid loses samples, so the last grid is the largest.
- **One factor below the need the question is refused, but not always as a
  reached cap**: where the last round before it was idle the refusal is the
  kernel's limit, with the cap as its payload (unit 1's `IdleAtWall`).
- **A quick shell that needs 2**, for later rows: a loft with one bowed wall,
  cut down to a block whose other walls are planes, so no two fitted walls
  meet. It is refused at 1 in 2 s and builds at 2 in 8 s, optimized.

For unit 8: if a cap is shared, a question's spend no longer says the least
factor that answers it by itself. The need is then the pool's to state.

- 2026-12-25 — `projected::MAX_REFINE` can be reached by a carrier that
  clears the pole by 100 ε, and its words say that it meets the pole
  ([row](a-carrier-near-a-pole-spends-the-sector-refinement-and-reads-as-meeting-it.md)).

## Decided: one cap for each question, in one unit (Ev, PR 11000, 2026-12-28)

"This sounds good! 100s seems sensible-if-achievable, though since solidworks can take like 40
min sometimes we may be forced to raise it (though hopefully we can do a lot better than 40
minutes)." The rule is `docs/DESIGN.md` `[failure]`. It settles item 8, and changes what this
page says above it: a cap is no constant of its own question.

What is built, in this order:

1. `work-is-counted-in-one-unit-where-it-is-done`: the count, which only reports. Beside it,
   `which-searches-does-no-question-hold`.
2. The cap: 4 billion times the factor, on each question that the kernel asks itself. The
   offset fit first, whose own two caps go. Then run the shelled loft, which the PR says will
   build at a factor of 1: that is read off the counts, and has not been run.
3. The other caps, by the list above: each one goes, or is marked as construction. A stop
   that a floor or a stall says stays. `KERNEL_QUESTION_WORK` goes, since a volume that the
   kernel asks for itself draws on the one amount, and `Allowed::fixed` goes with the last cap.
4. A spent cap ends the operation: no layer reads it and goes on another way.
5. The gate: no search outside a question.

The size is today's means, and Ev expects that it may have to be raised.

### What the trace gives the units (2026-12-28)

`which-searches-does-no-question-hold` (PR 11996) has the tables. For whoever puts the cap in:

- **Where a question opens.** A section at the door that a caller asks, and not at each march
  (`Banked::closed_loops` and `march_seeds` go over up to 200,000 seeds). An edge's certificate
  (`LocusCertificate::of_spline_edge`), with `climb_tube` and `touch_enclosure` in it. An edge's wedge,
  with its contact cover. The sign of the volume at each solid, and not at `walk_set`. Never at
  `validate_composed` or `structural_via`.
- **A blend reads a try that ran out as one that does not build**, and goes on (`answered`,
  `sweep/src/blend/build.rs`). Step 4 has to reach it.
- **The size.** At the default ε the dearest answer of the kernel's own is a quarter of the cap. At the
  least ε, 1.37e-12, two that answer are past it: a wall's fit at 4.71 billion, and the kiss body's
  embedding at 7.07. A fit costs about √10 more for each decade of ε. *Kept at 4 billion:* sized for
  the least ε with the same room, it would be some 28 billion, and every hopeless question at every ε
  would take 12 minutes to say so. A caller at such an ε states a factor of 2, which the refusal
  offers. Looked at again when the cap goes in, with the sections of finely fitted walls, which
  are not measured. Those runs must be at 1.37e-12: below it the kernel falls back to 1e-9 in silence.
