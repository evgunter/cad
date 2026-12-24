---
id: a-reached-cap-has-no-typed-refusal-of-its-own
kind: issue
title: A cap reached has no typed refusal of its own: each cap types its own, some stand as Limit (the not-yet class), and the caps are fixed constants
status: open
opened: 2026-12-11
priority: P1
cost: H
design: true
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
     side: take the breaks whenever it lands on one;
   - limb 2's `HullStop::Work`, which `ssi/refine.rs` answers with a refit
     and `ssi/ends.rs::branches` with the march: part of the construction,
     so its docs say so;
   - limb 3's cover, whose spent bound passes on to a narrower tube: the
     same;
   - `spline_implicit`'s `Declined::Budget`, which hands over to the whole
     reading, though more cells might have found the section in the band:
     the same, with a constant of its own, since it shares `SSI_MAX_CELLS`.
4. The bounds that mix a stall with a cap: `carrier_image::capped`,
   `ruling::spent_on`, the `Resolution` arms.
5. A floor for each piece walk that has none, after which it takes the new
   standing.
6. The other sites, by census (about 150 constants, of which about a third
   can end in a refusal), and then a gate: no counted loop outside the
   counter.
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

One row at half has no cap named, since it outruns the search's own limit:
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

`clearance::coincidence`; `compose/patch::frank_wolfe`; `editor-core/range::STALL_LEVELS`; `geom-brep/carrier_image::CROSSING_HALVINGS`; `geom-brep/carrier_image::IMAGE_KNOTS`; `geom-brep/carrier_image::IMAGE_ROUNDS`; `geom-brep/chart_singularity::WALK_BUDGET`; `geom-brep/contact::DEPTH`; `geom-brep/contact::READS`; `geom-brep/curve_face/composite/walk::BISECTIONS`; `geom-brep/curve_face/composite/walk::DOUBLINGS`; `geom-brep/curve_face/cross::EACH_SCALARS`; `geom-brep/curve_face/end_root::HALVINGS()`; `geom-brep/curve_face/line_patch::CELL_DEPTH`; `geom-brep/curve_face/line_patch::CELL_VISITS`; `geom-brep/curve_face/line_patch::ROW_DEPTH`; `geom-brep/curve_face::MAX_TURNS_READ`; `geom-brep/edge_wedge::SPAN_HALVINGS`; `geom-brep/offset_fit::OFFSET_FIT_SAMPLE_CAP`; `geom-brep/offset_fit::OFFSET_FIT_WORK`; `geom-brep/pair_section/gap::GAP_CELLS`; `geom-brep/pair_section/gap::GAP_FINEST`; `geom-brep/pair_section/ruling::BUDGET`; `geom-brep/pair_section/ruling::COVERAGE_DEPTH`; `geom-brep/pair_section/ruling::SETTLE`; `geom-brep/pair_section/spline_implicit/cells::FIRST_CUTS`; `geom-brep/pair_section/spline_implicit::BRACKET_HALVINGS`; `geom-brep/pcurve_cache/projected::MAX_REFINE`; `geom-brep/pcurve_cache/speed::HALVING_DEPTH`; `geom-brep/pcurve_cache/speed::PART_RESTRICTIONS`; `geom-brep/pcurve_cache/spline_incidence::CELL_VISITS()`; `geom-brep/pcurve_cache/spline_incidence::STEPS@575`; `geom-brep/pcurve_cache/trig::MAX_WINDING`; `geom-brep/pcurve_cache::DEPTH@5474`; `geom-brep/ssi/boundary::STRIP_PIECES_LOG2`; `geom-brep/ssi/certify::ESCAPE_ROUNDS`; `geom-brep/ssi/certify::SSI_HULL_WORK`; `geom-brep/ssi/certify::SSI_TUBE_RUNGS`; `geom-brep/ssi/ends::NODE_GRADE_LEVELS`; `geom-brep/ssi/exhaust::SSI_MAX_CELLS`; `geom-brep/ssi/four::ROW_DEPTH`; `geom-brep/ssi/march::SSI_NEWTON_ITERS`; `geom-brep/ssi/node::KRAWCZYK_ROUNDS`; `geom-brep/ssi/one_arc::EXIT_DEPTH`; `geom-brep/ssi/one_arc::EXIT_PIECES()`; `geom-brep/ssi/one_arc::NARROWINGS`; `geom-core/bisect::PIECE_BUDGET`; `geom-core/sym/signed::ENCLOSE_DEPTH`; `geom-core/sym/trig::MAX_HALVINGS`; `geom-core/sym::EARLY_AB_TERMS`; `geom/curves/conic/polynomial/norm::MOST_HALVINGS`; `geom/curves/one_foot::BRACKET_TRIES`; `geom/curves/one_foot::REFINE_STEPS`; `geom/curves/one_foot::SEARCH_STEPS`; `geom/curves/one_foot::STEP_HALVINGS`; `line_incidence::bisect`; `sweep/blend/build::HALVINGS`; `sweep/blend/reach::CELL_BUDGET`; `sweep/blend/reach::EDGE_PIECES`; `topo/boolean/insert::CHOICE_PAIRS`; `topo/boolean/trace::TAKEN_HALVINGS`; `topo/cell_region::NEAR_CUTS`; `topo/census::MINTING_PASSES`; `topo/chain_parity::PIECE_DEPTH`; `topo/chart_region::WITNESS_CELL_CAP`; `topo/chart_region::WITNESS_SEGMENT_CAP`; `topo/clearance/part_distance::FIRST_LOOK`; `topo/clearance/part_distance::FOOT_PIECES`; `topo/clearance/part_distance::FOOT_STEPS`; `topo/clearance/part_distance::LOOKS`; `topo/clearance::CUSP_DEPTH`; `topo/clearance::DEFAULT_MAX_CELL_DEPTH`; `topo/clearance::SEARCH_ROUNDS`; `topo/injective::DEPTH@26693`; `topo/injective::END_READINGS`; `topo/injective::LEAVES`; `topo/injective::NARROW`; `topo/pcurves_rings::HALVINGS`; `topo/pcurves_rings::SHIFTS`; `topo/spline_region::CELL_DEPTH`; `topo/spline_trim::AREA_PIECES`; `topo/spline_trim::TILE_READS`.

The rest:

`geom-brep/curve_face/carrier_distance::RUN_BUDGET` 62/64; `geom-brep/curve_face/line_patch::CLOSE_DEPTH` 116/128; `offset_derive::bisect` 54/64; `geom-brep/pcurve_cache/projected::LEVER_DEPTH` 20/24; `geom-brep/pcurve_cache/patch::MAX_PIECES` 207/256; `geom-brep/pcurve_cache::TOUCH_ROUNDS` 9/12; `topo/clearance/part_distance::LEAVE_STEPS` 55/80; `topo/clearance/part_distance::TRIM_STEPS` 55/80; `topo/injective::CHAIN_HALVINGS` 14/24; `geom-brep/pair_section/spline_implicit/sweep/critical::REGION_ROUNDS` 36/64; `geom-core/sym/manifest::ATOM_DEPTH` 2/4; `geom-brep/chart_singularity::SAMPLED_DEPTH` 25/60; `min_norm::minor` 3/8; `topo/cell_region::LEADS` 3/8; `sweep/blend/surgery::MISSED_LAYERS` 3/8; `geom-brep/chart_singularity::WALK_DEPTH` 18/50; `geom/surfaces/inversion::INVERT_MAX_CELLS` 20480/65536; `geom-brep/curve_face/spline_face::NARROWINGS` 20/64; `geom-brep/pcurve_cache::WORK@5466` 72/256; `geom-core/sym/turn::STEPS` 1152/4096; `geom-brep/chart_cover::WINDOW_COPIES` 1/4; `geom-brep/ssi/ends::NODE_SETTLES` 12/48; `geom-brep/ssi/certify::NODE_END_HALVINGS` 20/128; `geom-brep/intersect/conic_arc::MAX_HALVINGS` 2/16; `topo/boolean/carrier_touch::CLUSTER_BUDGET` 1/8; `min_norm::major` 6/64; `topo/shell::ARC_SPLIT_BUDGET` 64/1024; `geom-brep/ssi/pair::WITNESS_HALVINGS` 3/48; `geom-core/sym::ALIAS_DEPTH` 2/64; `geom-brep/chart_cover/laps::LAY_PIECES` 2/64; `geom-brep/curve_pair/pose/window::MAX_TURNS` 1/64; `geom-brep/ssi/section::SECTION_SETTLE_ITERS` 1/128; `geom-brep/ssi/four::COVER_CUTS` 1/256; `geom-brep/props/quad/rotational::MOST_SPAN_PIECES` 1/1024; `topo/injective::CHAIN_VISITS` 1/8192; `geom-brep/ssi/four::PAIR_BOUNDARY_PIECES()` 1/262144.

### What the reading finds

418 bounds, each with what happens when it is spent: 106 refuse, 91 are counts
and no caps, 84 return what they had reached, 72 leave a question undecided
for the caller, 35 cannot be spent, 16 go on to another route, and 14 are the
size of a format or of a cache. **The rule is broken in many more places than
the four.** Beside the caps that move an answer above, these can move what is
built, stored or decided. Each is read in the code, and no input is known:

- **Another construction:** `carrier_image::FOLLOW_HALVINGS` (a middle knot in
  place of the break); mesh `MAX_CORRECTION_ROUNDS` (the whole mesh is read
  again finer); `ssi/one_arc::EXIT_DEPTH` and `EXIT_PIECES`, and `ROW_DEPTH` and
  `COVER_CUTS` in `ssi/four.rs` (another tube or cover);
  `SSI_NEWTON_ITERS` (`None` ends a branch, skips a seed, leaves a gap whole);
  `ssi/ends::NODE_GRADES`; `SSI_TUBE_RUNGS`.
- **What had been reached is built on:** mesh `MAX_PIECE_ASKS` (a coarser
  division of an edge); `pcurve_cache/speed.rs` `HALVING_DEPTH` and
  `PART_RESTRICTIONS` (a looser speed, so another count of chords);
  `offset_derive.rs` `NEWTON_STEPS` and its bisection.
- **Another representative:** `PIECE_VISITS`, `PIECE_DEPTH`, `HALVINGS` and
  `COPIES` through `spline_region::carrier_walk` (another stored foot);
  `BRACKET_TRIES` in `pair_section::polished`; the symbolic question's
  `BUDGET` through `proves_zero` (`profile/src/seg.rs` `axis_of` and
  `sweep/src/extrude.rs` spell the direction otherwise, at `Sym` alone).
- **A larger cap can turn an answer into a refusal:** `spline_trim`'s
  `CHART_RUNGS` and `AREA_PIECES` (`validate.rs` check 6 reads `if let Ok(side)`,
  so a spent ladder exempts the face) and `TILE_READS`; the caps of the
  symbolic tier (`work/sym/coefficient-ring-width-is-not-monotone-in-reach.md`).
- **Another report:** `ruling`'s `BUDGET` through `winds_about`, `contact.rs`
  `DEPTH` and `READS` (`closes`), `ssi/pair::WITNESS_HALVINGS`, the clearance
  walk's depth and pairs, `END_READINGS`, `curve_pair/pose/window::MAX_TURNS`,
  `carrier_distance::RUN_BUDGET`, `inversion::INVERT_FLOOR`,
  `trace_plane_nurbs_within`, and `editor-core`'s drive caps through stackup's
  worst case.

### The list

By reading, with a search of each crate's constants, literal ranges, `take`,
`loop` and `while`. *When spent* is one of: **refuses**; **route** (another
construction, route or representative); **reached** (returns what it has);
**undecided** (hands the caller no answer, and the last column says what the
caller does); **unspendable**; **count** (no cap: always run in full, or part
of the construction); **format** (the size of a representation or a cache).

What the search does not see: a loop bounded by a length, a float or a value
that its caller hands in; a cap in a crate not listed (`verbs`, the exchange
crates, `viewer`); and these files, which were searched and not read through:
`intersect.rs`, `pair_section.rs` and its analytic pairs, `ssi/enclose.rs`,
`ssi/jet.rs`, `krawczyk.rs`, `roots.rs`, `loop_area.rs`, `green.rs`, most of
`topo/src/injective.rs` past each cap's own loop, and `editor-core`.

#### `geom-core`, `geom`

