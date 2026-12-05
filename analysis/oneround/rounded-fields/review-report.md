# Review of PR 8247 (`oneround/rounded-fields`), frozen at `827e81676f`

Merge base `07a33661d0`. Full review: the claims C1 to C11, and the style lane.
Review branch `oneround/rounded-fields-review`; probes, instruments and
differential outputs are on it (`analysis/oneround/rounded-fields/review/`,
and `review_probe_*` tests in `crates/geom-core/src/running.rs` and
`crates/geom/src/curves/conic.rs`, red by design where they demonstrate a
finding).

## Verdict: APPROVE-WITH-FIXES

No MAJOR. The unit does what it says at each converted site, no verdict moves
in anything I ran, and the new doors bound what their docs say within the
home's stated first-order convention. The fixes owed are five MINORs: one
contract the conversion breaks at a signed zero (M1), call-site bounds no row
pins (M2), the shape surviving one hop past each new door (M3), two holes in
the gate and its follow-up (M4), and statements in the PR body and docs that
are not true of the frozen head (M5).

## What I executed, and what I only read

**Executed**

- The decision differential, my own instrument (`review/decision-log.patch`:
  every `k_stats::classify_quoting` outcome logged per test and predicate as
  sign-or-indeterminate count and a multiset hash of the outcome's `Debug`),
  merge base against frozen head, `CAD_FUZZ_SEED=7777`, the `ci` profile of
  `geom`, `geom-brep`, `topo`, `sweep`, `step-import`: 11,551 tests pass on
  both trees at ε 1e-9 and at 1e-12 (9,384 and 9,362 of them classify
  something). A base-against-base pair for noise.
- A slow-set subset at 1e-9 on both trees: the 228 slow rows of those crates
  whose names match `spline|conic_quadric|circle_sphere|first_harmonic|incidence|cone_rows|ellipse|harmonic`.
  134 completed per tree before I stopped it (97 `geom-brep`, 17
  `geom-brep::all`, 16 `sweep::all`, 4 `step-import`); the rest of
  `sweep::all` runs past ten minutes a row here and was NOT run. Then topo's
  59 matching slow rows alone: 57 completed per tree.
- 8 door mutants and 23 call-site mutants, env-switched in one build
  (`review/site-and-door-mutants.py`), over `running::tests`, then the fast
  set of the crates each reaches, survivors over `geom-brep` + `topo` +
  `sweep` (10,445 tests) and bounded slow subsets.
- Seven probes of the doors and one of the conic offsets.
- `rounded-bound-reads.sh`, its self-test, 17 plants against it, and
  `bare-rounding-allowlist.sh` with `BARE_ROUNDING_LINES` on both trees.
- `work.py territory --base 07a33661d0`.
- The hosted run's two red job logs, downloaded and read at the step level.

**Only read**

- `CLAUDE.md`, `docs/prompts/reviewer-style-lane.md`, "Float rounding",
  `running.rs` whole at the frozen head, the diff, each converted site with
  its surroundings, `chart_singularity`'s walk, the PR 8247 body. PR 7652's
  body I did NOT read (I read the row it produced and `work/oneround/log.md`'s
  entry on it instead).
- A second sweep for the shape, by a delegated read-only pass over
  `crates/*/src` outside `geom-core` and the out-of-workspace roots; I checked
  by reading the sites I cite below, not all of its list.
- I did not run `test (app)` or the viewer locally, the Interval-lane-only
  rows separately, `editor-core` or `pncad-py`, or any STEP/stored-body byte
  comparison: "no stored bit moved" below rests on decisions and margins, not
  on exported bodies.

## Findings

### MINOR

**M1. The conic's running offset is no longer the plain one to the bit, at a
zero. DEMONSTRATED, sure.**
`crates/geom/src/curves/conic.rs:637` now returns `-first` through
`Neg for Rounded`, which computes `T::zero() - value`
(`crates/geom-core/src/running.rs:283`); the base returned
`Rounded { value: -first.value, .. }`. At the seam's own vertex (`θ = 0`,
`phase = (1, 0)`) `first` is `+0`, the plain `offsets` gives `−0` and
`running_offsets` now gives `+0`. Probe
`curves::conic::tests::review_probe_the_running_offsets_are_the_plain_ones_to_the_bit`
is red on the head: `θ 0: running (0.0, 0.0) against plain (-0.0, 0.0)`; the
base's code is the plain negation by reading. Three texts promise otherwise:
`running`'s module doc ("a shadowed value is bit-identical to the plain
one"), `Rounded::value`'s field doc, and `Height::running_at` ("its value
that one bit for bit", `conic.rs:1082`); `implicit.rs:3638` asserts
`to_bits` equality of `running_point` against `point_at` at `t = 0.0` and
passes only because no fixture there has a `−0` anchor coordinate. The PR
body discloses the zero's sign and calls the bounds "the same bits"; it does
not say a documented identity is given up. Consequence measured: none (no
margin hash moved under any conic predicate). The defect is the home's
(`Neg` is not the plain `-x`; probe
`review_probe_neg_is_bit_identical_to_the_plain_negation`), and this
conversion is its first production caller on a path whose docs rely on it.
Class: any other `-value` rewritten to `Neg`; I found no second one in this
diff.

