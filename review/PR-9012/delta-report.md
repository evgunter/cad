# Delta read of PR 9012, fix pass 1

Reviewed head: `6c68f5e3704ec4ad9c1166cf3fbbfac68709849a`, fetched by sha
and checked out detached (`git rev-parse HEAD` confirmed). Last read:
`18c112b21f`. Merge base with `origin/main`: `8beac7043f`. Scope: the fix
list `briefs/spline-drift-fix-1.md` @ `c5bcb9472f`, the pass's own diff, and
the battery. No other review was read.

## VERDICT: APPROVE

Every MAJOR of the first read is fixed, and each fix is held by a row that I
made go red. No wrong definite verdict; no MAJOR in the pass. Two MINORs and
some style items remain, none of which should hold the merge. The one thing
for the orchestrator to weigh against Ev's standing condition is m-A.

`gate ok` is red on this head from one test that is main's (below).

## 1. The fix list, item by item (code checked, not the body)

| item | state | how I know |
|---|---|---|
| **M1** boxes at `Interval` | **fixed** | executed |
| **M2** far rows see a rounding move | **fixed** | executed |
| **M3** weight guard on the cells | **fixed** | executed |
| m1 "Newly refuses" re-stated | fixed | read; the stated body replayed again on this head (`Undecided`, margin `1.000960656717053e-12`) |
| m2 inherited `node_rows` red | fixed, otherwise than asked | read: main already holds it (`work/green/main-red-a-node-is-listed-and-carried-to-at-every-scale-refuses-at-1e-12.md`, opened 2026-12-12); the pass adds its evidence there and files no second row. Right call. |
| m3 arc-rim ceiling | fixed | read: `read <= off + 1e-15`, with the measured `8.3e-17` named |
| m4 `Patch::extent` and NaN | fixed; siblings **in part** | executed and read |
| m5 "What moved" re-taken | fixed **in part** | read, and my own battery |
| n1, n4, n6 | fixed | read (`Carry` is off SCALAR's list, with a line on its log) |
| Style 3, 4, 5, 7, 2 | done | grep and read |
| Style 11 | filed (`work/oneround/a-trims-pieces-and-the-origin-they-are-cut-about-are-handed-over-apart.md`) | read |
| Style 12 | done for the start; see S-2 | read |
| Style 14, 15 | left, with a line each | read |

**M1.** `Piece<S>` and `Trim<S>` are generic over the chart's value scalar;
`bbox` divides at the scalar and reads the bracket, `halves` calls
`S::homogeneous_step`, `shifted` is `x + d·w` at the scalar, the run-end
hull is `enclosure_hull`. No bare pair is left.

- My box probe and `oracle_box.py` on this head: **0 of 1,920 boxes** with a
  member point outside (208 on `18c112b21f`).
- The lane's `an_interval_pieces_boxes_hold_its_member_curves`, lifted
  verbatim into a worktree of `18c112b21f`: **red** there ("case 0, path 0,
  level 5: a member at t = 0.03125 leaves channel 1 of the box"). The lane
  says level 10; the level depends on the seed. Its
  `an_interval_boxs_sides_round_outward`, re-spelled for the old node type,
  is red there too (both sides read `3.333333333333333e-1`). So the lane's
  claim stands.
- `SPLINE_TRIM_MUTANT=spline-trim-node-middle` on this head reds three rows
  (the two above and the wide-image row).

**M2.** `FarSheet` is one fixture; its image moves in the far channel, its
weights are `0.3, 31.7, 0.07, 68.9`.

- My mutant (controls weighted before they are moved): **red**,
  `a_far_trim_reads_as_the_same_trim_wherever_its_domain_lies`, "far channel
  1: the trim starting at 536870911 reads otherwise than at −1".
- A second mutant of mine (pieces cut in absolute coordinates and the trim
  held about zero): red by the same row at the same start.
- My far probe on this head: 18,144 readings, **identical line for line**
  to the first read's, which the oracle judged 0 wrong.
- See n-B for what the row does not see.

**M3.** Each `structure_positive` check made vacuous alone:

| site | row that goes red |
|---|---|
| `Patch::floor` | `spline_region::rows::a_cell_with_a_weight_not_shown_positive_has_no_floor_and_its_chart_no_cells` |
| `bezier_cells` | the same row |
| `Net::floor` | `spline_incidence::rows::a_cell_with_a_weight_not_shown_positive_has_no_floor` |
| `Piece::bbox` (not asked) | `a_piece_with_a_weight_not_positive_has_no_box` |

Each run compiled its crate and had exactly one failure.

**m4.** `review_nan_cell_probe` on this head: floor `NaN`, extent `NaN`
(`1.4142135623730951` before), and the lane's row pins it. The two sibling
folds (`bezier_cells`' centre, `shadow_box`) are left as they were; the
reason they are harmless is in the PR body only, not at either site.

**m5.** The table was re-taken on `f3d40d1f72` against `71ff35a37c`, which is
neither the pushed head nor its merge base; the body says so and says why
that is the same deciding code. My battery, taken on `6c68f5e370` against
`8beac7043f`, agrees with that (section 3).

## 2. Defects the pass introduced

None that I would call MAJOR or MINOR in the code.

- **Pieces and origin handed over apart.** Still possible:
  `Trim::from_pieces(pieces, domain, origin, periods, ..)` is `pub(crate)`
  and takes both. In production there is now one caller,
  `TrimChart::trim`, which passes the chart's own start; the other four
  callers are rows. The filed row describes this accurately.
- **A rounding bound at `f64`.** None in production. The only new literal of
  that kind is the arc-rim row's `off + 1e-15`, a test ceiling with its
  reason beside it.
- **Anything main deleted, back through the merges.** Not at the level of
  files: against `8beac7043f` the unit adds two tracker rows and nothing
  else, and `bare-rounding-sites.tsv` (which main replaced by markers) is
  not back. I did not audit merged hunks inside files the unit does not
  touch.
- **SECTCONE's three consts.** `NODE_RAY_SENSE` (`pair_section.rs:880`),
  `ON_PARTNER` and `OFF_PARTNER` (`ssi/crossing.rs:52, 57`) are `const &str`
  names handed to `decide`, which is what `NameCarrier::Const` declares.
  `origin/main` at `7effffffc7` does not declare them. The roster rows pass
  on this head (they are in the 928 below).
- **`Foot` and `decide_reported` in `spline_region.rs`** came with main, not
  with the pass.

## 3. The battery, base against head

Incidence, my battery of the first read, re-run on both sides. Head ran all
55,800 readings; they are **identical, reading for reading, to
`18c112b21f`'s**. The new base ran 35,553 (77 of 120 patches) before I
stopped it for time, and agrees with the old base on every reading the two
share (21,320 checked). So the first read's oracle figures carry over.

| ε | paired | `Undecided → Off` | `On → Undecided` |
|---|---|---|---|
| 2.5e-13 | 7,130 | 1,710 | 441 |
| 1e-12 | 7,126 | 1,378 | 467 |
| 1e-11 | 7,099 | 518 | 183 |
| 1e-10 | 7,099 | 59 | 1 |
| 1e-9 | 7,099 | 0 | 0 |

- **Moves toward a refusal:** `On → Undecided` only, the class of the first
  read.
- **Moves between two decided answers:** none. No `On ↔ Off`, and no
  `Off → Undecided`.
- Carrier walk: 9,000 readings, identical to the first read's head (oracle:
  no `OffCarrier` under 10.006ε, no `In` over 1.30ε at ε 1e-12).

**Is the newly refusing class naturally written geometry?** At ε 1e-12 and
above, no: of 690 points placed on the chart or half a band off it, base
reads 690 `On` and head 690. At **ε 2.5e-13** (near the floor of admission),
marginally yes: of 230 points placed *on* the chart by the chart's own
`f64` evaluation, base reads 229 `On` and head 227. The two that newly
refuse stand at coordinates of 579 and 777 m, and the oracle puts them 1.04ε
and 1.78ε from the exact chart, so they are truly in band and head's refusal
is the right verdict; base's `On` was rounding. A vertex taken by evaluating
its face's chart is as natural as geometry gets, so this is finding m-A.

## Findings

### MAJOR

None.

### MINOR

**m-A. "Naturally written geometry ... does not refuse" is too strong at the
least admitted ε.** PR body, "Newly refuses" item 4. Measured above: at ε
2.5e-13, 2 of 230 on-chart points newly refuse, on patches hundreds of
metres from the origin; none at 1e-12, 1e-11, 1e-10 or 1e-9. The cause is
the chart evaluation's own rounding (`u·1e3 ≈ 1.1e-13` a coordinate) against
a band of 2.5e-13, and the refusal is correct. Whether a run at 2.5e-13 on a
sheet 600 m out is "likely to be written naturally" is the orchestrator's
and Ev's call under PR 8299; the body should state the measurement rather
than the blanket sentence. Confidence: sure (measurement), unsure (whether it
meets Ev's condition).

**m-B. The Interval row never draws the weight width its doc and the body
claim.** `crates/topo/src/spline_region_rows.rs:1552`,
`an_interval_pieces_boxes_hold_its_member_curves`:
`[0.0, 1e-15, 1e-9, 0.45][(case / 4) % 3]` indexes four entries by a
remainder of three, so `0.45` is unreachable at any effort, and at effort 1
(eight images) only `0.0` and `1e-15` are drawn. The doc says the weights
"reach to half again their size" and the body says "weight brackets to
+45%". My probe did draw 0.45 and found no escape there, so the code is
fine; the row does not test what it says. Confidence: sure.

### NOTE

**n-A. `gate ok` is red from main's test, as the lane says.** Run
50374683140, job `test (kernel)`: step 13 (default ε) fails with 9,484 run,
9,483 passed, 1 failed:
`geom-core::all enclosure_mints::every_variant_of_held_is_a_named_mint`,
"left: [.., "Located"] right: [..]". The ε 1e-6 and 1e-12 steps pass (8,039
each), doc-tests pass, the slow-set job, lint, corrupt-input and mesh-budget
jobs pass, and the closure run 50374683144 passes. The unit touches neither
`enclosure_mints.rs` nor `curve_face/cross.rs`, and
`work/splice/held-gained-located-and-the-named-mints-test-was-not-told.md`
(P1, open) describes exactly this panic on main. Read from the run and the
tree; I did not run the test on the merge base. Confidence: sure.

**n-B. The far row sees a rounding move only at the start 2²⁹ − 1.** Under
both far mutants the row passes at start 999 and fails at 536870911. Its
queries stand a `2⁻²³` grid step (about 60 µm on this sheet) beside the
curve, and at `c = 1e3` the mutants move the pieces by `5.7e-11` m, a
million times less. So the row catches any error that grows with the start,
which both natural regressions do, and would not catch one confined to the
`c = 1e3` pose the PR body describes. Acceptable; worth a sentence in the
row's doc. Confidence: sure.

**n-C. The sibling folds' reason is not at the sites** (m4, above).
Confidence: sure.

## Style (on what the pass added)

Questions exercised: Q1 (the pass's new types and fields), Q3 (eight mutants
planted, six by hand), Q4 (the retired `held_about` and `Channel`, grep),
Q5 (the new docs against the code), Q6 (each disposition), Q7. Not
exercised: Q2's blame, Q8 (I read the pass's hunks, not the files whole
again).

- **S-1 (Q3).** m-B: a row whose stated range it cannot reach. Class: I
  would look for other `[..; n][x % m]` with `m ≠ n` in rows. Confidence:
  sure.
- **S-2 (Q1/Q7).** `Trim<S>` now holds its periods twice,
  `periods: [Option<S>; 2]` and `period_values: [Option<f64>; 2]`
  (`spline_trim.rs:652-656`), and its origin as `f64` beside pieces moved by
  it at `S`. The pass removed the same doubling from `TrimChart` (style 12)
  and minted it one type over. The reason is real (queries are `f64`), and
  the second field is derived in one place (`from_pieces`). Confidence:
  sure (that it is there), likely (that it is worth a type).
- **S-3 (Q1).** A ring's shift has two spellings: `Shift::offset` (`f64`,
  `k·p`), used to place the candidate, and `S::integer(deck)·period`, formed
  in `with_rings` to move the pieces. They agree at `f64` by arithmetic and
  nothing says so. Confidence: likely.
- **S-4 (Q3).** `a_query_on_a_wide_interval_trim_image_is_given_no_side`
  still poses its image on `v = c` with dyadic weights
  (`spline_region_rows.rs:1707-1713`). It is a row about a bracket's width,
  so that is fine here; it is the last copy of the literals M2 retired.
  Confidence: sure.
- **S-5 (Q5).** The new *Conditioning* sentence and `Piece`'s doc are true
  now (M1 measured). `spline_incidence`'s header says what `Off` rests on at
  each scalar. No false sentence found in what the pass wrote, m-B's doc
  aside. Confidence: likely.
- **S-6 (Q6).** "Measurements with no guard in the tree" is said plainly in
  the body, with the rows that guard what they rest on. That is the right
  shape. Confidence: sure.
- **S-7 (Q7).** `with_rings<T>(cells: &[Patch<T>])` on `impl<S> Trim<S>`
  carries two scalar parameters that are always the same type. Confidence:
  unsure (taste).
- **Does the fix mint the defect it closes?** For M1, no: the bare pair is
  gone and the scalar does the work. For style 12, yes, mildly (S-2).

## What I executed, and what I only read

Executed (own target dirs outside the checkout; a `Compiling <crate>` line
seen for every build):

- Head rows, default ε, slow set included,
  `test(/spline|trim|incidence|recourse|roster|running::/)` over topo,
  geom-brep and geom-core: **928 run, 928 passed**. Left out: the two
  bending-carrier rows that never finished in the first read, and tests
  whose names contain `review_` (my filter for my own probes also drops the
  tree's `review_r…` rows from this run; they ran in the hosted job).
- Spline lib rows at `CAD_TOLERANCE_EPS=1e-12` and `1e-6`: 40 run, 40
  passed, each.
- Mutants: 6 by hand (two far, three weight sites, the piece's weight) and
  the lane's 2 by `SPLINE_TRIM_MUTANT`; all 8 red by the intended rows; tree
  restored and rebuilt after.
- The lane's two Interval rows on a worktree of `18c112b21f`: both red.
- Probes: interval boxes 1,920 with the exact-rational oracle; far chart
  18,144; carrier walk 9,000; in-box far sheet 960; restriction windows
  36,000; NaN cell; the stated body's replay; incidence 55,800 on head and
  35,553 on the new base.

A caution on method: this time no build touched a target while a run was
reading it; the mutant campaign waited for the head runs to end.

Only read: the tracker edits; the PR body's dispositions; the CI run's
records and the test job's log; `with_rings` and the periodic path; the
merges of main beyond the unit's own files.

Probe sources: `review/PR-9012/probes/` (`topo_zz_review_probe_fix1.rs` is
the topo probe ported to `Piece<S>`; `fix1_mutants.py` plants the six hand
mutants; `zz_review_incidence_probe.rs` now carries the corrected import).
