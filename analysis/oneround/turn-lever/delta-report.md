# Delta read of PR 7262 (`oneround/turn-lever`), the fix pass T1 to T19, reviewer r1

Read on the frozen head `276693b32316e8ad58d3eae5cab6223bd9f513e9`, against its
merge base with main, `f8553c3ebf`. The brief is
`analysis/oneround/turn-lever-review/delta-brief.md` at `75d8afb180`. My first
report is `review-report.md` beside this file. `CAD_FUZZ_SEED=0x2` on both
sides of every head-against-base run below.

## Verdict

**APPROVE-WITH-FIXES.** No MAJOR, four MINOR, eight NOTE.

**No valid body is newly refused that I could find or build (E2), and my own
re-take finds no reading newly refused (E3).**

- **E3, re-taken.** geom-brep, topo and sweep, `ci` profile, ε = 1e-9, both
  sides: 10,174 tests common to head and merge base, none changes outcome, all
  pass. Over the 8,669 of them that decide anything, every decision the unit
  touches has the same Positive and Negative count in every test but one
  account (the turn, +4 and +4 in one test, inside a cover read). No straddle
  row and no escalation of those decisions is logged in any common test.
- **E2.** The most promising pose I could think of, a plane facet on a
  cylinder's flat cap, is not built by the merge base: its boolean refuses the
  cut or returns the cylinder uncut. Detail under N1.

Every T is carried out on the tree as the body says, with the exceptions in
the findings. All twelve MINORs of my first report are closed or scheduled.

The MINORs:

- **D1.** The plane-cover panic is reachable from an input: at ε = 1e-12 a
  brick 1e6 from the origin panics the reader through a public function.
  Inside the session box it holds with about a hundred-fold margin.
- **D2.** `Acts` is a declaration nothing ties to the caller's code: four of
  the eight decisions through the door can declare a Zero one action with a
  Positive, against their own `match`, and nothing in geom-brep's or topo's
  `ci` set goes red.
- **D3.** The fix minted the defect its own row describes: two new rows
  (`reach_fold_binds`, `cover_holds_point`) log undecided readings that
  decide nothing, as `reach_inversion` did.
- **D4.** The door is narrowed and three public routes around it remain.

## What I executed, and what I only read

Executed, each count judged against the merge base `f8553c3ebf` unless said.

- **Builds.** `ci` profile of geom-brep, topo and sweep on the head (my
  branch: the frozen head merged in, plus my probe files) and on the merge
  base; editor-core on both for `sym11`; a pristine worktree of the frozen
  head for mutants and another for the gates.
- **E3.** The decision tally of my first review (`review-r1/tally_patch.py`,
  applied to both trees, not committed in source), geom-brep, topo and sweep,
  `ci` profile, 1e-9, seed `0x2`. Head 10,201 of 10,201 pass (10,191 and my
  ten probes); merge base 10,174 of 10,174 (10,166 and eight probes).
- **E9.** The two unattributed names and topo's roster on both sides; topo's
  roster past its first panic on both sides (`review-r1/roster_past.sh`);
  `sym11`'s replays on both sides (my trace test).
- **E1, E2, E4, E5.** Probes in
  `crates/sweep/tests/review_turn_lever_r1_probes.rs` (both trees) and
  `review_turn_lever_r1_shim.rs` (head): the facet, the strip, the cusp body,
  the fold's cap and `Acts` at the door, the far brick at three ε, the far
  filleted block through `transform_rigid` and `validate_geometric`, the
  timings.
- **Mutants.** The committed `mutants.py`: all 28 anchors checked against the
  frozen head; sixteen of them re-planted
  (`review-r1/delta-committed-mutants-result.txt`). Three of my own (`review-r1/delta-mut.py`).
- **Lint steps** on a pristine checkout of the frozen head: `work.py lint`,
  ruff 0.16.1, `run-gates.sh` with `GATE_BASE=f8553c3ebf`,
  `payload-rung-sweep --check`, the change filter. All green; the filter
  gives tier `all`.

Only read: the rulings, the rewritten body, `reach.rs` and `wedge_reach.rs`
end to end (non-test), `cover.rs`'s changed arms, the rows constants and
their callers, the amended rows, the analysis README,
`acceptance-merged.md`.

**Not run.** clippy, rustfmt and the doc gate; any 1e-6 or 1e-12 pass of the
suites (1e-12 only for two probes); editor-core beyond the `sym11` trace;
step-import, mesh, python, the viewer; the hosted run's logs, which I did
not open.