**M2. Eight of 23 call-site mutants survive, four of them through the whole fast
set of `geom-brep`, `topo` and `sweep`. DEMONSTRATED, sure.**
The door rows kill every door mutant (8 of 8: five re-planted from the body's
table, plus `scaled` leaving a power of two's bound unscaled, `box_drift`
reading channel 0, `Tracked::box_drift` reading one point). They cannot see
the call sites. Of 23 call-site mutants, judged against the fast set unless
said:

| mutant | site | result |
|---|---|---|
| root slack weights swapped; slack zero; either term alone | `circle_roots.rs:221` | killed (`circle_sphere_rows`, 2 to 7 rows) |
| `noise()` reads `lo` only; reads zero | `circle_roots.rs:184` | killed |
| `noise()` reads `hi` only | `circle_roots.rs:184` | **survives** 10,445 fast + 49 slow |
| `phase_error` widest where summed is owed | `implicit.rs:2012` | **survives** 10,445 fast + 49 slow |
| `phase_error` zero | same | killed |
| anchored slack widest where summed is owed | `pcurve_cache.rs:13937` | **survives** 10,445 fast + 49 slow |
| anchored slack zero | same | killed (one row, `geom-brep::all pcurve_frame_premise_rows`) |
| doubling drops its bound; bound not doubled; negation drops its bound | `conic.rs:633,637` | killed |
| `h.abs()` drops its bound | `implicit.rs:1488` | killed (one row) |
| `Graze.form` drops the extreme's bound (`Rounded::exact(extreme.value)`) | `pose.rs:2274` | **survives** 10,445 fast + the 9 slow `geom-brep` rows matching `in_band_sweep|graze|first_harmonic` |
| `Piece::bbox` channels swapped; `v` unwidened | `spline_trim.rs:671` | killed |
| patch floor cut `x` only | `spline_trim.rs:249` | killed |
| patch floor cut the widest channel, not `√Σ` | `spline_trim.rs:249` | **survives** `topo` fast (4,646) and `sweep` fast (3,027); slow not run |
| `cut_rounding` the widest channel; `x` only; the NaN-dropping `f64::max` the unit removed | `spline_incidence.rs:749` | **all three survive** `geom-brep` and `topo` fast; the first and third also `sweep` fast; the first also 146 slow spline rows of `geom-brep` and `topo` |