| Site | Bound | Unit | When spent | What happens |
|---|---|---|---|---|
| geom-core/src/bisect.rs PIECE_BUDGET | 4096 | pieces visited in one walk | refuses | walk returns Err(Exhausted) and nothing it had reached; geom's walk_kept turns it into CarrierRefusal::Unwalked(PieceWalkRefusal::Exhausted) (sure for this layer and geom; one outside caller, geom-brep/src/curve_pair/span.rs:1044, answers Err(Exhausted) with the uncut run (lo, hi), a coarser window and no refusal, whose consumers I did not read) |
| geom-core/src/bisect.rs Budget::implied_by_halvings, Budget::implied_by_depth | computed from the visit's own depth | pieces | unspendable | the count is the most pieces the visit's own depth cap can produce, so the depth cap ends the walk first (fairly sure, by the arithmetic of the constructors; it holds only if each caller passes its real depth) |
| geom-core/src/linalg/min_norm.rs min_norm loop literal 64 | 64 | major iterates | reached | the last iterate stands as the least-norm point; a direction only, each use re-certified (patch.rs norm cover takes the max of certified readings, topo injective.rs gordan keeps the direction only if it certifies) (fairly sure; a better direction can prove more, never another truth) |
| geom-core/src/linalg/min_norm.rs min_norm inner loop literal 8 | 8 | minor cycles per major iterate | reached | the current corral weights go on to the next major iterate; same use as the row above |
| geom-core/src/spline/compose/patch.rs frank_wolfe_iterates literal 64 | 64 | steps | reached | every iterate is a direction read for a certified lower bound on a norm and the best is kept, so an enclosure that more steps narrow |
| geom-core/src/spline/compose/tensor.rs COVER_TURNS | 2^20 | turns of the cover's worklist | refuses | CoverRead::Refused (sure at this layer; the callers of the cover outside these crates not read) |
| geom-core/src/linalg/svd.rs JACOBI_SWEEPS | 12 | sweeps | count | always runs all sweeps, no early exit and no convergence test (sure; a larger number would move bits, and it is part of the construction) |
| geom-core/src/linalg/angle.rs Turns::sin_cos EXACT | 2^51 | denominator of a turn's fraction | route | returns None and Angle::sin_cos (and the versine pair) answers from radians.sin_cos(), another spelling of the same real with other bits (sure; a limit of representation (4*den must be exact), not work) |
| geom-core/src/linalg/angle.rs integer EXACT | 2^53 | magnitude of an integer read as one literal | unspendable | past it the integer is spelled hi*2^32+lo, a representation switch and no work bound |
| geom-core/src/real.rs LESS_SIN_LAST_TERM | 10 | series terms | count | the series is summed to this term always, below the switch at 2.0 |
| geom-core/src/period.rs gallop and bisection on i32 marks | i32::MAX (about 31 + 31 steps) | doublings, halvings | refuses | a mark past i32 answers Err(unnamed()) (sure that the bisection closes; the refusal is for a mark the type cannot name) |
| geom-core/src/spline/pieces.rs, compose.rs, compose/tensor.rs BINOMIAL_EXACT_MAX, BINOM_EXACT_MAX | 56 | polynomial degree | format | a row past it is NaN and every bound read from it is refused (sure of the NaN; the refusal's name varies by caller) |
| geom-core/src/spline/derivative.rs QUOTIENT_MAX_DEGREE | 56 | polynomial degree | format | the statement returns None: mesh refuses TessellateError::UnsupportedCurve, geom-brep PatchBoundError::DegreeAboveCeiling, geom's speed bounds read poison; geom-brep integral_area_floor takes 0.0, a weaker lower bound |
| geom-core/src/sym/deferred.rs LAST | u32::MAX - 3 | entries in the process | refuses | a Zero past it is kept as no entry and discharges as nothing, so the reader reports it unproven (sure of the code; needs 4e9 deferred decisions) |
| geom-core/src/sym/resting.rs set numbers (u32) | u32::MAX | resting sets | refuses | the mark becomes Rests::LOST, which is never discharged |
| geom-core/src/sym.rs SymBudget.max_terms | 4096 (drive), 512 (editor-core coincide/replay.rs), 64 (sym/question.rs) | terms of one normal form | undecided | the node is frozen into an indeterminate of its own and the walk goes on, so an identity above it may go unproved (or, a frozen node matching itself, may be proved where the opened one is not); the decision then takes the retry ladder, the read door, else the numeric answer (sure; never a sign that is false. See Suspects 1, 2, 3) |
| geom-core/src/sym.rs SymBudget.max_degree | 128 (all three) | total degree of a form | undecided | as max_terms (sure; the drive's docs name it as the dial that binds. See Suspects 1, 2, 3) |
| geom-core/src/sym.rs WORK_PER_TERM (SymBudget::max_work) | 128 per term of the budget | term pairs in a product, coefficient operations in a gcd, steps in a division | undecided | a product past it freezes the node; a gcd or division past it makes no cancellation (fell_short) and the form goes on in higher terms; a root square is held unreduced (sure; can change the normal form, which only the identity test, the folds and the rendered text read. See Suspects 1, 2, 3) |
| geom-core/src/sym/rational.rs COEFF_BITS (coeff_bound) | 256 | bits of a coefficient's integer | undecided | the ring operation answers None and the node freezes (or a gcd's lift is declined) (sure; a wider ring is recorded as losing discharges as well as gaining them. See Suspects 1, 2) |
| geom-core/src/sym/algebra.rs REDUCE_STEPS | 256 | square substitutions on one top residual | undecided | reduce returns None, the residual is not shown zero, and the ladder goes to its next rung |
| geom-core/src/sym.rs EARLY_STEPS | 64 | rule A/B substitutions at one node of the early walk | undecided | the node keeps its un-reduced form, so a cancellation above may be missed |
| geom-core/src/sym.rs EARLY_AB_TERMS | 512 | terms of a node's form | undecided | the node's form is left as it is, with no A/B reduction |
| geom-core/src/sym.rs RETRY_FORMS (SymRetry.max_forms) | 200000 | forms held by one retry attempt for one node | undecided | the ladder stops offering that attempt to the node's later decisions, which stay with the read door or the numeric answer (sure; depends on what the node decided before, by design) |
| geom-core/src/sym.rs MASKS | 2 | kept-atom retry attempts | count | the array's length; both are always offered |
| geom-core/src/sym.rs REDUCTION_FORMS | 50000 | remembered reductions | unspendable | past it a reduction is not remembered and is computed again to the same form (sure; a cache size, spent without effect on an answer) |
| geom-core/src/sym/form.rs SETTLE_GCDS_CAP | 16384 | remembered gcds | unspendable | the memo is emptied and filled again; a gcd is a function of its key (sure; a cache size) |
| geom-core/src/sym/form.rs SORTED_PRODUCT_PAIRS | 1024 | term pairs | unspendable | past it the product is taken by one stable sort in place of insertions, with the same sums in the same order (by the docs and the code's order; the same polynomial either way) |
| geom-core/src/sym.rs ALIAS_DEPTH | 64 | links followed in the registered-identity table | undecided | alias returns the representative it had reached, so two members of one longer chain do not meet and a cancellation is missed (sure of the code; I know of no document with such a chain. The cycle check reads the same walk) |
| geom-core/src/sym/gcd.rs primes() literal 12 | 12 | primes tried in the lift | undecided | gcd returns None, read as no cancellation found; it is not noted as the budget's (fell_short is not called) (sure; about 744 bits of modulus against a 256-bit ring, so the ring's bound is likely to refuse first) |
| geom-core/src/sym/gcd.rs brown literal 4*(bound+2)+8 | computed from the degree | evaluation points | undecided | returns None, no cancellation found (sure; unlucky points are at most a few against primes near 2^62, so I think it is never spent) |
| geom-core/src/sym/gcd.rs projected_coprime take(2) | 2 | primes | undecided | answers Some(false), no claim, and the gcd is taken in full (sure; the same answer at more cost) |
| geom-core/src/sym/rational.rs SMALL_PRIMES | 24 primes, 3 to 97 | trial divisors for a square part | undecided | a square factor of a larger prime stays under the root, so a cancellation may be missed (sure; both spellings of one value split alike) |
| geom-core/src/sym/rational.rs isqrt_u128 literal 8 | 8 | Newton steps | unspendable | two correcting loops after it reach the exact floor root whatever the steps gave |
| geom-core/src/sym/rational.rs f64_bracket literal 4 | 4 | ulps opened each side | count | a fixed outward widening |
| geom-core/src/sym/trig.rs MAX_MULTIPLE | 32 | multiple of the angle in sin/cos of q*atan(X) | undecided | no closed form, the sin or cos stays an opaque atom (sure; a missed identity) |
| geom-core/src/sym/trig.rs MAX_HALVINGS | 2 | halvings of the angle | undecided | as MAX_MULTIPLE |
| geom-core/src/sym/turn.rs STEPS | 4096 | product rewrites on one form | undecided | linear_poly returns None and the caller keeps the form with its products |
| geom-core/src/sym/turn.rs linear_poly literal 4*max_terms | 4 times the term budget | monomials waiting | undecided | as STEPS |
| geom-core/src/sym/signed.rs ROOT_TERMS | 64 | terms of a candidate polynomial root | undecided | poly_sqrt returns None, so a perfect square stays a sqrt atom, is not read non-negative, or is enclosed term by term (sure; a missed fold or a wider enclosure) |
| geom-core/src/sym/signed.rs is_square_at_a_point literal 40 | 40 | exponent of one indeterminate | undecided | answers true, which hands the polynomial on to the exact recurrence (sure; a filter, no effect on the answer) |
| geom-core/src/sym/signed.rs ENCLOSE_DEPTH | 8 | atoms nested | undecided | no enclosure: the decision read takes no arm of a select/min/max (the node stays an atom) and the read door loses its form-enclosure method, keeping its others (sure; the arm it takes when it does is certified, so the same truth) |
| geom-core/src/sym/manifest.rs ATOM_DEPTH | 4 | atoms nested | undecided | the form is not shown positive, so abs/copysign/atan2 are not folded |
| geom-core/src/sym/question.rs BUDGET (max_terms, max_degree) | 64 terms, degree 128 | terms and degree of a form | route | Expression::proves_zero answers None, and profile's axis_of and sweep's extrude then spell a direction or a component from its value and not as the literal (sure of both sites. See Suspects 1) |
| geom-core/src/sym/question.rs RETRY (SymRetry::kept_atom, max_forms) | 2 attempts, 200000 forms | retry attempts and forms | route | as BUDGET |
| geom-core/src/sym/report.rs EXPLAIN_FORM_TERMS | 80 | terms of a form written out | reached | the form is described by its size and not written (sure; diagnostic text of an instrument, builds nothing) |
| geom-core/src/sym/report.rs EXPLAIN_FORM_BYTES | 4500 | bytes of one node's text | reached | the text is spelled shallower and marked as shortened (sure; diagnostic text) |
| geom-core/src/sym/report.rs DEPTH | 4 | atoms nested in the text | reached | a deeper atom is written name(...) (sure; diagnostic text) |
| geom-core/src/sym/report.rs TEXT_BUDGET, RENDER_BUDGET | 256 KiB, 3 times that | bytes of a decision's text | reached | the text is spelled one level shallower at a time, or ends with a mark that says what was left out (sure; diagnostic text) |
| geom/src/projection_policy.rs PROJECT_MAX_ITERS | 32 | Newton steps from one seed | reached | the loop breaks with ProjectionStop::Budget and returns the best iterate it held, as a foot like any other; a value used to build (sure of the loop and that stopped_foot.rs does not read the stop. See Suspects 4) |
| geom/src/projection_policy.rs PROJECT_SEEDS_PER_SPAN | 8 (8 by 8 on a surface) | seeds per knot span | count | the nearest sample seeds Newton, so a finer grid can pick another foot (sure; part of the construction) |
| geom/src/curves/one_foot.rs SEARCH_STEPS | 32 | Gauss-Newton steps | reached | the last iterate goes on as the centre of the bracket search; a value used to build, though the foot is then bracketed and settled about it (sure of the loop. See Suspects 5) |
| geom/src/curves/one_foot.rs STEP_HALVINGS | 16 | halvings of one step | reached | no step is taken and the search stops at the iterate it holds, which goes on as above (sure; usually the iterate is then converged to rounding) |
| geom/src/curves/one_foot.rs BRACKET_TRIES | 48 | widenings of the bracket (three loops) | route | FootSearch::Unproved becomes FootUnsettled::Unproved; topo's carrier_foot refuses on it, while others go on: geom-brep pair_section polished keeps the witness parameter, geom on_carrier keeps the seed or restarts from the walk's piece, mesh lens.rs reads no foot (sure of the named callers. See Suspects 6) |
| geom/src/curves/one_foot.rs REFINE_STEPS | 64 | halvings of the bracket (two loops) | reached | the bracket's middle or end goes on as the candidate; a value used to build (fairly sure: adjacent floats end the loop first except for a root near t = 0. See Suspects 7) |
| geom/src/curves/on_carrier.rs PIECE_BUDGET through walk_kept | 4096 | pieces | refuses | PieceWalkRefusal::Exhausted in a CarrierRefusal |
| geom/src/curves/conic.rs FOOT_STEPS | 8 (nine rounds) | steps | count | always run in full; the result is a maximum of certified lower bounds on a distance |
| geom/src/carrier_speed.rs LENGTH_PIECES | 32 | pieces | count | a certified upper bound on a length, summed over a fixed cut |
| geom/src/curves/conic/polynomial/norm.rs MOST_PIECES | 128 | pieces of the window | count | a window of more than about four turns is cut in wider pieces and the bound still holds |
| geom/src/curves/conic/polynomial/norm.rs MOST_HALVINGS | 192 | halvings in refine | reached | returns the looser certified bound it had; an enclosure that more halvings narrow (sure of this layer; its readers in blend and ring_clearance decide verdicts by it, and I did not read whether one stores the bound) |
| geom/src/curves/conic/polynomial/norm.rs NEWTON_STEPS | 4 | steps | count | fixed; only locates where the certified read is taken |
| geom/src/curves/conic/polynomial.rs MAX_DEGREE | 4 | degree | unspendable | past it is unreachable!; the constructors in the crate make no higher degree (by reading the constructors, not each caller) |
| geom/src/curves/fit.rs FIT_REMOVAL_BUDGET | 16384 | remove_knot attempts | refuses | FitError::BudgetExhausted { budget, achieved }, never a partial curve; geom-brep pcurve.rs hands it on as PcurveError::Fit |
| geom/src/curves/nurbs.rs SPEED_PIECE_SPLITS | 32 | cuts per span | count | a certified speed bound over a fixed cut |
| geom/src/surfaces/nurbs.rs STRETCH_PIECE_SPLITS | 2 | cuts per span | count | a certified stretch bound over a fixed cut |
| geom/src/curves/periodic_nurbs.rs MOST_TURNS | 32 | turns of the window | refuses | length_upper_bound reads poison, which no decision admits (sure of the poison; the refusal's name depends on the reader) |
| geom/src/curves/periodic_nurbs.rs PERIODIC_MIN_KNOTS | 3 | knots | format | PeriodicError::Count (a lower limit on input) |
| geom/src/cover/readings.rs SPLINE_PIECES | 4 | pieces | count | a hull over a fixed cut |
| geom/src/cover.rs literal 4 (line 2023) | 4 | pieces | count | a certified upper bound over a fixed cut |
| geom/src/datum.rs ANALYTIC_DATA_MAX | 6 | numbers of an analytic datum | format | a compile-time assertion |
| geom/src/surfaces/inversion.rs INVERT_DEPTH | 64 | halvings of a cell | unspendable | a direction is cut only while wider than 1e-9 of the chart, about 30 halvings each and 60 together (sure, for a chart whose width is what the 1e-9 is taken of) |
| geom/src/surfaces/inversion.rs INVERT_MAX_CELLS | 65536 | cells visited | refuses | SurfaceInversionRefusal::Budget { cells }; no foot found so far is returned |
| geom/src/surfaces/inversion.rs INVERT_SAME_FOOT, INVERT_FLOOR as the subdivision's floor | 1e-9 of the chart, 1/1024 of the radius | width at which a cell is cut no more | reached | a floor cell is answered by Newton alone from its centre, and one that does not settle is reported only if no foot lies in its patch; the list of feet found goes on (sure of the code. See Suspects 8) |

#### `geom-brep`: the sections (`ssi`, `pair_section`, `intersect`)

| Site | Bound | Unit | When spent | What happens |
|---|---|---|---|---|
| geom-brep/src/ssi.rs SSI_FIT_DEGREE | 3 | spline degree | count | degree of the fitted carrier; also the least sample count (degree+1) |
| geom-brep/src/ssi.rs SSI_MAX_STEPS (march.rs march) | 20000 | march steps and retries | refuses | SsiError::StepBudget; ends::branches returns it through neither (sure for the open branches; for a seeded closed loop see the next row) |
| geom-brep/src/ssi.rs SSI_MAX_STEPS (handle.rs closed_loops) | 20000 | march steps from one seed | undecided | the seed's StepBudget goes to refused and is dropped if a later seed's certified branch tube holds that seed; other bits can be built (the loop starts at another seed) (sure of the code, weak suspect: another seed of the same loop would have to need fewer steps) |
| geom-brep/src/ssi.rs SSI_MAX_STEPS (refine.rs refine_by_certificate) | 20000 | samples of a refit | refuses | SsiError::RefinementExhausted with RefineStop::StepBudget (sure for every certified door; in ends::branches a refused Hermite candidate goes on to the march) |
| geom-brep/src/ssi.rs SSI_MAX_STEPS (trace_plane_nurbs_within) | 20000 | samples of a refit | reached | Err(e) => refused.ok_or(e)? returns the LAST REFUSED triple as the trace; a value built, not an enclosure (sure; reached only by the public uncertified door trace_plane_nurbs_uncertified, whose callers I found are tests) |
| geom-brep/src/ssi.rs crossing_cube loop | until reach &lt; NODE_END_SEED*K*eps | halvings of a node cube | refuses | NodeUnisolated; a length floor, not a count |
| geom-brep/src/ssi.rs finish_r3 loop, NODE_GRADE_LEVELS | 5 | grades | refuses | NodeGradesExhausted (sure; each grade inserts more knots, so the climb itself is the construction) |
| geom-brep/src/ssi/certify.rs SSI_TUBE_RUNGS (climb_tube) | 20 | radii of the tube ladder | refuses | TubeStraddles, TubeNotOneArc, TubeProbeSilent or CertificateEscalated; first the Spans layout and the certificate grid are tried with the same ladder (sure; at extent/eps above about 3.4e7 the 20 binds before the 8 eps floor) |
| geom-brep/src/ssi/certify.rs SSI_TUBE_RUNGS (narrow_rung / narrowest_proving) | 20 | radii, read from the narrowest | reached | returns the narrowest listed rung that proves, stored as SsiTube::Spatial.narrow and used by pair_section Tube::of for pads and boxes; an enclosure (sure; more rungs give a narrower enclosure, but the rung is a reported number) |
| geom-brep/src/ssi/certify.rs SSI_TUBE_RUNGS (boundary.rs side_region, corner_class) | 20 | radii | undecided | no rung holds the strip: the side falls to Apart/None and to the crossing roots, or refuses BoundaryGraze; other bits can be built (region or branches) (code read, no input tried; see Suspects) |
| geom-brep/src/ssi/certify.rs SSI_CERT_SPANS | 32 | least breaks of the certificate grid | count | grid of the certificate |
| geom-brep/src/ssi/certify.rs CERT_SAMPLES loops | 9 | samples per span (limb 1) | count | fixed samples (sure; the constant is in geom-brep/src/certify.rs) |
| geom-brep/src/ssi/certify.rs SSI_HULL_WORK (subdivide) | 4096 | spans recomputed | reached | Subdivided::Bound(lowest hull, HullStop::Work); hull_limb DROPS the stop and decides that sup: past eps it refuses CertificateLimb located at the spans, which refine_by_certificate answers with a refit and ends::branches with the march (sure; the sup is an enclosure, but its spending selects another carrier) |
| geom-brep/src/ssi/certify.rs SSI_HULL_CUTS (subdivide) | 1024 | breaks inserted | reached | the last round is truncated to the breaks left, then as SSI_HULL_WORK (HullStop::Work) (sure; same consequences) |
| geom-brep/src/ssi/certify.rs descent PATIENCE (hull, cover and pads descents) | 2 | idle rounds | reached | Stop::Stall: the hull, cover or pad reading stops where it stands, then as the Work stop of the same loop (sure of the use; the constant is in geom-brep/src/descent.rs) |
| geom-brep/src/ssi/certify.rs ESCAPE_ROUNDS (image_escape) | 16 | halving rounds | reached | the escape past the wall's rectangle reached so far, an enclosure; past eps chart_domain_limb refuses CertificateLimb{rectangle:true}, located, so the same refit or march follows (sure of the code; that 17 rounds would pass where 16 do not needs an escape within 2^-16 of eps, very thin) |
| geom-brep/src/ssi/certify.rs COVER_PER_BOX, COVER_FLOOR (CoverBase::at) | max(2048, 16 per first link) | links made | undecided | CoverStop::Work: the cover keeps a link that is no graph, the rung is not proved, and climb_tube goes to the next (half) radius, which can certify; other bits (tube radius, boxes, transversality) (sure; see Suspects) |
| geom-brep/src/ssi/certify.rs NODE_END_HALVINGS (chain_hulls) | 128 | halvings toward one node end | undecided | None: probe_tube_chart gives Ok(None) and climb_tube tries the next rung; chart_tube gives None; the other rung is another tube radius (practically unspendable: 128 halvings take a span below its parameter's resolution, but nothing in the code proves it) |
| geom-brep/src/ssi/certify.rs PAIR_TUBE_BOXES | 16 | boxes per run | count | size of a chunk |
| geom-brep/src/ssi/certify.rs certify_branch second grid; chart_ladder Runs then Spans | 2 each | readings of limb 3 | undecided | a refused limb 3 is read again on the certificate grid, or in the Spans layout, and that answer's radius, layout and boxes are what is recorded (sure; a fixed ladder of its own, but every cap inside limb 3 routes into it) |
| geom-brep/src/ssi/certify.rs node_ends loop | until reach &lt;= NODE_END_SEED*K*eps | halvings of a node box | refuses | None, no node box; a length floor, not a count (sure of the floor; the refusal reaches the caller as limb 3's) |
| geom-brep/src/ssi/certify.rs cube_ends loop | half *= 0.5 | halvings | unspendable | ends when the cube no longer holds the link, whose reach is checked positive first |
| geom-brep/src/ssi/ends.rs NODE_GRADES (node_grades) | 512 | knots inserted per node end | reached | the grading stops short of the node and the carrier is refitted and certified with the knots reached; a value used to BUILD (sure of the code; see Suspects for the pose it takes) |
| geom-brep/src/ssi/ends.rs NODE_SETTLES (enter; march.rs NodeExit::enter) | 48 | settled samples toward the node | reached | stops adding samples and pushes the node's centre; the samples reached are fitted; a value used to BUILD (sure of the code; practically unspendable: each step takes 0.25 to 0.75 of the reach, so the 64 tol exit comes after about 20) |
| geom-brep/src/ssi/ends.rs NODE_GRADE_FINE | 2 | levels finer on the last chord | count | grading rule |
| geom-brep/src/ssi/ends.rs NODE_GRADE_LEVELS (chart lane) | 5 | grades | refuses | the last grade's TubeStraddles is returned, not located (sure; in ends::branches a Hermite refusal then goes to the march) |
| geom-brep/src/ssi/ends.rs SHORT_BRANCH_STEPS | 5 | steps of a short branch | count | sample count |
| geom-brep/src/ssi/refine.rs fit_minimum while | 4 samples | samples | refuses | RefinementExhausted{NothingToHalve}, MarchShortOfFit or ShortBranchUncertified |
| geom-brep/src/ssi/march.rs SSI_NEWTON_ITERS (march step) | 8 | Newton iterations | refuses | newton_refine returns None (never its last iterate): StepRefinementFailed; near an exit, RectExit/NodeExit::unsettled ends the branch at the predicted state (sure of None; the unsettled exits build an end from the prediction, see Suspects) |
| geom-brep/src/ssi/march.rs SSI_NEWTON_ITERS (march_seeds, closed_loops) | 8 | Newton iterations | undecided | SeedRefinementFailed skips the seed and the next seed is marched; other bits (the loop starts elsewhere) (sure; see Suspects) |
| geom-brep/src/ssi/march.rs SSI_NEWTON_ITERS (push_boundary) | 8 | Newton iterations per bisection | route | None is read as outside (hi = mid), so the open end lands at another parameter (sure; see Suspects) |
| geom-brep/src/ssi/march.rs SSI_NEWTON_ITERS (ends::enter, NodeExit::enter, refine::halve) | 8 | Newton iterations | route | settling toward the node stops, or the gap is counted unsettled and not halved; the fit is taken on the samples there are (sure; see Suspects) |
| geom-brep/src/ssi/march.rs SSI_NEWTON_ITERS (pair.rs settle_crossing; handle.rs settle) | 8 | Newton iterations | refuses | EndNotOnLocus; SeedRefinementFailed |
| geom-brep/src/ssi/march.rs SSI_SLAB_BISECTIONS (push_boundary) | 32 | bisections | count | no early exit; the best state is pushed as the carrier's end (sure; it is a fixed count whose value is in the bits: more bisections move the end by at most 2^-32 of a step) |
| geom-brep/src/ssi/march.rs SSI_LEAVING_BISECTIONS | 32 | bisections | count | no early exit; picks the state read to say whether a leaving step is kept (sure of the count; the bits of the kept step do not come from it) |
| geom-brep/src/ssi/exhaust.rs SSI_MAX_CELLS (sweep: seeding and accounting) | 200000 | cells | refuses | SsiError::CellBudget; crossing_refused renames it SectionError::Pinched beside a decided point |
| geom-brep/src/ssi/exhaust.rs SSI_MAX_CELLS (spline_implicit sweep.rs, cells and crease lines) | 200000 a piece, 200000 a crease line | cells | route | Declined::Budget: spline_implicit::section and curved::section go to the whole reading (all), which lists marched components; other bits (sure; see Suspects) |
| geom-brep/src/ssi/exhaust.rs SSI_MAX_CELLS (spline_implicit/sides.rs stretches) | 200000 for four sides | stretches | refuses | SsiError::CellBudget through past_the_band |
| geom-brep/src/ssi/section.rs SIDE_SIGN_HALVINGS (read_section) | 200000 | halvings | refuses | SideSignBudget |
| geom-brep/src/ssi/section.rs SIDE_SIGN_HALVINGS (boundary.rs stretch_clear) | 200000 | halvings | undecided | Err is read as not clear, side_stretch is false, and the arc proof falls to boundary_zeros or a Shortfall, then the next rung; another tube radius can be recorded (sure of the code; no input known) |
| geom-brep/src/ssi/section.rs SECTION_SETTLE_ITERS (settle_by) | 128 | bisections | refuses | the last iterate is returned only if it is within the tolerance, else None and EndNotOnLocus |
| geom-brep/src/ssi/boundary.rs STRIP_PIECES_LOG2 (strip_reach, side_region) | 6 (64 pieces) | doublings of the strip pieces | undecided | keeps the best reach; a rung whose reach spills goes on to the next narrower rung, or past the ladder to Apart/None and the crossing roots; other bits (sure of the code; see Suspects) |
| geom-brep/src/ssi/boundary.rs STRIP_PIECES_LOG2 (read_stretch_by, stretch_clear) | 64 | pieces | count | fixed grid of a stretch |
| geom-brep/src/ssi/boundary.rs CURVED_PARTIAL_PIECES | 8 | pieces per axis | count | enclosure grid |
| geom-brep/src/ssi/four.rs EXIT_DEPTH, EXIT_PIECES (face_walk, one_arc_pair, reaches_end) | 40 halvings, 4096 pieces | pieces of a face walk | undecided | a Shortfall (Undecided, AlongSide, EndOnSides): the rung is not proved, climb_tube tries the next; another tube radius (sure; see Suspects) |
| geom-brep/src/ssi/four.rs EXIT_DEPTH (pair boundary pass) | 40 | halvings | refuses | PairBoundaryUnresolved{Unresolved} |
| geom-brep/src/ssi/four.rs PAIR_BOUNDARY_PIECES | 262144 | pieces | refuses | PairBoundaryUnresolved{Budget} |
| geom-brep/src/ssi/four.rs COVER_CUTS (covered, from face_walk) | 256 | cuts of one piece | undecided | false: the piece is walked as if no row cover held it, so a root inside the cover can be listed as a crossing (code read; weak suspect) |
| geom-brep/src/ssi/four.rs COVER_CUTS (PairCell::covered_by) | 256 | cuts of one cell | refuses | the cell is halved further, then ExhaustivenessInconclusive or CellBudget (sure; a halved cell answers the same truth) |
| geom-brep/src/ssi/four.rs ROW_PIECES | 8 | first pieces of a row | count | first cut |
| geom-brep/src/ssi/four.rs ROW_DEPTH (row_cover, from pair.rs) | 10 | halvings of a row piece | undecided | Unread: the next narrower width of cover_rungs is tried, whose cover boxes differ; the last refuses CoverUnread, a turning row PairRowTangent (sure; see Suspects) |
| geom-brep/src/ssi/four.rs ROW_DEPTH (row_crossing, from certify.rs) | 10 | halvings of a row piece | refuses | the unread piece is an invalid margin, so row_crossing_verdict gives CertifyError::Escalated |
| geom-brep/src/ssi/pair.rs cover_rungs while | until 4 cells of the accounting floor | halvings of the cover width | refuses | CornerUnsigned or CoverUnread; a width floor, not a count |
| geom-brep/src/ssi/pair.rs WITNESS_HALVINGS (branch_witness) | 48 | halvings of the slice | reached | None: spline_pair::listed reports the component with witness None and pad 0, and does not refuse (sure of the code; a longer search can put a witness in the listing; see Suspects) |
| geom-brep/src/ssi/node.rs KRAWCZYK_ROUNDS (isolate_split) | 12 | Krawczyk rounds | undecided | Isolated::Unsettled; in sweep/critical.rs it is Point::Open, so the cell is halved and the point decided from a smaller box, whose midpoint is the reported touch or node (sure of the code; rarely spent, the meet converges quadratically and stops when no side narrows) |
| geom-brep/src/ssi/node.rs KRAWCZYK_ROUNDS (located) | 12 | Krawczyk rounds | reached | Some(held), the box reached; an enclosure |
| geom-brep/src/ssi/node.rs KRAWCZYK_ROUNDS (crossing.rs isolate) | 12 | Krawczyk rounds | reached | Alone(z) with the box reached; its centre is the node point carriers end at, a value used to BUILD (sure of the code; rarely spent, as above) |
| geom-brep/src/ssi/node.rs NODE_BOX_SPLITS | 8 | pieces per axis | count | grid of the Hessian reading |
| geom-brep/src/ssi/one_arc.rs EXIT_DEPTH, EXIT_PIECES (edge_runs, boundary_zeros) | 40 halvings, 4096 pieces | pieces of a box edge | undecided | None, Shortfall::Undecided: next rung, then Spans layout, then certificate grid; another tube radius, else TubeNotOneArc (sure; see Suspects) |
| geom-brep/src/ssi/one_arc.rs EXIT_DEPTH, EXIT_PIECES (face_walk, r3_reaches_end) | 40 halvings, 4096 pieces | pieces of a box face | undecided | one grown Krawczyk box, then None and Shortfall::Undecided; next rung as above (sure; see Suspects) |
| geom-brep/src/ssi/one_arc.rs NEAR_HALVINGS (crossing_near, near_end) | 1100 | halvings | unspendable | the interval ends at adjacent floats first; else Near::Unknown and Undecided (fairly sure: 1100 is past f64's exponents, by the doc and the loop's mid == end exit) |
| geom-brep/src/ssi/one_arc.rs NARROWINGS (narrow; also four.rs slice_root, fold.rs read) | 64 | Krawczyk meets | reached | the root's box reached; an enclosure read in containment and disjointness tests, and as the centre and pad of branch_witness (fairly sure it is not spent: the R3 and fold loops stop unless a side halves) |
| geom-brep/src/ssi/enclose.rs STATIONS | 16 | stations along a cell | count | where a chart enclosure is seated |
| geom-brep/src/ssi/enclose.rs BLOCK_PIECE_SPLITS | 2 | pieces per axis | count | enclosure grid of a block |
| geom-brep/src/pair_section.rs PAD_SPLITS (parts) | 3 | halvings of a tube box | count | parts the pad is read over (sure; more only narrows the reported pad) |
| geom-brep/src/pair_section.rs PAD_SAMPLES | 9 | carrier points per box | count | points the pad is read against |
| geom-brep/src/pair_section/gap.rs GAP_START | 5 (32 cells) | halvings of the turn | count | first cut |
| geom-brep/src/pair_section/gap.rs GAP_FINEST | 50 | halvings of the turn | refuses | the cell's refusal is held; critical_gap gives Indeterminate, SectionError or TorusPoseRefusal::Undecided (sure, except the torus pair, next row but one) |
| geom-brep/src/pair_section/gap.rs GAP_CELLS | 16384 | cells | refuses | refusal(Stopped::Budget), an Indeterminate (sure for cylinder x torus and the other single sweeps) |
| geom-brep/src/pair_section/gap.rs GAP_CELLS, GAP_FINEST (torus.rs torus_gap) | 16384, 50 | cells, halvings | undecided | torus_gap asks the sweep again with the tori exchanged; Transverse is the same truth, but Tangent{margin} is the other sweep's margin (sure; only the reported margin can differ) |
| geom-brep/src/pair_section/ruling.rs START | 32 | first cells of the turn | count | first cut |
| geom-brep/src/pair_section/ruling.rs BUDGET, FLOOR (discriminant_cell, branch_side, passes, leaf) | 32768 cells, 2pi/2^40 | cells; width | refuses | SweepRefusal::Escalated, SectionError::Escalated (sure; a touch whose monotone_over is cut short is None and the same cell then escalates) |
| geom-brep/src/pair_section/ruling.rs FLOOR (monotone_over in touch) | 2pi/2^40 | width | undecided | no touch on this cell; it is halved and the touch decided on a smaller cell, whose angle and point differ in the last digits (code read; no input known) |
| geom-brep/src/pair_section/ruling.rs BUDGET, FLOOR (split_piece, winds_about) | 32768 cells, 2pi/2^40 | cells; width | reached | read_windings pushes the reason to unclaimed and leaves winds_partner false; the section is still answered (sure; see Suspects) |
| geom-brep/src/pair_section/ruling.rs SETTLE (settle, a cut end) | 48 | bisections | reached | the last midpoint is the cut end's point; a value REPORTED and built from (sure; 48 halvings of a cell of at most about 0.2 rad reach the angle's last bits, so more change nothing or one ulp) |
| geom-brep/src/pair_section/ruling.rs SETTLE (touch, first loop) | 48 | bisections | reached | the bracket of the slope's change, from which the touch's core cell and angle are built (sure of the code; at the angle's resolution as above) |
| geom-brep/src/pair_section/ruling.rs SETTLE (touch, second loop) | 48 | bisections | count | no early exit; the two edges of the flat stretch (sure; its last iterates place the touch's angle) |
| geom-brep/src/pair_section/ruling.rs COVERAGE_START, COVERAGE_DEPTH, COVERAGE_CELLS, COVERAGE_CELLS_PER_BOX | 64, 30, 262144, 1024 a box | cells and halvings | refuses | coverage returns Err(cell), a debug_assert failure in ssi.rs; it is not read in a release build (sure; the three callers are under cfg(debug_assertions)) |
| geom-brep/src/pair_section/spline_implicit.rs BRACKET_DOUBLINGS (bracket) | 64 | doublings | unspendable | the step passes the window first: it starts at 2^-32 of its narrower side or more (const assert), and leaving gives None |
| geom-brep/src/pair_section/spline_implicit.rs BRACKET_HALVINGS (bracket) | 64 | bisections | reached | the bracket reached, which sets only the witness's pad; an enclosure (sure; the witness point is the arc's middle either way) |
| geom-brep/src/pair_section/spline_implicit/sweep/critical.rs REGION_ROUNDS (region) | 64 | halvings of a trial region | reached | returns last, the isolating box, as the point's region (practically unspendable: the trial goes under half the width of last first unless that is narrower than about 2^-69 of the piece) |
| geom-brep/src/pair_section/spline_implicit/cells.rs FIRST_CUTS (Enclosure::first) | 12 | halvings of a tube window | reached | the cell is kept as wide as it is; an enclosure, a wider reported pad and boxes |
| geom-brep/src/pair_section/spline_implicit/cells.rs SAMPLES | 17 to 1025 | carrier points | count | points the pad is read against (sure; the upper clamp only widens the pad of an arc over 256 rungs long) |
| geom-brep/src/pair_section/spline_implicit/cells.rs SAMPLE_STRIDES (nearest) | 64 16 4 1 | strides | count | each stride loops only while the distance strictly falls |
| geom-brep/src/pair_section/spline_implicit/cells.rs REFINE_PER_CELL, REFINE_FLOOR (apart); CYCLE | max(2048, 16 a cell); 2 | cells halved; rounds a cycle | refuses | CarryRefusal::PadsMeet{stop: PadsStop::Work or Stall} for each arc that still meets another |
| geom-brep/src/pair_section/winds.rs once_round while | k doubles while n/k >= 4 | groupings | refuses | false, then gated, else WindsRefusal::Unordered; bounded by the data |
| geom-brep/src/intersect/conic_arc.rs MAX_HALVINGS | 16 | halvings of a window | refuses | ConicArcError::SpansUnsettled (sure; the doc shows no finite window needs them) |
| geom-brep/src/intersect/section_bounds.rs PIECES | 8 | pieces a span | count | boxes the floors are read over |

#### `geom-brep`: the rest

| Site | Bound | Unit | When spent | What happens |
|---|---|---|---|---|
| geom-brep/src/carrier_image.rs IMAGE_ROUNDS | 24 | refinement rounds | route | the first build that still misses, and whose path landed on a side of the chart, is built again once with C0 breaks at the landings; otherwise, and after the second build, ImageRefusal::Miss (sure (loop :889, capped :1074)) |
| geom-brep/src/carrier_image.rs IMAGE_KNOTS | 4096 | knots of the image being fitted | route | same exit as IMAGE_ROUNDS: second build with breaks where the path landed on a side, else ImageRefusal::Miss (sure (:1075)) |
| geom-brep/src/carrier_image.rs FOLLOW_HALVINGS | 16 | recursion depth following a foot along the carrier | route | in path and miss it refuses Foot or OffWall; in crossing and landing the refusal is dropped with ok()? and the span takes a middle knot in place of the C0 break (sure of the two exits; not measured that an input reaches the second one, and a later round may ask again) |
| geom-brep/src/carrier_image.rs CROSSING_HALVINGS | 60 | halvings of a crossing bracket | reached | the end of the bracket reached is the break knot built (the loops (:1180, :1228) exit first on adjacent floats except where the crossing is within about 2^-12 of the start of the unit span; last bits only) |
| geom-brep/src/carrier_image.rs CLOSED_FORM_SPANS, IMAGE_DEGREE | 8, 3 | starting spans, degree | count | no cap |
| geom-brep/src/offset_fit.rs OFFSET_FIT_SAMPLE_CAP | 2304 | grid samples of the fit | refuses | SeedOverCap at the seed, WallReached (SampleCap) in the rounds, or BoundNotFinite |
| geom-brep/src/offset_fit.rs OFFSET_FIT_WORK | 16384 | work of the fit's descent | refuses | WallReached (Work) |
| geom-brep/src/descent.rs PATIENCE | 2 | idle rounds in a row | refuses | offset_fit gives RefinementStalled; ssi subdivide returns its lowest hull with stop Stall, which its caller decides or refuses (sure for offset_fit; the ssi side is another section of this list. The first idle round also changes the marking to both directions, which is a fixed schedule and not a cap) |
| geom-brep/src/offset_fit.rs OFFSET_FIT_DEGREE, OFFSET_FIT_SEED_PER_SPAN, OFFSET_CERT_SAMPLES | 3, 3, 3 | degree, seeds, samples | count | no cap |
| geom-brep/src/chart_cover.rs WINDOW_COPIES | 4 | domain copies a window is split over | refuses | split gives None, windows_in_domain gives None, edge_wedge face_turn has no turn and the wedge walk ends as a refusal (fairly sure; only caller is edge_wedge.rs:354) |
| geom-brep/src/chart_cover/laps.rs LAY_ROUNDS | 6 | halvings of a piece being laid | refuses | SsiError::UnsupportedCertificate (winds across its chart's seam more often) |
| geom-brep/src/chart_cover/laps.rs LAY_PIECES | 64 | pieces laid | refuses | same refusal as LAY_ROUNDS |
| geom-brep/src/chart_cover/laps.rs LAY_READS | 8 | reads per piece | count | no cap |
| geom-brep/src/chart_cover/laps.rs crossing loop :252 | none | halvings | unspendable | has no counter; ends on adjacent floats |
| geom-brep/src/chart_cover/repeated.rs COVER_LAPS | 16 | laps of a repeated chart | refuses | mesh UnsupportedNurbsFace through chart_over's note; a PropsError in props/quad/cover.rs |
| geom-brep/src/boundary_move.rs MOST_PARTS | 2048 | parts halved | reached | the parts still open are charged as they stand; the answer is an upper bound on the volume change (enclosure) |
| geom-brep/src/chart_singularity.rs SAMPLED_BUDGET | 16384 | halvings over the edge | refuses | Near::Unsettled, then Unread::Carrier (sure of the refusal; the depth-first walk may answer On at one t before it, and the only consumer (topo validate) ignores that t) |
| geom-brep/src/chart_singularity.rs SAMPLED_DEPTH | 60 | depth of a piece | refuses | the best sample is decided: in band refuses, else Unsettled refuses |
| geom-brep/src/chart_singularity.rs WALK_BUDGET | 32768 | samples of a loop walk | refuses | walk not cleared, Unread::Loop or SideUnread::Straddle |
| geom-brep/src/chart_singularity.rs WALK_DEPTH | 50 | halvings of a gap between samples | refuses | same as WALK_BUDGET |
| geom-brep/src/chart_singularity.rs SAMPLED_SPANS, WALK_SAMPLES | 64, 16 | starting spans, starting samples | count | no cap |
| geom-brep/src/contact.rs DEPTH | 10 | halvings of a contact piece | undecided | the piece reads Indeterminate or the cover reads Contact::Mixed; edge_wedge then refuses Mixed or, for a fitted spline carrier or an iso arc image, falls to the turn bound, which certifies the crease with closes None in place of Some: a different stored fact, not only a verdict (sure of the code path (contact_over); no reader of Tier3Facts::closes found outside tests) |
| geom-brep/src/contact.rs READS | 512 | pieces read of a contact cover | undecided | same as DEPTH (same as DEPTH) |
| geom-brep/src/contact.rs CONIC_PIECES | 8 | pieces of a conic | count | no cap |
| geom-brep/src/edge_wedge.rs SPAN_HALVINGS | 6 | halvings of a walk span | refuses | WedgeEscalation at WedgeRung::Span |
| geom-brep/src/edge_wedge.rs SPAN_STATIONS | 64 | stations added to a walk | refuses | WedgeEscalation at WedgeRung::Span |
| geom-brep/src/offset_meters.rs CellResolution::LADDER | Span, Quarters, Eighths (1, 4, 8 splits) | rungs of cell refinement | refuses | no rung clears the span: edge_wedge halves the span and then refuses (fairly sure; a finer rung could answer where the halving did, so stations read can differ, verdict only) |
| geom-brep/src/offset_meters.rs OFFSET_METER_LADDER | 16, 64 | rungs of chart splits | refuses | the finest rung's MeterResult::Meter is the refusal (sure; an answer is the first rung that passes, so a longer ladder only adds answers) |
| geom-brep/src/patch_bound.rs RATIONAL_CERT_SPLITS | 16 | pieces per knot span | count | no cap |
| geom-brep/src/patch_bound.rs QUOTIENT_MAX_DEGREE (:1080, :1387) | 56 (geom-core) | degree a quotient bound is formed at | reached | :1080 refuses PatchBoundError::DegreeAboveCeiling; :1387 gives the area floor 0.0, a wider enclosure (sure; the constant belongs to geom-core) |
| geom-brep/src/carrier_net.rs ORDER | 6 | order of the enclosing net | count | no cap |
| geom-brep/src/certify.rs CERT_SAMPLES | 9 | samples | count | no cap |
| geom-brep/src/edge_nurbs.rs PXN_WALL_SPANS | 16 | spans of the wall grid | count | no cap |
| geom-brep/src/edge_nurbs.rs PXN_FIT_SAMPLES | 33 | samples | count | no cap |
| geom-brep/src/memo.rs CAPACITY | 4096 | entries held | unspendable | a full memo is cleared and the value computed again; the value is a pure function of its key, so no answer sees it |
| geom-brep/src/pcurve.rs PCURVE_FIT_SAMPLES | 129 | samples | count | no cap |
| geom-brep/src/pcurve_cache.rs TOUCH_ROUNDS | 12 | halving rounds of two nets | reached | returns the hull of the signed separation as read so far (enclosure) for the caller to decide (sure; the same exit is taken on a stall and on SSI_HULL_WORK (:5117), the ssi reader's constant) |
| geom-brep/src/pcurve_cache.rs limb2_quick WORK | 256 | dyadic spans read | undecided | hands over to the rounds (offset_rounds), which can answer; same truth, a sound bound on the same distance (sure; the bound recorded in the certificate can have other bits, as an enclosure) |
| geom-brep/src/pcurve_cache.rs limb2_quick DEPTH | 30 | dyadic depth | undecided | same as limb2_quick WORK (same) |
| geom-brep/src/pcurve_cache.rs limb2_quick START, ORDER, apex_grading LEVELS, INCIDENCE_SAMPLES | 2, 12, 60, 64 | schedule, order, samples | count | no cap (sure; closed_form_grid takes at most SSI_CERT_SPANS, the ssi reader's) |
| geom-brep/src/pcurve_cache/closed_bound.rs GRID_CAP | 4096 | grid points | refuses | the bound has already refused; the grid only tells MissLocated from ResidualExceeded or Escalated |
| geom-brep/src/pcurve_cache/closed_bound.rs GRID_DENSITY | 16 | grid points per unit | count | no cap |
| geom-brep/src/pcurve_cache/patch.rs MAX_PIECES | 256 | pieces of a patch bound | undecided | over at DEGREE 6 the patch is read again at WIDE_DEGREE 10, a bound on the same quantity; over again it refuses PatchRefusal::Pieces (sure; bound bits differ, as an enclosure) |
| geom-brep/src/pcurve_cache/patch.rs DEGREE, WIDE_DEGREE | 6, 10 | degree | count | no cap |
| geom-brep/src/pcurve_cache/projected.rs MAX_REFINE | 20 | halvings of a sector | refuses | SectorRefused or Escalated |
| geom-brep/src/pcurve_cache/projected.rs Budget::implied_by_depth (:2798, :4598) | from depth | reads | unspendable | sized by geom-core so that the depth ends the walk first |
| geom-brep/src/pcurve_cache/projected.rs LEVER_DEPTH | 24 | halvings of a lever part | refuses | SectorRefused (Lever) |
| geom-brep/src/pcurve_cache/projected.rs APEX_GRADE | 60 | graded cuts towards an apex | reached | the cuts stop there and the envelope is read over them, wider or refused (fairly sure; enclosure) |
| geom-brep/src/pcurve_cache/projected.rs INCIDENCE_CUTS, SWEEP_CUTS, SWEEP_GRADE | 8, 16, 40 | parts per span, cuts | count | no cap; INCIDENCE_CUTS is also the most pieces ByTurn takes, where the pieces reached are read as they are and a reading that does not clear is read again at 8 each (enclosure) |
| geom-brep/src/pcurve_cache/speed.rs HALVING_DEPTH | 20 | halvings of a net part | reached | the parts left are read as they stand; the speed bound is looser, or NoSpeedBound refuses (sure; the bound sizes chord counts in mesh chords.rs) |
| geom-brep/src/pcurve_cache/speed.rs PART_RESTRICTIONS | 512 | net restrictions read | reached | same as HALVING_DEPTH (same) |
| geom-brep/src/pcurve_cache/speed.rs SPIRIC_PIECES, SPIRIC_GRADE | 64, 60 | pieces, graded cuts | count | no cap |
| geom-brep/src/pcurve_cache/spline_incidence.rs CELL_DEPTH | 96 | halvings of a chart cell | refuses | Read::Unsettled, an escalated incidence |
| geom-brep/src/pcurve_cache/spline_incidence.rs CELL_VISITS | 4096 | cells visited | refuses | same as CELL_DEPTH |
| geom-brep/src/pcurve_cache/spline_incidence.rs STEPS | 12 | Gauss-Newton steps to a foot | undecided | hands over to the cell walk, which decides the same incidence; verdict only |
| geom-brep/src/pcurve_cache/trig.rs MAX_WINDING | 64 | turns of a stored winding | refuses | ImageMismatch (sure; near to a format limit) |
| geom-brep/src/pcurve_cache/line_incidence.rs bisect 0..200 | 200 | halvings | reached | returns the middle reached, a place where a residual is read (exits on adjacent floats first unless the root is near 0; negligible) |
| geom-brep/src/curve_face.rs MAX_TURNS_READ | 64 | copies of a window | reached | the whole span is taken as one window, a wider undecided window (sure (on_span)) |
| geom-brep/src/curve_face/carrier_distance.rs RUN_BUDGET | 64 | pieces of a run | undecided | Uncertified(None) or false: curve on face, Span::place_root and departure refuse unless every reading agrees, but curve on curve (run_on_curve, run_joins) takes false as not joined and answers with two meetings or a stretch refusal (sure of the calls; that a run on the curve needs more than 64 pieces is not shown) |
| geom-brep/src/curve_face/store.rs PART_HALVINGS | 40 | halvings towards a surface | reached | takes the farthest point found off the surface, else the span end (its doc says no answer rests on it, only the length of a record; not checked further) |
| geom-brep/src/curve_face/composite/walk.rs PIECE_BUDGET + pieces | 4096 + pieces | pieces of the ring walk | refuses | Unsettled::Exhausted |
| geom-brep/src/curve_face/composite/walk.rs BISECTIONS (:952) | 64 | halvings to a middle that reads on | reached | the end of the span is proposed as the crossing parameter where no middle read on (fairly sure; differs from a later one by at most 2^-64 of the bracket) |
| geom-brep/src/curve_face/composite/walk.rs BISECTIONS (:1225 and window ends) | 64 | halvings | reached | window end or band edge as reached, erring wide (enclosure) (fairly sure; exits on adjacent floats first unless near parameter 0) |
| geom-brep/src/curve_face/composite/walk.rs WIDENINGS | 1100 | doublings of a step | unspendable | doubling crosses the whole f64 range within it; were it spent it refuses Meter or Escalated |
| geom-brep/src/curve_face/composite/walk.rs DOUBLINGS | 20 | start shares, then fixed halvings | reached | an upper bound on an arc (enclosure); no share that crosses gives a Tangency window |
| geom-brep/src/half_angle.rs SPLITS | 9 shares | places a piece may be cut | refuses | touch or Unsettled::Tangency; also the shares composite/walk.rs climbs |
| geom-brep/src/half_angle.rs SUBDIVISION_START | 16 | starting pieces | count | no cap |
| geom-brep/src/half_angle.rs POLE_CANDIDATES | 32 | anchors tried | undecided | the quartic ladder answers nothing and the certified subdivision answers alone; the ladder can only add an escalation (sure; more candidates could turn an answer into a refusal, never into another answer) |
| geom-brep/src/half_angle.rs MAX_DEGREE | 4 | harmonic degree | format | array size |
| geom-brep/src/half_angle.rs bisect PIECE_BUDGET (:1216) | 4096 | pieces of the turn | refuses | Unsettled::Exhausted |
| geom-brep/src/piece.rs HALVINGS | 1100 | halvings of a sign change | unspendable | more than the exponent and mantissa range of f64; adjacent floats end it first (sure for f64; the root is the bracket's end when not) |
| geom-brep/src/quartic.rs cbrt 0..27 | 27 | terms of the cube root product | count | fixed count |
| geom-brep/src/curve_face/cross.rs EACH_SCALARS | 4 | scalars of a bracket read one by one | undecided | Each::Stretch: the reader decides the bracket whole or refuses Unsettled::Reach; verdict on the same candidates (fairly sure; topo face_reading.rs:1145 read, other callers not) |
| geom-brep/src/curve_face/end_root.rs HALVINGS (:438, :461) | 52 | halvings of a window | route | this pivot refuses Window and end_window tries the next pivot, whose window has another far end (sure of the code; in practice the Spread refusal or a clear end comes first) |
| geom-brep/src/curve_face/end_root.rs HALVINGS (:485) | 52 | halvings of the spread | reached | returns the upper end, an upper bound (enclosure) |
| geom-brep/src/curve_face/line_patch.rs CELL_VISITS | 16384 | cells visited | refuses | Unsettled::Exhausted |
| geom-brep/src/curve_face/line_patch.rs CELL_DEPTH (undecided) | 64 | halvings of a cell | refuses | an unread stretch, Unsettled::Floor |
| geom-brep/src/curve_face/line_patch.rs CELL_DEPTH (narrowed) | 64 | halvings of a found region | reached | the region as it stands goes on to closed; its rectangle is what the trim is read on (enclosure) (sure; the band ends it first at about 40) |
| geom-brep/src/curve_face/line_patch.rs CLOSE_DEPTH | 128 | halvings of a found region | reached | the bracket as it stands, from which the crossing's parameter is stored (its doc says the scalar's resolution stops it first; a depth stop is recorded as Closing::Depth) |
| geom-brep/src/curve_face/line_patch.rs ROW_DEPTH | 48 | halvings of a boundary row | undecided | the next of the four rays is tried, then the cell is halved; same truth, but the region found can be another |
| geom-brep/src/curve_face/line_patch.rs CUTS | 4 | ways a region is cut | reached | the region is kept as it is (enclosure), Closing::Unread |
| geom-brep/src/curve_face/spline_face.rs PIECE_BUDGET + blocks | 4096 + blocks | boxes of the walk | refuses | Unsettled::Exhausted |
| geom-brep/src/curve_face/spline_face.rs NARROWINGS | 64 | operator steps on a proved box | reached | the box as it stands, holding the same one solution (enclosure) (the loop ends first when the box stops shrinking; the stored parameter is admitted inside this box, not checked how it is picked) |
| geom-brep/src/curve_face/spline_face.rs GROWTH, FLOOR_REACHES, SECTOR_REACHES | 5, 2, 4 | sizes tried | refuses | no size proved leaves the box to the walk, which ends in Unsettled::Floor or Crease (fairly sure; each is proved again before use. SECTOR_REACHES not followed) |
| geom-brep/src/curve_face/stretch.rs MAX_DOUBLINGS | 64 | doublings of a probe | unspendable | 2^64 probe steps exceed any span held; were it spent, the span's end is probed and the run closed coarser |
| geom-brep/src/curve_pair/span.rs point_walk PIECE_BUDGET (pieces_near) | 4096 | pieces | reached | the whole span as the window (enclosure of an undecided window) |
| geom-brep/src/curve_pair/walk.rs PIECE_BUDGET (near_runs, walked) | 4096 | pieces, piece pairs | refuses | Unsettled::Exhausted, with the meetings found |
| geom-brep/src/curve_pair/pose/window.rs MAX_TURNS | 64 | copies of a window | route | holds_only is false and the pose polishes the root as if no meeting had been found |
| geom-brep/src/curve_pair/pose/window.rs PIECE_BUDGET (:401, :494, :524) | 4096 | pieces of a window | route | same as MAX_TURNS (sure of the code; the walks stop at the band's width, so the budget is spent only on an arc of thousands of zeros) |
| geom-brep/src/curve_pair/polish.rs STEPS | 4 | Gauss-Newton steps | count | fixed steps; the pair reached is the meeting, and it is read after (sure; it stops early only where keep refuses or a step has no bracket, so STEPS picks the value and is part of the construction) |
| geom-brep/src/extent.rs EXTENT_PIECES, ELLIPSE_PIECES, GAP_PIECES, LOCUS_HALVINGS | 16, 16, 16, 6 | samples and pieces | count | no cap |
| geom-brep/src/extent/near_run.rs NEAR_RUN_START_HALVINGS | 2 | starting halvings | count | no cap (sure; the refinement after it is driven by the caller in topo, not read) |
| geom-brep/src/shared_run.rs MOST_COPIES | 64 | turns a box is read at | refuses | copies_within gives None and FaceRun::of_chart fails loud (sure from its doc) |
| geom-brep/src/props/quad/run.rs KERNEL_QUESTION_WORK | 64000000 | weighted cell evaluations | reached | the lane ends LaneEnd::Wall and hands back the narrowest round, a wider enclosure and not a refusal; topo measurements state it as Stop::Wall and met() refuses it (sure; a sign asked on it (rotational.rs :2224) refuses. A midpoint is reported beside the half-width and moves with the round) |
| geom-brep/src/props/quad/run.rs FLOOR_SHARE | 1/1024 | share of the width still removable | reached | LaneStop::Floor, narrowest round (enclosure) (sure; a convergence test more than a cap) |
| geom-brep/src/props/quad/run.rs batch_end left | budget left | work of the next batch | reached | a rank that does not fit is not refined; each face keeps its enclosure |
| geom-brep/src/props/quad/run.rs EDGE_INIT_PIECES, YIELD_BITS | 16, 3 | pieces, bits | count | no cap |
| geom-brep/src/props/quad/rotational.rs MOST_SPAN_PIECES (span_schedule) | 1024 | pieces of a span at round 0 | reached | 1024 pieces are read whether they fit or not (enclosure), and the rounds halve them |
| geom-brep/src/props/quad/rotational.rs MOST_SPAN_PIECES (entry_turn) | 1024 | pieces of a turn's reading | refuses | the turn as read goes to branch_turns, which refuses one too wide (sure from its doc) |
| geom-brep/src/props/quad/rotational.rs PROJECTED_ENTRY_PIECES, W_CYLINDER | 4, 3 | pieces, work weight | count | no cap |
| geom-brep/src/props/quad/trimmed.rs area climb under Run::admits (:3557) | call budget | levels of the area | reached | the area of the level reached is held (enclosure) and a later window goes on |
| geom-brep/src/props/quad/trimmed.rs level_pieces | leading zeros of 8 | doublings of the piece count | unspendable | no finer level where the count overflows usize; the work budget ends it long before |
| geom-brep/src/props/quad/trimmed.rs IMAGE_INIT_PIECES, INNER_INIT_PIECES, CHORD_AREA_CELLS, DENSITY_BANDS | 8, 2, 64, 64 | pieces, cells, bands | count | no cap; CHORD_AREA_CELLS is a ceiling per axis and the area is widened by its pad |
| geom-brep/src/props/quad/cells.rs, area.rs, patch.rs, rational.rs SPAN_INIT_PIECES, HULL_BLOCKS_PER_SPAN, REFINED_PIECES_PER_SPAN, AREA_CELLS_PER_SPAN, PERIMETER_CHORDS_PER_SPAN, W_* | 8, 4, 2, 32, 16, weights | pieces, work weights | count | no cap |
| geom-brep/src/props/spiric.rs, taylor.rs, trig.rs LENGTH_PIECES, ORDER, SERIES_TERMS | 64, 5, 10 | pieces, order, terms | count | no cap; remainders are enclosed |
| geom-brep/src/props/taylor.rs pieces_where most | caller's | pieces | reached | returns most where no count fits; each caller reads an enclosure over them (sure; callers are the schedules and ByTurn above) |
| geom-brep/src/props/curved.rs off_surface_or 0..=8 | 9 | samples | count | picks which refusal is given |
| geom-brep/src/props/curved.rs require_cone_ellipse 0..128 | 128 | pieces | count | no cap |

#### `topo`

| Site | Bound | Unit | When spent | What happens |
|---|---|---|---|---|
| topo/src/boolean/carrier_touch.rs CLUSTER_BUDGET | 8 | clusters of meetings on one walk | refuses | Walk::clusters returns None (Stopped::Unlocalized), off_face answers false and the caller keeps its typed refusal (fairly sure; the caller's refusal door was followed one level) |
| topo/src/boolean/carrier_touch.rs Walk::walk, geom_core::bisect::PIECE_BUDGET | 4096 (defined in geom-core) | pieces | refuses | Exhausted becomes MeetFault::Unsettled(Unsettled::Exhausted): off_face false, or RunOutcome::Held and CrossWhy::Method through face_reading::walk_joined |
| topo/src/boolean/stretch_reading.rs PLACEMENT_TRIES | 8 | pieces of a run placed, longest first | refuses | run_side returns Side::Unplaced, then Toward::Unproved and CrossWhy::Method; every piece of a run lies on one side so a later try gives the same side |
| topo/src/boolean/contact_verify.rs REFINE_HALVINGS | 6 | halvings of the sample step | refuses | TangentVerdict::InBand or NotCertifiable(SagUnreached), raised as BooleanError coincidence / TangencyUnsupported and as census findings; the accepted Touch margin does not depend on the schedule |
| topo/src/boolean/contact_verify.rs signs_both_ways over CERT_SAMPLES | 9 (geom_brep) | stations | count | fixed sample schedule |
| topo/src/boolean/edge_join.rs walk over 1..CERT_SAMPLES | 9 | feet along an arc | count | fixed schedule, each foot seeded from the last; the far parameter is the last foot |
| topo/src/one_record.rs CERT_SAMPLES loop | 9 | stations | count | fixed sample schedule |
| topo/src/rim_wedge.rs RIM_PHASES | CERT_SAMPLES (9) | stations round a rim | count | the edge-wedge fold reads each station; disagreement is RimRouting::Mixed (sure it is a sample count) |
| topo/src/boolean/insert.rs CHOICE_PAIRS | 12 | crossing pairs at one vertex (2^n choices) | refuses | choice_order errs with BooleanError::SharedVertexCrossings (SharedStarts::TooMany) |
| topo/src/boolean/trace.rs TAKEN_HALVINGS | 64, no early exit | halvings of a run's readable prefix | reached | taken_over keeps the longest prefix that read and returns the crossings of a read over it (or to midway to the next crossing), else the whole run's fault; a value used to build (sure of the mechanism; whether bits move is in Suspects) |
| topo/src/pieced_arc.rs MAX_DEPTH | 60 | halvings of a piece | undecided | contact refuses (ArcRefusal::Unsettled); crossings gives None, a graze, and the next ray of the schedule answers; spline_arc short_of_as gives false; verdicts only, the same truth, no built bits |
| topo/src/pieced_arc.rs bisect in contact and :205 in crossings, PIECE_BUDGET | 4096 | pieces | undecided | as MAX_DEPTH: ArcRefusal::Unsettled, or a graze answered by the next ray; verdict only |
| topo/src/spline_arc.rs short_of_as bisect, PIECE_BUDGET | 4096 | pieces | undecided | false, so ruled_region's nappe check is not cleared (conservative) |
| topo/src/containment.rs ArcPieces::walk, point_walk PIECE_BUDGET | 4096 | pieces | undecided | read as not clear, the callers keep the coarser clearance or refuse; verdict only (fairly sure, not every caller of clears_as followed) |
| topo/src/containment.rs conic span walk, PIECE_BUDGET | 4096 | pieces | refuses | PieceWalkRefusal::Exhausted gives ConicHit::Unsettled, then RegionRefusal::RayExhausted |
| topo/src/containment.rs SCHEDULE | 16 | ray directions | refuses | PointInLoopError::RayExhausted, RegionRefusal::RayExhausted or PointInSolidError::RayExhausted, or the kept in-band evidence; every ray says the same side |
| topo/src/splitting/order.rs SCHEDULE as in_plane_frame's menu | 16 | candidate directions, first that passes | count | a fixed ordered menu whose first passing direction is the frame; none passing refuses Indeterminate; a longer menu changes no earlier pick |
| topo/src/chart_region.rs SCHEDULE_2D | 16 | ray directions | refuses | ChartRegionError::RayExhausted |
| topo/src/region.rs TARGET_SHARES | 3 | aim points per edge | refuses | RegionRefusal::RayExhausted; a side only |
| topo/src/chart_region.rs WITNESS_SEGMENT_CAP | 128 | boundary segments | refuses | ChartRegionError::WitnessSegmentCapExceeded; the certified answer is PositiveArea only and no point is stored |
| topo/src/chart_region.rs WITNESS_CELL_CAP | 4096 | cell centres probed | refuses | ChartRegionError::WitnessCellCapExceeded; no point is stored |
| topo/src/chart_region.rs budget = 4*(m + a.len() + b.len()) | input size | walk steps | unspendable | each crossing is used once so the walk ends within m/2 passes; spent is ChartRegionError::Corrupt |
| topo/src/chain_parity.rs PIECE_DEPTH | 52 | halvings of a chain piece | undecided | Side::Near(Stopped(Work or Within)): the ring rule refuses (RingPlacementError::Undecided); spline_region skips the station and tries another, whose stored uv can differ (sure of both routes; see Suspects 1) |
| topo/src/pcurves_rings.rs SHIFTS (= spline_trim COPIES) | 9 | period copies | undecided | RingPlacementError::Copies in the ring rule; in spline_trim (:2401, :2406) Side::Near(Stopped(Work)), so spline_region tries another cell (sure; see Suspects 1) |
| topo/src/pcurves_rings.rs PIECE_VISITS | 1&lt;&lt;14 | chain pieces read (also spline_region Caps::READ.pieces) | undecided | ring rule refuses Undecided; in spline_region Side::Near, the station is skipped and another cell can answer with a different stored uv (sure; see Suspects 1) |
| topo/src/pcurves_rings.rs HALVINGS | 6 | halvings of an arm's window (:814; spline_trim.rs:2305) | undecided | Stopped(NoWindow): refuses for rings, Side::Near in spline_region as above (sure; see Suspects 1) |
| topo/src/pcurves_rings.rs REFERENCE_SAMPLES | 8 | sample points per row | count | chooses a reference point; the shift read is the same at any |
| topo/src/loop_winding.rs ENCLOSURE_PIECES | 16, 128, 1024, 8192 | pieces per edge, rungs | refuses | past the finest rung an in-band winding escalates; a sign only |
| topo/src/loop_winding.rs arena length | half-edge count | cycle steps | unspendable | a closed cycle is no longer than the arena; asserts |
| topo/src/body.rs cap = half_edges.len() | half-edge count | cycle steps | unspendable | a valid cycle closes within the arena; else Walk::Overrun, a validation error |
| topo/src/surface_boundary.rs successor bound argument | arena size | turns about a vertex | unspendable | on a valid body the rotation is finite; else a typed kernel error (fairly sure; the callers' argument was not read) |
| topo/src/spline_region.rs CELL_DEPTH | 48 | quarterings | refuses | the cell stays open, Reading::Unsettled, ContainError::Escalated |
| topo/src/spline_region.rs CELL_VISITS | 1&lt;&lt;13 | cells kept | refuses | Reading::Unsettled(pending), then the containment refusal |
| topo/src/spline_trim.rs CHART_RUNGS | 7 rungs, halvings to 13, tile depth to 6 | ladder rungs | undecided | chart_side errs ChartSideUnread; validate.rs:9587 (check 6) reads only Ok and reports nothing, so the face is exempted; the reported finding can differ, no built bits (sure; see Suspects 3) |
| topo/src/spline_trim.rs AREA_PIECES | 1&lt;&lt;12 | curved pieces | reached | the area keeps its coarser enclosure for this rung and the finer ones; an enclosure, whose sign then may stay unread and exempt the face (sure; see Suspects 3) |
| topo/src/spline_trim.rs TILE_READS | 64 | quarter tile reads | reached | Tiling goes on with the coarser tiles and unresolved() turns false, so a side can be answered past tiles that hide a fold; not an enclosure of the truth (sure of the mechanism; see Suspects 2) |
| topo/src/spline_trim.rs Tiling::of take(COPIES + 3) | 12 | tiles along a closed channel | reached | the tiles past the twelfth are dropped silently and not counted uncovered (sure of the drop, unsure any real trim reaches it; see Suspects 4) |
| topo/src/offset_derive.rs NEWTON_STEPS | 24, no early exit | Newton iterations | count | analytic_root's last iterate is the built corner parameter, gated only by a zero residual at the band, else CornerVerdict::NoRoot (sure; a count by the brief's words, listed in Suspects 5 since it is an unconverged value too) |
| topo/src/offset_derive.rs SAMPLES | 64 | samples of the section | count | nearest_sample picks the sample nearest the old middle, for the sense |
| topo/src/offset_derive.rs bisect literal 64 | 64 | halvings of an f64 bracket | reached | ends sooner when the midpoint meets an end; else the nearer end is the built row parameter; a value used to build (fairly sure; spent only where the root is far smaller than its bracket; see Suspects 6) |
| topo/src/shell.rs half_edge_points 0..=8 | 9 | samples per edge | count | fixed samples for a mean radius and an ordering |
| topo/src/shell.rs CAVITY_MAX_CELL_PAIRS | 65536 | cell pairs | refuses | ShellError::CavityUncertified carrying the engine's refusal |
| topo/src/shell.rs ARC_SPLIT_BUDGET | 1024 | halvings of an arc edge for one line | reached | wide pieces are put into the cover as their ball's cut, a wider enclosure; overlap refuses the wall crossing |
| topo/src/shell.rs while before(split, to) | turns of the arc | half-turn cuts | unspendable | a data loop over a span of a turn at most; no cap of its own |
| topo/src/solid_contain/curved_edges.rs FEET | 8, no early exit | alternate feet | count | the last point bounds the ray's distance from above, a graze-or-clear verdict for one ray |
| topo/src/cell_region.rs NEAR_CUTS | 64 | near-run cuts for one stop | undecided | run_clears false, the set is not free, the cell is Undecided and is split further or refused; verdict only |
| topo/src/cell_region.rs LEADS | 8 | doublings of a path's lead | undecided | path_on_face false, the caller's reading is undecided; verdict only |
| topo/src/clearance.rs DEFAULT_MAX_CELL_DEPTH | 40 | halvings of a cell | refuses | EngineRefusal::Budget with CellBudget::Depth; under a metric bound the walk holds the refusal, reads on, and a verified violation elsewhere outranks it; the floor also chooses where the verifier is offered a pair (sure of the refusal; see Suspects 7) |
| topo/src/clearance.rs Budgets.max_cell_pairs | caller's | cell pairs | refuses | EngineRefusal::Budget with CellBudget::Pairs; the metric question reads on as above (sure; see Suspects 7) |
| topo/src/clearance.rs FINE_SPLITS | 2048 | splits past the depth floor | refuses | the floor's own refusal is kept; injectivity only |
| topo/src/clearance.rs CUSP_DEPTH | 10 | pair splits | refuses | EngineRefusal::Uncertified (second-order arm); injectivity only |
| topo/src/clearance.rs DEFAULT_MAX_MIN_SEP_PAIRS | 512 | cell pairs | reached | min_separation reports a wider [lo, hi]; an enclosure, more pairs narrow it (sure; no caller in non-test code outside topo was found) |
| topo/src/clearance.rs DEFAULT_MAX_BRACKET_PAIRS | 4096 | cell pairs of one bracket | refuses | EngineRefusal::BracketBudget, or Least::Open and the main walk reads the pair (verdict only) |
| topo/src/clearance.rs coincidence loop literal | 32 | Gauss-Newton iterations | reached | the last iterate is offered to the verifier as one more station pair; if verified it is the reported coincidence; a value, not an enclosure (sure; see Suspects 8) |
| topo/src/clearance.rs HALVINGS | 52 | halvings of a row's span | reached | past_line finds no cut and the row keeps its wider extent; an enclosure used by certification only |
| topo/src/clearance.rs SEARCH_ROUNDS | 12 | pattern-search rounds for a support direction | reached | the best certified lower bound of the gap so far; an enclosure, then split or refused |
| topo/src/clearance/part_distance.rs nearest_in, settle steps literal | 3 | Gauss-Newton steps, ends early when still | reached | a chart place whose own distance is an upper bound; can change the length a Sliver refusal reports, not its truth |
| topo/src/clearance/part_distance.rs StopsBy::pieces | 2048 (PartDistance), FEET_PIECES 256 (NearRuns) | pieces of a part | undecided | feet_by gives None: the next StopsBy, then the cell reading; verdict Clear or a refusal, no built bits |
| topo/src/clearance/part_distance.rs FIRST_LOOK 16, LOOKS 8, will_fit doublings to left/2 | 16, 8 | pieces, stretches | undecided | an early None of the same budget; the cells then read the part; verdict only |
| topo/src/clearance/part_distance.rs RUN_STATIONS | 8 | stations of a run placed | undecided | side_of_run None, the cells read the part; any station says the same side |
| topo/src/clearance/part_distance.rs WITNESS_CELLS | 4096 | cells read | refuses | Whole::Spent, EngineRefusal::Budget with CellBudget::WitnessCells |
| topo/src/clearance/part_distance.rs RUN_CUTS / 4 (also :1250) | 1024 | near-run cuts | undecided | the run stops with the bound it has; by_feet or the cells go on; verdict only |
| topo/src/clearance/part_distance.rs CLOSER_CUTS | 64 | near-run cuts past the band | reached | trim_low is a lower bound that more cuts raise; an enclosure |
| topo/src/injective/near_run.rs RUN_CUTS | 4096 | cuts of a part's reading | refuses | Read::Undecided(RunStop::Cuts), EngineRefusal::BracketBudget naming the part |
| topo/src/clearance/part_distance.rs STALL_CUTS | 256 | idle cuts in a row | refuses | Read::AtBand, EngineRefusal::BandGap; a larger count can turn it into Clear, InBand or the cut budget's refusal |
| topo/src/clearance/part_distance.rs TRIM_STEPS | 80 | steps back to the trim | reached | run_off goes on from the last place; a guess that head_to certifies; the head reading is marked dead code outside tests (sure that it is unwired) |
| topo/src/clearance/part_distance.rs LEAVE_STEPS | 80 | steps closing on a leave | undecided | None and course uses other places, all certified after; unwired outside tests |
| topo/src/clearance/part_distance.rs FOOT_STEPS | 8 | Gauss-Newton steps to a foot | reached | a place, certified by its readers; foot_near and nearest_foot are unwired outside tests, chart_place's one caller is part_distance.rs:2414, in the same unwired head reading |
| topo/src/clearance/part_distance.rs FOOT_PIECES | 512 | pieces of a spline walk | undecided | the walk stops, walked.ok() drops what was found and nearest_foot gives None (its doc says the nearest so far); unwired outside tests |
| topo/src/injective.rs PIECES | 64 | equal pieces of a curve's span | count | a cut that searches and certificates start from; lens_runs reads whole pieces only; certification only |
| topo/src/injective.rs turn_ladder literal | 16 | whole turns | refuses | None, the cell is not read and is split or refused |
| topo/src/injective.rs LAPS_READ | 4 | laps | refuses | CarrierLaps::parts None, the enclosure is not read (edge_piece keeps the piece) |
| topo/src/injective.rs Presented::place literal (Trig::place :11367 alike) | 64 | halvings of a side's parameter | reached | the midpoint is kept only if its image is the vertex at the band, else None; used in a certificate, no built bits |
| topo/src/injective.rs CHAIN_HALVINGS | 24 | halvings of a row's piece | undecided | SphereChain::winding None, places_off cannot place the station; the cell is split or refused; verdict only |
| topo/src/injective.rs CHAIN_VISITS | 1&lt;&lt;13 | links read | undecided | as CHAIN_HALVINGS |
| topo/src/injective.rs take(2) on copies | 2 | copies found | unspendable | takes two only to tell one from more than one, which is Unpresented::Local |
| topo/src/injective.rs copies -2..=2 | 5 | whole turns | count | fixed window of turns over a rectangle less than a turn wide |
| topo/src/injective.rs WITHIN | 1&lt;&lt;12 | pieces of a wall | undecided | the wall is not told within, that presentation is refused and the pair is split or refused; verdict only |
| topo/src/injective.rs NARROW | 48 | halvings of a run's end (halved :21117) | reached | wider parameters for the run read; an enclosure used by certification |
| topo/src/injective.rs LEAVES | 24 | halvings of a piece (:18769, :19602) | undecided | copy_misses false or Walked::Unread, the presentation is refused and the cell split; verdict only |
| topo/src/injective.rs LEANS | 2 values | quadrant leans, narrowest first | count | a menu: the first lean that reads makes the presentation; none is Unpresented::Local; certification only |
| topo/src/injective.rs REACH | 8 | slices | count | hull of eight enclosures |
| topo/src/injective.rs STRIPS | 16 | strips | count | fixed strips of a run |
| topo/src/injective.rs END_READINGS | 1024 | pieces read for one end | reached | met_from answers the near side of the first unread piece, a wider interval; it can only withhold a crossing, and the pair is split (sure; its effect on which crossing is reported is in Suspects 7) |
| topo/src/injective.rs edge_piece DEPTH | 20 | halvings of a hull's end | reached | a wider hull of parameters; an enclosure used by certification |
| topo/src/cover.rs PIECES | 16 | equal pieces of a step | count | sums and hulls over the pieces |
| topo/src/census.rs MINTING_PASSES | 3 | census passes that may mint records | refuses | a touch found later stays in RecordedAtRest.findings, and a body with findings is not certified; a larger cap would record it (fairly sure; callers of record_at_rest were not followed) |
| topo/src/props/settle.rs Budget::KERNEL (geom_brep KERNEL_QUESTION_WORK) | 64000000 | weighted cell evaluations past the reading | refuses | walk_set ends Walked::Exhausted: MassPropsError::Undecided or RoleWalkRefusal::Unread, VolumeSignUnresolved in the gate; signs only |
| topo/src/props/settle.rs Budget::readings | caller's multiple | the same unit | reached | under Settle::Resolution the properties at the last round are returned with Stop::Wall, an enclosure whose centre value moves with more work; a deciding predicate refuses MassPropsError::Undecided |
| topo/src/props.rs undetermined literal | 2 | rescalings of a suggested ε | reached | the refusal MassPropsError::Undetermined carries no suggested ε; a refusal either way |
| topo/src/star/walk.rs QUARTERS, HALF (:375) | 3, 1 | cuts of an apex corner | count | fixed fractions of a window |

#### `profile`, `sweep`, `mesh`, `editor-core`

| Site | Bound | Unit | When spent | What happens |
|---|---|---|---|---|
| profile/src/validate.rs N_RAYS (point_in_loop) | 16 | rays cast | refuses | every ray grazed gives ProfileError::RayCastingExhausted (sure; any ray that does not graze gives the same parity) |
| profile/src/validate.rs nesting depth >= 2 | 2 | loop nesting levels | format | refuses NestingTooDeep, the profile model holds outers and holes only |
| profile/src/lift.rs repair_same_carrier 0..=program.len() | len+1 | substitutions | unspendable | would return Ok(program) as it stood, but each accepted substitution must move the refusal strictly later (fairly sure; the range is taken before the program grows by one per substitution, so the proof is the strict progress and not the length) |
| profile/src/structure.rs CIRCLE_PIECES, RECTANGLE_PIECES | 2, 4 | segments | count | the pieces a circle or a rectangle is written in |
| sweep/src/blend/build.rs HALVINGS (bound_that_holds) | 3 | halvings of a trial size | reached | the original refusal is returned, its Search field naming the largest size that built; trial bodies are dropped (sure that nothing is built from it; the value is REPORTED. See Suspects) |
| sweep/src/blend/build.rs STEPS_DOWN (bound_that_holds) | 5 fixed sizes 1.0 .85 .7 .5 .25 | trial builds | reached | none builds: the original refusal states no size that holds; the first that builds starts the halvings (sure; a longer list can put a number where there was none) |
| sweep/src/blend/build.rs MOST_TRIES | 8 = 5+HALVINGS | trials | unspendable | a sum of the two rows above, it ends no loop itself |
| sweep/src/blend/reach.rs CELL_BUDGET (Least::read, by face_bound and face_bound_in_sheet) | 4096 | cells | undecided | folds the reach's own bound over the cells left, a lower bound; metered then asks the other path (sheet or space), and past both the refusal is BlendError::FaceClearance bounded:true or Escalated (sure both paths are rigorous lower bounds, so only a verdict (same truth) moves and the bits built do not; the refusal's margin and variant can move) |
| sweep/src/blend/reach.rs CELL_BUDGET (inside_bound) | 4096 | cells | undecided | returns None, the next exact reach then prism_inside is asked, else FaceClearance (sure; an inside certificate only gates the plan (consume::plan stores faces and rings, no depth), so same bits) |
| sweep/src/blend/reach.rs EDGE_PIECES (curve_in_core, deciding loop) | 1024 | pieces of an edge | refuses | None: the face is not certified inside, FaceClearance follows |
| sweep/src/blend/reach.rs EDGE_PIECES (curve_in_core, tightening loop) | 1024 | pieces of an edge | reached | returns the depth reached (enclosure (valid lower bound), used as the WhollyInside margin only) |
| sweep/src/blend/reach.rs EDGE_SAMPLES (boundary_reading; also end_face.rs, surgery.rs strip_witnesses) | 9 | places per edge | count | witnesses that tell a crossing from an unclear face (fairly sure; more places can only turn the bound refusal into the crossing refusal) |
| sweep/src/blend/surgery.rs MISSED_LAYERS (StripLevel::missed) | 8 | layers | reached | returns the lower bound of the distance over the layers read (enclosure; goes to a clearance margin only (RingClearance or clear)) |
| sweep/src/blend/battery.rs CHAIN_SAMPLES (= geom_brep::CERT_SAMPLES; also contact.rs loop_turn) | CERT_SAMPLES | samples per edge | count | the samples the battery's levers and headrooms are read at (sure it is a count; whether a sampled headroom misses a minimum is a soundness question I did not judge) |
| sweep/src/skin.rs sub_arc_count, MAX_SUB_ARC | (pi/2)(1+1/16) per piece | arc pieces | count | the pieces an arc section is cut into; a straddling bracket refuses ArcSweepUndecided |
| mesh/src/correction.rs MAX_CORRECTION_ROUNDS (Pass::round, read by TrimmedFace::attempt) | 6 | correction rounds per face | route | the attempt refuses CertificateExceeded, which tessellate_impl CATCHES and reads the whole body again with every over-delta face one chord finer (sure of the route from the code. See Suspects) |
| mesh/src/tessellate.rs tessellate_impl, one second reading | 2 | readings of a body | refuses | a face over delta on the second reading returns CertificateExceeded |
| mesh/src/trimmed.rs MAX_FOLD_ROUNDS | 32 | fold rebuilds per face | refuses | TessellateError::FoldedTriangle (sure; the second reading does not catch it) |
| mesh/src/trimmed.rs attempt loop 0..=fold budget + correction budget | 38 | attempts | unspendable | unreachable! after it (each rebuild raises one of the two counts and each count refuses at its own budget) |
| mesh/src/trimmed.rs READS (Creases::crossings) | 8 | reads per piece | count | the places a crease crossing is looked for (fairly sure; a missed double crossing is refused later by straddled) |
| mesh/src/trimmed.rs crease crossing bisection loop | none | halvings | unspendable | ends when the f64 midpoint is not strictly between its ends |
| mesh/src/lens.rs MAX_LENS_ROUNDS (cut) | 16 | rounds | refuses | TessellateError::ChordLensUncut |
| mesh/src/division.rs MAX_LENS_ROUNDS (lay) | 17 passes | rounds | refuses | TessellateError::ChordLensUncut |
| mesh/src/lens.rs sagitta 1..32 | 31 | samples per chord | count | the greatest sampled sagitta, an under-estimate (sure it is a count; it decides whether a chord is cut) |
| mesh/src/schedule.rs MAX_PIECE_ASKS (partition, by chords.rs tighten) | 4096 | pieces asked per edge | reached | break: every piece left uncut stands at its own valid but coarser count, and the chords are laid from it (sure; a value used to BUILD. See Suspects) |
| mesh/src/sizing.rs MAX_COUNT (capped_count, ceil_count) | 2^24 | chords or cells | refuses | TessellateError::ResolutionOverflow; also ends the count-raising loops of trimmed.rs repeat_columns and division.rs settle |
| mesh/src/sizing.rs MAX_ANGULAR_TURNS, PIECES_PER_TURN, SPHERE_CELL_ASPECT; nurbs_cert.rs ASPECT_CAP | 9/64, 8, sqrt 2, 16 | turn, pieces, ratio | count | clamps on the step or cell shape the mesh is made with (sure; they pick the mesh and are no caps on work) |
| mesh/src/chords.rs chord floors (2 chords, ceil(3/k)) | 2, 3/k | chords | count | the least chords an edge is made with |
| mesh/src/chords.rs 3*degree > QUOTIENT_MAX_DEGREE | geom-core's constant | degree | format | TessellateError::UnsupportedCurve |
| mesh/src/planar.rs flip_boundary_slivers 0..triangles.len() | triangle count | flips | unspendable | leftovers would be refused by the join (UnresolvedWinding) (each flip removes at least one unresolved triangle; fairly sure) |
| mesh/src/planar.rs wedge walk 0..valence | valence | steps round a vertex | unspendable | None becomes PinchWedge (a full turn is at most the valence) |
| mesh/src/division.rs declined points loop | none | passes | unspendable | declined points only return, and there are finitely many |
| mesh/src/division.rs -2..=2 | 5 | period copies | count | the turns a point is looked for in (sure it is a fixed list; not checked that two turns always suffice) |
| mesh/src/bounds/solid.rs take(2*live+1), ray_bound = 8*live+2*arms+5 | computed | points, rays | unspendable | unreachable! (the code counts the degenerate points and rays, fewer than the bound; I followed the argument and did not re-prove it) |
| editor-core/src/drive.rs DEFAULT_MAX_DEPTH (bisect) | 24 | halvings of a leaf | refuses | the leaf is refused, RefusalReason::Budget Depth (Resolution at the f64 grid) (sure per leaf; the verdict keeps its certified leaves with the refused mass beside them, which stackup and clearance fold. See Suspects) |
| editor-core/src/drive.rs DEFAULT_MAX_LEAVES | 65536 | leaves | refuses | the rest of the frontier is refused, RefusalReason::Budget Leaves (as above) |
| editor-core/src/drive.rs DEFAULT_SYM_MAX_TERMS, DEFAULT_SYM_MAX_DEGREE | 4096, 128 | terms, degree of a form | undecided | the form freezes and the sign falls to the numeric Interval channel, else the leaf bisects or refuses (same-truth sign; stackup's doc says brackets are the same bits at any dials, but which leaves certify moves. Freezing itself is geom-core's) |
| editor-core/src/drive.rs DEFAULT_SYM_RETRY (SymRetry::kept_atom) | 2 extra attempts | attempts | undecided | as the row above (asked only where the first attempt declined, so it only adds decisions) |
| editor-core/src/coincide/replay.rs BUDGET | 512 terms, degree 128 | form size | refuses | Unreplayed::Numeric with Recourse::Budget: the coincidence stays unproved and is reported (sure; the session is deferred, so its branches are the f64 build's) |
| editor-core/src/range.rs STALL_LEVELS | 4 | halvings past the last move; also scouting depth | reached | that end stops, Unproven::Stalled (the proven range is an enclosure that only grows; see Suspects for the reported difference) |
| editor-core/src/range.rs RangeBudget::max_replays | caller's | replays | reached | search finishes, Unproven::Unfinished (same kind as STALL_LEVELS) |
| editor-core/src/range.rs RangeBudget::max_depth (for_seed computes it from side and epsilon) | about log2(16*side/eps) | halvings | reached | that interval becomes Ground::Floor, reported Unproven::Floor Budget Depth (same kind as STALL_LEVELS) |
| editor-core/src/clearance.rs DEFAULT_MAX_CELL_PAIRS (also eval/wire.rs, clearance assertions) | 65536 | cell pairs | refuses | CellBudget::Pairs, a refused clearance verdict (sweep is topo's, not read here; in clearance_over a definite violation in another leaf outranks the refusal) |
| editor-core/src/clearance.rs DEFAULT_MAX_CELL_DEPTH (defined in topo/src/clearance.rs) | 40 | halvings of a cell | refuses | CellBudget depth refusal (as above) |
| editor-core/src/eval/mod.rs DEFAULT_MEMBER_BUDGET (Admission::admit) | 65536 | listing steps | refuses | EvalOutcome::Exhausted at the first node past it, and Stopped::Exhausted, BindingViolation::Exhausted, McRefusal::Stopped, Unreplayed::Exhausted at the callers (sure; charged before anything is built, the nodes before it are built whole) |
| editor-core/src/eval/parts.rs MAX_DEPTH (Entered::enter) | 1024 | reference chain | format | PartFault::DepthExceeded (sure; cycles are named before it) |
| editor-core/src/eval/parts.rs a part build's member_budget = its charge | computed | listing steps | unspendable | unreachable! (admission charged the part's own steps and more) |
| editor-core/src/edit.rs DEFINITION_NODE_BOUND (doc.rs expansion_nodes saturates one past it) | 4096 | expression nodes | format | EditError::DefinitionTooLarge, and the same fault at load (sure; the node count in the refusal's sentence saturates at 4097) |
| editor-core/src/expr.rs MAX_NESTING | 128 | expression levels | format | DimensionError::NestedTooDeep |
| editor-core/src/meta/mod.rs MAX_NESTING, MAX_PRODUCER_NESTING | 128, 512 | metadata levels | format | MetaError::NestedTooDeep |
| editor-core/src/persist/nesting.rs EXPR_BODY_NESTING, META_BODY_NESTING, BODY_NESTING (from ENVELOPE 6, LEVELS_PER_NESTING 2) | computed | JSON levels | format | the load door refuses a deeper body |
| editor-core/src/persist/jsontext.rs BODY_NESTING (pretty) | computed | JSON levels | route | deeper containers are written compact and not indented (same value, but the saved file's whitespace differs; a layout choice, no cap on a search) |
| editor-core/src/names/nest.rs NATIVE_LEVELS | 64 | recursion levels | route | Eq, Ord and Hash go on from a heap stack (its doc says same answer and same hash sequence on both; I read the doc and not every walk) |
| editor-core/src/ratio.rs RATIO_BOUND | 2^53 | numerator, denominator | format | from_decimal returns its out-of-range error, of_parts None; also ends the scale loops |
| editor-core/src/repetition.rs MemberCountFault::ADMITS | 0..=u32::MAX | members of an index | format | MemberCountFault::OutOfRange |
| editor-core/src/analysis.rs quantile_z, std_normal_quantile, sample_offset bisections | none | halvings | unspendable | loop ends when the midpoint is not strictly between its ends |
| editor-core/src/analysis.rs Z_BRACKET | 16 sigma | bracket | unspendable | a draw past it would saturate at 16 sigma (quantile_z always holds inside it (mass rounds to 1 by 8.3 sigma); std_normal_quantile's u = 0 bisects to the bracket's low end, so there the constant is the drawn value) |
| editor-core/src/mc.rs DEFAULT_SAMPLES (McConfig::samples) | 512 | samples | count | the estimate is made from them; zero refuses McRefusal::NoSamples (sure; caller's dial, recorded in the report with its seed) |
| editor-core/src/trace.rs trace_marks rays | caller's | rays | count | the marks drawn, with a count of the refused ones |