**Helpers.** None. **The other reviewer.** I fetched and read nothing of any
other `oneround/turn-lever-review*` branch. **One accident**: I compiled a
probe while the merge base's pass was building and the box ran out of
memory; my compile was the one killed, and I re-ran it alone.

## Findings

### MAJOR

None.

### MINOR

**D1. The plane-cover panic is reachable from an input (T7 as re-ruled, E4).**
DEMONSTRATED, `sure` of the panic, `likely` that the session box is the only
thing between it and a public door.

`wedge_reach::held` (`crates/topo/src/wedge_reach.rs:334`) panics where a
plane face's cover does not hold a stored vertex, on the ground that it holds
them "by its construction". It holds them to rounding. `holds_points` asks
whether the cover's nearest distance from the vertex is definitely past the
band, and that distance is computed in floating point from the vertex's own
coordinates.

`a_far_bricks_plane_covers_hold_their_vertices_r1`: a brick 0.3 × 0.7 × 1.1
at an offset from the origin, every edge's bound from above read through
`topo::edge_wedge_reach(..).bounds().above(band)`, both public.

| ε | offset 1e4 and under | 1e5 | 1e6 and over |
|---|---|---|---|
| 1e-6 | 96 held | 96 held | 96 held (to 1e8) |
| 1e-9 | 96 held | 96 held | 48 undecided at 1e8 |
| 1e-12 | 96 held | 48 undecided | **panic** |

The panic's text names the face and says the cover "does not hold a stored
vertex of the face". The brick is an input, and nothing of the kernel's is
wrong.

What stands between this and a door: the session box. It is about ±1,000
(`a_far_filleted_block_validates_r1`: `validate_geometric` answers
`OutsideSessionBox` from offset 1e3 at every ε, with no panic). At 1e-12 the
rounding reaches the band near 1e5 and the panic threshold near 1e6, so a
body inside the box is about a hundred-fold clear. But the reader is a public
function that asks no box, and a mid-construction door reads a reach before
the at-rest gate asks one. The contract the re-ruling cites is that an input
never panics. A miss by rounding is the "undecided is kept as held" case with
a larger number, and is not the cover's bug.

**D2. `Acts` is a declaration nothing ties to the caller's code (T3, E1).**
DEMONSTRATED (mutant `d1_other_rows_zero_as_positive`), `sure`.

What holds, by execution: at the door a Zero over a Positive is a straddle
under `EverySign`, served under `ZeroAs(Positive)`; a Zero over a Negative is
a straddle under `ZeroAs(Positive)` and served under `ZeroAs(Negative)`
(`a_folds_arm_bounds_a_reach_with_no_cover_r1`). The two gates that declare
`ZeroAs(Sign::Positive)` (`join.rs:1254`, `reduce.rs:4691`) both end
`== Sign::Negative`, so the declaration is true of each. No other caller has
one action for two signs: the rider wall's bend treats Zero and Positive
alike only on a curved floor, where both refuse.

What does not hold: the rows constant and the `match` that acts on the sign
are two places, and only the two gates' rows have a test that reads the
declaration through the caller. Mutant
`d1_other_rows_zero_as_positive` re-declares six rows as
`ZeroAs(Sign::Positive)` at once: the second order, the tube margin,
entering material, the rider wall's side, its bend, and the singular turn.
Each acts differently on a Zero and a Positive. Run against geom-brep and
topo, `ci` profile (sweep not run):

- two are caught, each by its own row:
  `reach::tests::entering_material_at_a_reach_is_decided_at_both_bounds` and
  `turn_reach_rows::a_turn_on_the_mark_straddles_where_the_bound_from_above_reads_off_it`;
- four are not: `TANGENT_SECOND_ORDER_ROWS`, `TANGENT_TUBE_MARGIN_ROWS`,
  `RIDER_WALL_SIDE_ROWS`, `RIDER_WALL_BEND_ACROSS_ROWS`.

The other direction is held: the wedge's rows declared `ZeroAs(Positive)`
fail the straddle row and a door row (`d2`), and the two gates declared
`ZeroAs(Negative)` fail both gate rows (`d3`). So the answer to "can a caller
declare an `Acts` its own code contradicts with nothing going red" is yes,
for four of the eight decisions through the door. For those four a straddle
would then be served as a Zero.

**D3. Two new rows log undecided readings that decide nothing (T2, T7).**
DEMONSTRATED, `sure`. The fix mints the defect it closes.

The row `the-reach-inversion-check-logs-escalations-that-decide-nothing` was
filed against `checked_above`; the body lists it as "earlier; its check is
gone". Its two successors do the same thing:

- `ReachBounds::above` decides `reach_fold_binds` through `decide_reported`
  (`crates/geom-brep/src/reach.rs`). Anything but a Positive reads the cover.