So the answer to "is each converted site pinned by a row that goes red if
its bound is dropped" is no for the graze (`pose.rs:2274`: the one site where
the unit merged two fields into one `Rounded`, and nothing reds when the
bound is left out), and "only against zero" for the phase error, the
anchored slack and both cuts: a wrong combination that is too small by up to
`√3` (cuts) or `2` to `3` (sums) passes. The last row is the unit's own
behaviour change (C5 item 1) reverted, and nothing reds: the only evidence
that a NaN cut now refuses is the differential. Where else I would look: the
same mutants at the Interval lane, and `sweep::all`'s slow rows, which I did
not finish.

**M3. Each new door hands the bound back as a bare scalar, and every
converted site still combines it by hand one hop later. BY-INSPECTION, sure
(one probe).**
The body's sentence "each such site now goes through a door" is true of the
first operation only. After it:
`circle_roots.rs:224` `at_root / slope + phase + rounding_charge(τ)` (with
`phase` the `summed_bound` of `implicit.rs:2012`, carried out as
`phase_error` → `phase_noise`); `pcurve_cache.rs:13791`
`slack + rounding_charge(2·reach)` then `2·c / (farthest + zero)`, `slack`
being the `summed_bound` of `:13937` returned as a tuple element;
`spline_incidence.rs:711` `gap − read − cut_rounding(cell)` (topo's twin
hands the same number to `Margin::less_floored`); `pose.rs:2181`
`a1 + noise` (filed); and `topo/src/boolean/slit.rs:1904`
`residual.abs() − noise`, where `noise` on the sphere arm is
`FirstHarmonic::noise()` crossing a crate (`pose.rs:2057`), which the body
does not list. `summed_bound([x])`, `widest_bound([x])` and
`box_drift([[x]])` are each `x.error` (probe
`review_probe_the_bound_doors_read_the_field_of_one_value`, green), so the
unit adds three public spellings of the read its gate exists to register,
none of which the gate sees (a plant `0.5 * widest_bound([a]) - 0.25 * widest_bound([b])`
passes). This is the trap the style brief names: the lane closing "a bound
read out and combined by hand" ships readers that return the bound to be
combined by hand. It is not unsound today, since each later expression is
what it was on the base. Where else: every `magnitude()`, `room()`,
`toward_zero()` and `upper_end()` return outside `geom-core` (the delegated
sweep counted 16, 7, 7 and 7 production calls, most followed by hand
arithmetic in `piece.rs`, `half_angle.rs`, `pair_section/gap.rs`,
`intersect.rs`); those predate the unit.

**M4. The gate does not check its `kind` column, one of its two `size`
entries is the shape itself, and the field-privacy follow-up is said, not
scheduled. DEMONSTRATED (first), BY-INSPECTION sure (second), likely
(third).**
- Replacing `size` with `banana`, or deleting the kind, on
  `vertex_section.rs`'s line leaves the gate green: the register's
  classification, which is the whole of what a reviewer is asked to trust
  ("beside why it is not a combination a door should carry"), is free text.
  One kind per file also cannot say "one `other` and one `size`".
- `pose.rs:2257` is registered `size`, "combined with nothing". It passes
  `read.value` and `read.error` as two arguments to
  `roots::spread_readings`, which forms `value − spread` and
  `value + spread` (`roots.rs:353`): `Rounded::lower_end` and `upper_end`,
  by hand, across a function boundary. `vertex_section.rs:232` is a true
  size (a meter on the bound alone).
- The gate reds on a removal as well as an addition (stale-entry case, and
  my plants), which is right. It passes a destructure, `Tracked::rounding()`
  combined, `magnitude() − value.abs()`, `upper_end() − lower_end()` (all in
  its header), and files outside `crates/*/src` (not in its header's list of
  blind spots; no `Rounded` is named in `demos/`, `tools/`, `benches/` or
  `interval-transcendentals/` today).
- 29 of its 32 registered reads are other types' fields; I read all 29 lines
  and none hides a `Rounded`. Every future `refusal.error` in any crate reds
  lint until someone writes `other` beside it.