- `cover::holds_points` decides `cover_holds_point` through `decide_reported`
  (`crates/topo/src/cover.rs:1413`). Anything but a Positive is "held".

An undecided reading of either changes nothing and lands in the escalation
log. In my tally: 8 logged escalations of `reach_fold_binds` and 4 of
`cover_holds_point`, all in
`smooth_arm_rows::a_refused_pairing_ends_as_the_pairing_decision`. The body
gives the same counts and reads them as harmless. They are, to the verdict.
The row's point was the log: a refusal's recourse picks a culprit among the
escalations, and these are escalations of checks that refused nothing. The
row should stay open and name the two.

Their volume is also new: 293,285 `reach_fold_binds` and 157,098
`cover_holds_point` readings over the 8,669 tests, against 288,702 Zeros
asked again. Total decisions rise 156,972,870 → 157,722,820 (+0.48%).

**D4. The door is narrowed, and three public routes around it remain (T5,
T6, E6).** BY-INSPECTION, `sure`. No production caller uses any of them.

- `topo::wedge_reach::EdgeReach::below()` is `pub`
  (`crates/topo/src/wedge_reach.rs:414`). The body says "outside geom-brep a
  `ReachBounds` can only be handed to the door, a gate, or a geom-brep
  reader". True of `ReachBounds`; the same number is public one type up. Its
  callers today are tests.
- `geom_brep::gate_at_reach(reach, decide)` is `pub` and hands the bound from
  below to any closure. Nothing makes the closure a gate: it can return the
  lever, or decide a reading whose Zero it acts on. This is where a
  non-monotone margin, or any margin, can still be levered at a reach.
- `geom_brep::decide_past_a_zero` is `pub` and takes a `lower: Decided` the
  caller says it decided at the bound from below. A `debug_assert` checks it
  is a Zero; nothing checks it is this reading's.

`Levered` itself is closed: `first` and `second` are its only constructors,
so the door proper takes no other shape.

### NOTE

**N1. E2: I built no valid body the head newly refuses.** DEMONSTRATED for
the pose tried, `unsure` beyond it.

The pose (`a_facet_on_a_cap_r1`): a bored cylinder of radius 1 with a flat
top, less a box whose floor passes through a chord of the top's rim, turned θ
down. That leaves a plane facet meeting the top along the chord. The chord's
two ends are the only vertices of either face, so the points' reach is half
the chord; the top's cover reaches about 2; two planes, so no arm folds. With
a chord of 0.1 and θ = 1e-8 the reading is 5e-10 at the points and 2.0e-8 at
the cover: the straddle.

| Chord, θ | Reading at points / at cover | Merge base | Head |
|---|---|---|---|
| 0.1, 5e-9 | 2.5e-10 / 1.0e-8 | refuses (`bool_vertex_face_side`, in band) | the same |
| 0.1, 1e-8 | 5.0e-10 / 2.0e-8 | refuses (`curve_face_pose_plane_parallel`, in band) | the same |
| 0.1, 1.5e-8 and 3e-8 | 7.5e-10 / 3.0e-8 and up | builds the cylinder **uncut**, 4 faces | the same |
| 0.02, 1e-8 to 9e-8 | 1e-10 / 2e-8 and up | refuses once, then uncut | the same |

The facet is a lune a chord²/8 wide, so it stands at most chord²·θ/8 off the
top: 1.25e-11 where the reading straddles. In band at the points means the
facet is within the band of the top, and the boolean drops it. That is the
author's argument for the D-flat, met again on a pose with no curvature arm.
Through the Euler operators the pose can be written down, as the author's row
does; I did not find a public builder that makes it and a merge base that
serves it.

**N2. The strip is served alike** (first report's N1). `Crease` at margin
2.5005e-8 on head and merge base, lever 50.0099990002 on both, where no point
stands 5e-10 off. Row
`a-definite-sign-over-a-face-is-levered-past-its-displacement-arm`. Nothing
the unit newly serves is false by PR 7948's text: it serves no new definite
sign, and its Zeros are served only where the cover's lever reads Zero too.

**N3. T14's question on tier `all` is half answered.** The `.patch` files
are gone and the README says why. The change filter still gives `TIER=all`
for this diff, now on `analysis/oneround/turn-lever/mutants.py`. Whether
that is wanted is not said.

**N4. "An undecided read is kept as held" is the unsafe direction, by at
most the band.** BY-INSPECTION, `likely`. Kept, a cover may be short of a
vertex by up to Kε, so the bound from above may be short by that, and a Zero
is served that a longer lever might straddle. The reading moves by the
coefficient times Kε, inside the band for a first-order reading. A missing
bound, the other choice, refuses. Every reader of a missing bound does the
safe thing: `EdgeReach::above`, `Farther` and the minted cover's sphere arm
return `None`, and the door refuses the Zero unless a fold's arm bounds it.
`Nearer` takes the one bound it has, which bounds a minimum.

**N5. `fold_put_back` is equivalent, to the band.** `likely`. It maxes the
points' reach into the cover's. Each cover holds its points to within the
band (N4), so the max changes the bound by at most that. It survives here
too. The sentence it would pin, "nothing folded in", is therefore held by no
test, and I do not think one can hold it.

**N6. E7: the fallback inside a lifted cover is sound.** BY-INSPECTION,
`likely`. `sphere_window` returning no window leaves the sphere's whole
cover, which holds any face on that sphere. What is swallowed is a refusal to
narrow a cover, not a decision about the body; a looser cover can only turn a
Zero into a straddle. On the cusp body the head now decides no singular turn
in the revolve door (518 verdicts against the merge base's 504: seven Zeros
asked again and seven `reach_fold_binds`), as the body says.

**N7. E10.** The two docs no longer contradict each other.
`validate::decide_at_lever`'s doc (`crates/topo/src/validate.rs:559-568`) now
limits "never read from one end alone" to a lever whose two ends are known
and points a reach at the other door. `reach.rs`'s module doc says the two
serve the same verdicts for a reading of its shape. The body's account of the
pair is true of this head.

**N8. The cost on the eight-fillet block is +9.5%, not noise.**
DEMONSTRATED, `likely` (two alternated runs, one box). Figures under E5. The
body attributes what is left to "the Zero decided a second time at the cap,
and 88 `cover_holds_point` readings". I did not separate the two.

## The T items

| T | Carried out as the body says | Fresh instance | Open from my first report |
|---|---|---|---|
| T1 minted cover convex | Yes: `arcs.hull(held).convex()`, the apex for a cone. Mutants `r1_minted_cover_a_union` and `r1_minted_cover_first_arc_only` both fail `a_minted_plane_faces_cover_holds_its_interior`; `r1_cone_cover_without_apex` fails `a_minted_cone_faces_cover_holds_its_apex`. On a sphere or torus the surface's cover is dropped where it does not hold the points, which leaves the turn no bound from above and refuses its Zero | No | M12 closed |
| T2 the fold's cap | Yes: cap with no cover is the bound (probe: `below_only(5).folded(1)` reads 1, `.folded(50)` reads 50); binding fold reads no cover (mutant killed) | D3 | M4 closed |
| T3 `Acts` | Yes | D2 | M5 closed |
| T4 `enters_material` through the door | Yes: `enters_material_at_reach`, rows `ENTERS_MATERIAL_ROWS` | No | M6 closed |
| T5 the sweep, `below()` narrowed | Yes; the list now has the readers I named | D4 | S11, S13 closed |
| T6 `Levered` | Yes: no closure reaches the door | D4 (the gate) | S3 closed |
| T7 as re-ruled | Yes | D1, D3 | M10: the counter is gone |
| T8 as replaced | Yes: the source check now reads code with comments blanked and bodies by brace matching; the needle-in-a-comment mutant now fails it. A finished reader planted on an unfinished door reds that source check and nothing else, as before | No | M11, S5 closed |
| T9 one fold, named exact, mark once | Yes: `fold_arms` is gone; `From<Lever>` is gone; `BranchMiss::OnMark` carries the Zero. In the tally the mark's Zeros go 310 → 620, where my first report measured 310 → 932 | No | S2, S4, S8, S10 closed |
| T10 | Yes (N6) | No | N5 answered |
| T11 the straddle row | Yes, on a body the row says is not valid | No | M1: `r1_exact_from_below` now fails five topo rows, the straddle row among them; it still passes the slit rows and the sweep subset, so no body built through a sweep door notices it. The turn, `Nearer` and `Farther` mutants each fail their new row |
| T12 rosters | Yes: past the first panic, topo reads 4 doorless names and 32 violations on each side, the same lines; geom-brep reads the same 11 on each side. 47 = 47 | No | M2 closed |
| T13 the body's "before" | Yes | No | M3 closed |
| T14 `mutants.py` | All 28 anchors apply to the frozen head; of the sixteen I re-planted, fifteen are killed by the rows the body names and `fold_put_back` survives (N5) | No | M7 closed; N3 |
| T15 the four doors' row | Yes, with my argument quoted | No | M8 closed |
| T16 `sym11` | Yes. Floors 833, 1324, 1527; ceilings main's. See E9 | No | M9 closed |
| T17 fixtures, reader lines | Gates green against the merge base; the reader lines now say a turn reads its cover where a joint asks | No | S7 closed |
| T19 | E3 above | | |

**E9, the three names, by the run.**

- `recourse_roster::every_decided_name_is_read` (geom-brep): red on the
  frozen head and on `f8553c3ebf`, the same eleven lines (nine consts in
  `curve_face/composite/walk.rs`, `curve_face/line_patch.rs`,
  `props/curved.rs` and `tangent.rs`, two forwarders). None is in a file the
  unit touches. **Main's.**
- `face_normal::tests::no_source_file_folds_the_bit_by_hand`: red on both,
  the same one line (`crates/sweep/src/blend/battery.rs`, `axis`). The unit's
  diff against `f8553c3ebf` does not touch that file. **Main's.**
- `sym11`'s `r2_link`: red on both. The merge base reads symbolic 805, frozen
  **668** against its ceiling of 656; the head reads symbolic 833, frozen
  **668**. The frozen count is the same on both sides, for the bracket (374)
  and the pad (59) too. My trace of every `Sym` decision on the five
  documents differs between the sides in two classes only: `dihedral_wedge`
  Zeros doubled (28 → 56, 14 → 28, 56 → 112) and `reach_fold_binds` Positive
  added (28, 14, 56), numeric. **Main's**: the unit's pin is red on its own
  head for main's twelve forms and none of its own, which is what T16 asked
  for. `m10_9` reads 49 on the merge base and 56 on the head against its pin
  of 50, as the body says.

**E5, the timings.** `validate_geometric`, the least of seven, two runs
of each side alternated on a quiet box, both sides built with my (inactive)
tally:

| Body | Merge base | Head |
|---|---|---|
| block, 4 edges filleted (10 faces) | 21.08, 20.75 ms | 20.92, 20.21 ms |
| block, 8 edges filleted (18 faces) | 66.76, 66.74 ms | 72.95, 73.13 ms |

Four fillets: no difference, better than the body's +5%. Eight fillets:
**+9.5%**, where the body says "within noise" (55.22 → 54.32 ms on its box).
My first review measured +19% there, so the fold's cap halved it; it did not
remove it. See N8.

## Style

Questions exercised: Q1 (the fold, the two doors, the rows constants), Q2
(the door's precondition, now a type; the panic's "by its construction"), Q3
(the rows against the mutants), Q4 (the rows the fix pass says it closed), Q5
(the body's "can only be handed to"), Q6 (N3), Q7. Q8: `reach.rs` and
`wedge_reach.rs` read end to end, non-test.

- **The fix mints what it closes, once** (Q4, `sure`): D3.
- **A premise true to rounding is asserted as true** (Q2, `sure`): D1.
  `crates/topo/src/wedge_reach.rs:296-311` and `:334`.
- **`ReachRows` is three public fields** (Q7, `likely`).
  `crates/geom-brep/src/reach.rs` (`pub name`, `pub straddle`, `pub acts`).
  Any caller can build one inline with any `acts`. The body's "each rows
  constant is declared where its decision is, so no caller re-implements the
  door" is a convention. See D2.
- **`gate_at_reach` is a name for `reach.below()`** (Q7, `likely`).
  `crates/geom-brep/src/reach.rs` (its body is `decide(reach.below())`). It
  documents an intent and enforces none. See D4.
- **A decision is spent to skip a decision** (Q7, `unsure`).
  `reach_fold_binds` is decided under the band at every Zero to learn whether
  a cover read can be skipped: 293,285 readings to avoid cover reads that
  were lazy and cached per face already. On the `Sym` lane each is a numeric
  reading per Zero (the body counts 14 on the bracket).
- **`decide_past_a_zero`'s contract is a `debug_assert`** (Q2, `likely`).
  Same file. See D4.

## Ratings, for the unit as it now stands

- **Idiom and structure: 4/5.** The door takes a coefficient and an order,
  the fold has one home, `From<Lever>` is gone, and the mark is decided once.
  Held back by D2 and D4: two of the door's guarantees are conventions.
- **Test quality: 4/5.** Fifteen of the sixteen committed mutants I re-planted are
  killed by the rows the body names, and each of my first review's survivors
  now has a row. Held back by D2 (four decisions' `Acts` unpinned) and by
  the rule's only body-level row standing on a body that is not valid.
- **Doc and comment honesty: 4/5.** The body's account of main, of the two
  retracted classes, of the body its straddle row stands on, and of the
  inherited reds all survive a check. Held back by "holds every stored vertex
  by its construction" (D1) and "can only be handed to the door" (D4).