- "Making the field private is a large change of its own" is a fair size
  (34 `Rounded {` construction lines outside `geom-core` at the head, judged
  against the body's "about 40"). I found no row under `work/` that
  schedules it (`grep -iE 'Rounded.{0,80}private|private.{0,80}Rounded|private field'`
  over `work/oneround/*.md` hits only the log). A disclosed deviation with no
  row.

**M5. Statements not true of the frozen head. DEMONSTRATED or read, sure
unless said.**
- PR body: "No other predicate moved, in sign or in margin." In the slow row
  `geom-brep curve_face::conic_quadric::in_band_sweep::a_first_harmonic_extreme_at_the_bands_edges_is_answered_truly_or_not_at_all`
  the margins under `curve_face_pose_graze_reach`, `curve_face_window`,
  `period_near_mark` and `period_window_end` move in bits (no count moves).
  That is the graze's `width + (|v| + n)` reassociation reaching decisions;
  the body's instrument excluded the slow set and says so, but the sentence
  is unqualified.
- PR body: "five of them new" beside a table of seven doors (eight with
  `Tracked::box_drift`).
- `circle_roots.rs:45-47` (module doc) and `:214-217` (the comment over the
  changed line) still give the root slack as `(hi·δlo − lo·δhi)/(hi − lo)`;
  the code is `|hi/swing|·δlo + |lo/swing|·δhi`, equal only where the
  extremes straddle. Nothing at the call enforces the straddle (it is the
  pose's precondition, in prose), and off it the new form is the larger, so
  this is a doc that rotted, not a bound that shrank.
- The filed row cites `pose.rs:2168`; the reads are at `:2174-2177` and the
  expression at `:2181`. It is otherwise true (the ends are `lo − noise`,
  `hi + noise`; the proposed ends are no wider). It omits two more hand
  readings in the same function, `h.most() / floor` (`:2190`) and
  `Margin::of(a1)` with no bound (`:2178`). likely.
- The brief I was given: the frozen head is four commits past the
  differential's head `08768e00b` (the row's commit `a203c17d6`, the `Lit`
  commit, the merge, the re-registration), not two. Nothing rests on it.

### NOTE

**N1 (C1). The doors bound what their docs say to first order; four edges
read smaller than the truth, each inside the home's stated convention.
DEMONSTRATED, sure.**
One sentence each. `abs`: `|x|` within `x`'s bound, on `f64` and on
`Interval` (an enclosure's `abs`). `scaled(k)`: `fl(k·x)` within
`|k|·e + u·|k·x|` of `k·exact`, the last term dropped for a power of two.
`summed_bound`: `Σ|vᵢ − exactᵢ|`. `widest_bound`: `maxᵢ|vᵢ − exactᵢ|`, NaN if
any is (`Real::max` propagates at `f64`, `real.rs:3096`). `weighted_bound`:
`|Σkᵢvᵢ − Σkᵢ·exactᵢ|` in exact arithmetic for fixed `kᵢ`. `box_drift`: each
side of the computed points' box within its channel's widest bound of the
exact points' box. `euclidean`: `‖δ‖₂` for `|δᵢ| ≤ bᵢ`. The edges:
- `scaled` by a power of two charges nothing where the product underflows:
  `0.5 · (3·2⁻¹⁰⁷⁴)` rounds by `2⁻¹⁰⁷⁵` under a bound of zero. Disclosed
  ("where it is normal").
- `scaled` by a power of two that overflows leaves an infinite value with a
  finite bound (`1e300 · 2¹⁰⁰` → `inf ± 1.3e20`); the charged branch would
  read `inf`.
- `euclidean([1e-170, 1e-170, 0])` reads `0`: the squares underflow. The
  hand code it replaced did the same.
- `summed_bound` of stored bounds `1` and `−1` reads `0`: the field is
  public and only `with_charge` takes a magnitude.
An empty slice reads zero, one element reads itself, mixed-sign weights and
a negative or zero factor are handled (`abs` on the weight, `0·e = 0`).
`summed_bound`'s doc says it bounds "the error of their sum" and, unlike
`weighted_bound`'s, does not say the sum's own rounding is not in it; neither
caller forms the sum.

**N2 (C2). The author's correction of its brief is right. Read, sure.**
`running` rounds its bounds' arithmetic to nearest and is first order
(`running.rs:1-20`, `charged` at `:83`); only `outward_ends` rounds outward.
"Float rounding" says nothing either way about a bound's own rounding, so
the home's code and its stated contract do not differ on this; the doors
follow the home.

**N3 (C3). Every converted bound is at least what it was, bit for bit
except three. Read, plus the differential; sure.**
`noise`, `phase_error`, the anchored slack and the doubling are the same
bits (`0 + a + b` is `a + b`; `lit!(2.0)` is `from_f64(2.0)`). `abs` the
same. The root slack differs in last bits (23 tests' margins, no sign) and
is larger off the straddle. `Graze` reassociates (M5). `box_drift` and
`euclidean` are the old folds. No conversion attaches a bound to a different
value: `Graze.form` is the same extreme its `value`/`noise` were.

**N4 (C4). Right of both sites. Read, sure.**
`LoopWalk`/`WalkSum::error` is discretization plus rounding, so not a
`Rounded`. Its rounding half is summed by hand inside it
(`chart_singularity.rs:1487`, `2(m + 8)u·Σ|term|`), a site the bare-rounding
register already holds (`prod 1 re-pose`). `area.abs() − error`
(`:1151`) is `room` without the clamp on a parallel type.

**N5 (C5). My measure agrees with the author's. DEMONSTRATED, sure; one
correction to the cause.**
At 1e-9 and at 1e-12 alike: `the_finiteness_ladder_decides_check_1s_verdict`
moves 845 I + 65 Z → 780 I on `pcurve_spline_chart_hull`, foot 390 → 260,
weight 2340 → 1820; `a_piece_with_a_nan_bound_has_no_box` takes
`spline_trim_weight` twice, not once; `conic_quadric_first_root_slack` moves
in margin bits in 23 tests; the four `topo validate` proptests differ
base-to-base. Nothing else, in 11,551 fast tests per ε. Slow subset: M5's
row, and two more tests on the root slack's bits; topo's 57 slow rows,
nothing. No body's verdict moved in anything run.
On item 1: the bound that used to be dropped is not NaN because a channel is
NaN (there `box_gap` was NaN already and the floor poisoned on the base
too); it is NaN because a coordinate is `±∞`, whose bound out of homogeneous
form is `|h/w|·e_w = ∞·0` (probe
`review_probe_an_infinite_coordinate_dehomogenizes_to_a_nan_bound`, green).
On the base that cell kept a finite gap to a box with a side at infinity and
a cut from the finite channels, and could read `Zero` or a floor. So "a NaN
bound bounds nothing" is true, and the move is toward refusing; whether the
old floor was ever false of a body I could not show, and a body with an
infinite control point is refused by check 1 on its own. likely.

**N6 (C6). Leaving `harmonic_constant_as` is right, and filed.** A change
that can move a verdict toward accepting belongs with its own differential.
See M5 for the row's line and what it omits.

**N7 (C8). None of the ten added bare-rounding sites forms a rounding by
hand. DEMONSTRATED (the gate's own listing, both trees), sure.**
`circle_roots` +2: `widest_bound`, `weighted_bound`. `pose` +3: three
`Rounded::exact(…)` for `Graze.form`, bounds of zero. `pcurve_cache` +1:
`summed_bound`. `spline_incidence` +2: `Tracked::box_drift`, `euclidean`.
`spline_trim` +3: `Tracked::box_drift`, `box_drift`, `euclidean`. `conic`
−2: the two hand-built `Rounded`s. `implicit` nets zero. They count because
that gate counts every use of a `pub` item of `running`; its rows are
reasoned `re-pose`, "owed a re-posing so that the charge can go", which
three exact constructions and seven door calls are not. `Rounded::scaled`
does add a charge and is invisible to that gate (it counts methods named
`with_…`), so "Float rounding"'s "every call of a `with_…` method that adds
a charge" no longer names every charging method.

**N8 (C10). Both hosted reds confirmed from the logs. Read, sure.**
`test (kernel)`: 13,405 pass at the default ε, 7,274 at each extra ε; the
only error is the time bar on `sweep::all …a_box_face_ending_inside_the_wall_builds_every_op_at_its_closed_form`
at 1.045 s, and the row named exists. `test (app)`: 5,026 of 5,027, the one
failure `viewer::all gesture_table::the_table_answers_for_every_op`, "two
samples for index 72: AddShell". Its cause is in the merge base's tree:
`crates/viewer/tests/gesture_table.rs` gives both `Follow` and `AddShell`
index 72 at `07a33661d0`, and main's `173e9f0bd` later says so and moves
`AddShell` to 73. The PR touches no viewer test. I did not run it.

**N9 (C11).** Territory is as stated (8 paths, `work.py territory`). The two
germ rows concern the noise handed in and how an enclosure root is metered;
the unit changes neither. At `Interval` the new form divides each weight
before summing, which can only widen that lane's slack by a second-order
amount; I did not measure it. unsure. "Float rounding" says nothing the unit
made false (N7's sentence became incomplete).

**N10. A slow row fails alike on both trees here**:
`step-import::all spiric_roundtrip::a_spiric_rim_exports_as_a_spline_and_reimports_at_its_volume`
at `CAD_TOLERANCE_EPS=1e-9`, `CAD_FUZZ_SEED=7777`, in this container. Not
the unit's; I did not look for its cause.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8 (Q8 on `running.rs`,
read end to end; NOT on `pcurve_cache.rs`, the largest file touched, of which
I read about 150 lines).

- **Q1, sure.** `spline_incidence.rs:742-749` and `spline_trim.rs:241-249`
  are the same eight lines (dehomogenize each control, collect, `Tracked::box_drift`,
  drop the weight channel, `euclidean`), in two crates, and
  `spline_incidence.rs:709` carries the comment "In step with `topo`'s
  spline trim floor". The unit moved the arithmetic into the home and left
  the walk around it written twice; they already differ in what follows
  (one subtracts by hand, one calls `Margin::less_floored`) and, before this
  unit, differed in NaN handling, which is the behaviour change of C5. A
  door taking the homogeneous net would have had one home.
- **Q1, sure.** `roots::spread_readings` and `pose::constant_residual_as`
  each form `value ± spread` from two arguments; `Rounded::lower_end` /
  `upper_end` are the same reading. Three spellings of one enclosure's ends.
- **Q1, likely.** `LoopWalk { area, error }` with `area.abs() − error`
  decided at `Band::enclosure_sign()` is `Rounded::divisor`'s reading on a
  type that is deliberately not `Rounded`. The distinction is real; the
  reading is still written twice.
- **Q2, sure.** `circle_roots.rs:214-217`: the comment derives a formula the
  line under it no longer computes (M5). It predates the code it now sits
  over.
- **Q2, likely.** The gate's header lists the home's doors by name
  ("`abs`, `scaled`, `summed_bound`, …"): a hand census of `running`'s
  surface in a shell comment, which the next door will not be added to. The
  bare-rounding gate reads the doors from `running` itself.
- **Q3, sure.** The four new rows can fail and do (8 of 8 door mutants).
  `a_box_drifts_by_its_widest_bound_per_channel` asserts
  `Tracked::box_drift(...) == box_drift(shadows)`, which a `Tracked::box_drift`
  that reads the shadow wrongly in the same way on both sides would pass; my
  one-point mutant was caught, by the fixture having two points.
- **Q3, sure.** No row can fail on the call sites of M2; in particular
  nothing asserts that a cell with a non-finite bound refuses at
  `spline_incidence`, the one behaviour the unit changed on purpose.
- **Q4, sure.** The premise "a shadowed value is bit-identical to the plain
  one" is cited by `running_at`'s doc and by a `to_bits` assertion in
  `implicit.rs`; the unit routed a negation through the one operator that
  does not keep it (M1). The code drifted from something meant to hold; the
  sentence should not be the thing deleted.
- **Q5, likely.** `summed_bound`'s doc promises "the error of their sum"
  (N1). The register's header promises the `size` kind is "combined with
  nothing" (M4). `weighted_bound`'s "weights taken as exact" is honest, and
  its one caller computes the weights from the same two values whose bounds
  it weighs.
- **Q6, sure.** Disclosed and scheduled: `harmonic_constant_as`. Disclosed
  and unscheduled: the private field (M4). A measurement with no guard: "66
  hits on base", "about 20 production sites and about 20 test fixtures";
  nothing computes with them, so nothing is owed but the count I give in M4.
- **Q7, sure.** I would not have had the doors return `T`. A bound that
  leaves as a `T` is the shape; a door that took what the caller is about to
  do with it (`Rounded::with_charge`, a `Margin` door that takes a
  `Rounded`, as `less_floored` takes the cut in topo) would have ended it.
- **Q7, likely.** `scaled` takes a `Lit` and branches on `power_of_two` at
  run time for a constant known at compile time; its one caller passes
  `2.0`. A `doubled()` would be the whole of the need, and the charged
  branch has no production caller.
- **Q7, unsure.** Both spline cuts now allocate a `Vec` of points per cell
  where the old loops folded in place; these floors run per cell of a walk.
  I did not measure it.
- **Q7, likely.** `widest_bound` and `box_drift` fold from `T::zero()`, so a
  negative stored bound reads as zero rather than as its magnitude or as a
  fault; `summed_bound` lets it subtract (N1).
- **Q8, likely.** `running.rs` end to end: the module is two things, the
  per-value arithmetic and, since this unit, a set of free functions over
  several values' bounds that return bare scalars (`summed_bound`,
  `widest_bound`, `weighted_bound`, `box_drift`, `euclidean`), which sit
  between `cross` and `unit_defect` with no section of their own and no
  sentence in the module doc. The module doc still describes only "a value
  carried with a first-order bound".

## Ratings

- **Idiom and structure: 3.** Small, first-order, consistent doors; but they
  return the bound bare and every site resumes by hand (M3), and the spline
  walk stays in two crates.
- **Test quality: 3.** Door rows judged against exact `Expansion` arithmetic
  kill 8 of 8 door mutants; 8 of 23 call-site mutants survive, one of them a
  dropped bound and one the unit's own behaviour change (M2).
- **Doc and comment honesty: 4.** The body states its instrument, its blind
  spots and its one unfixed site, and my differential reproduces its counts
  exactly; five sentences are stale or unqualified (M1, M5).

## Counts, and what each is judged against

- 11,551 tests per tree per ε: nextest's summary of the `ci` profile of the
  five crates on my build of each tree (the body's 11,549 is of an earlier
  base and head).
- 23 margin-only tests: tests whose `conic_quadric_first_root_slack` margin
  multiset differs between trees with equal outcome counts, at each ε.
- 134 and 57 slow rows: rows that printed PASS or FAIL before I stopped the
  run, of 228 and 59 selected by name.
- 8 of 8, 15 of 23: mutants with at least one failing test, over the suites
  named per row in M2.
- 32 registered reads (29 `other`, 2 `size`, 1 `mutant`), 18 `other` files:
  the gate's own view of the frozen head, each line read.
- +10 −2 bare-rounding sites: `BARE_ROUNDING_LINES` over the six re-pinned
  files, base against head.
- 34 construction lines: `git grep -E 'Rounded\s*\{'` under `crates/` outside
  `geom-core` at the head, tests included, less type and impl lines.
