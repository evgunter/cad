# Delta read of PR 9016 (`certified-role`), fix pass 1

Frozen head `e7b7a1ef0a5fc6a5af81b8860bf36ab7292614f9`. `git rev-parse HEAD`
gave that sha before anything ran. The first review read `0d8515a5f5f0`
(report `review/PR-9016/report.md` on `oneround/review-certified-role-34e2feb6`).
The fix list is `briefs/certified-role-fix-1.md`. Between the two heads the
lane made two fix commits (`8f7d0db94b`, `81680bf5a0`), merged main twice
(`434f81e94f`, merge base now `f4e31c25f8`), and committed `e7b7a1ef0a`
(`turned_brick` turns through `Real::sin_cos`). No branch under `analysis/`
was read.

## VERDICT: MERGEABLE

Every fix-list item is FIXED or FILED as the list asked. Every MAJOR-1 mutant
is now red on a named row. The stop condition of item 5 really was not met: I
re-ran it myself on base, not from the PR body's account. The re-titled design
row states the measured facts and gives no recommendation. Nothing below
blocks the merge. The notes are optional polish.

## Per item

| item | state | where | conf. |
|---|---|---|---|
| 1 MAJOR-1, dual arm pinned | FIXED | `role_battery_tests.rs`: `a_duals_structural_door_names_the_scalar_limit`, `a_dual_reads_the_far_anchored_slab`, `a_duals_poisoned_sign_refuses_as_poisoned`. M6, M7, M8 and M9 each red (table below) | sure |
| 2 m1, PR-body sentence | FIXED | the body now says the `pieces` rows do not pin the poisoned arm, and names the pin | sure |
| 3 m2, battery holds orientation | FIXED | `the_structural_and_certified_role_reads_agree_on_the_battery` holds `built` and rejects `SignLimit::Scalar`. Red under the forced-`None` read and under swapped roles at both ε | sure |
| 4 m4/S11, stale sentences | FIXED | all six named sentences rewritten. `quad_lane`'s doc tells a new scalar's implementer what to do. `SignLimit::Scalar` names the dual. My own grep of the phrase family over `crates/topo/{src,tests}`, `crates/editor-core/tests` and `geom-brep` found no stale hit. The remaining hits are other subjects; `face_normal.rs:754` is kept, and I agree with that | sure |
| 5 m5, predicates counted | FIXED | `predicates_on_a_structural_certificate_settle_to_the_volume`, counts in the body. **Stop condition not met** (below) | sure |
| 6 m6, `measure_to` lane | FIXED | the argument is gone, and `measure_to` measures through `T::quad_lane()` | sure |
| 7 n1, the drum | FIXED + FILED | `the_certificate_is_open_where_the_sum_decides` (green at 1e-12; stands down elsewhere), and the row is re-titled with `design: true` (below) | sure |
| 8 n2, session box | FIXED | far pose at x 900; the largest body reaches x 904 < 1e3 | sure |
| 9 S9, slow set | FIXED | both rows are out of the slow filter. The hosted kernel job ran the needle row at default ε, 1e-6 and 1e-12 | sure |
| 10 S3–S7 | FIXED | one `turned_brick`; `far_anchored_slab` generic and shared; the `Scalar` limit matched by variant; the editor-core refusal now comes from `classify_unvalidated_structural` (= `raw_door::classify_body_structural`) on a real one-solid cavity at the dual | sure |
| 11 S1/S2 | FIXED | the assertion moved into `certifying_arms_are_the_doors::<T>`, with an `fn_addr_eq` check against `QuadLane::certified()`. The four-scalar roster is deleted | sure |
| 12 n5/n4 | FILED | `work/boxfinish/the-structural-doors-are-the-certified-doors-less-the-quadratures-reach.md`: the mutant is named, and the door list is cut to the three that read a role | sure |
| 13 S8 | FILED | note on `work/oneround/a-duals-role-is-its-bases-read-and-the-stated-rounding-bound-goes.md` | sure |
| 14 rederive on cones/spheres/tori | FILED | `work/measuredoor/rederive-at-sym-and-probe-is-unchecked-on-cones-spheres-and-tori.md` | sure |
| m3 (orchestrator's) | stated | one sentence in the body under "Shared ground" | sure |

## The stop condition (item 5), re-run

I ported the predicate row unchanged onto the merge base `f4e31c25f8`. The
bodies are built the same way: `turned_brick`'s body is copied in, and the
far-anchored slab is base's `f64` one. I ran it beside the head's row, both
`--no-capture`, and diffed the `pred` lines.

| ε | asks base / head | `Holds` base / head | `Err` base / head | lines that differ on bodies both validate |
|---|---|---|---|---|
| 1e-9 | 285 / 360 | 94 / 94 | 0 / 0 | 0 |
| 1e-12 | 195 / 240 | 86 / 86 | 0 / 0 | 0 |
| 1e-6 | 300 / 300 | 60 / 60 | 0 / 0 | 0 |

Every difference is a body that base leaves unvalidated and head validates:
the needles at 10.5ε at x 0 and 900 (turned too at 1e-9), and the needle drum
r 10.5ε. Each of those adds 15 asks, all of which stop at `Band`. No predicate
that base settles refuses or moves on head. The PR body's table is exact.
DEMONSTRATED.

## The re-titled row

`work/oneround/a-roles-certificate-has-no-body-that-tells-it-from-the-bare-sum.md`:
the title is the question, `design: true` is set, and the row says "It is not
answered here." It sets out both readers side by side and recommends neither.
Its figures are the pinned row's (relative error under 1e-12) plus the
review's (±2.6e-18), and the review's are labelled "by the review's reading".
The D10 phrase it quotes is the code's wording (`props.rs:1759`). Two clauses
go past what the tree shows. NOTE, likely:
- "the sum, which this pose reads exactly": the row pins 12 digits, not
  exactness.
- "which no reader can tell is exact without a certificate": this is an
  argument, not a fact the tree shows, and it leans toward the certificate.

Dropping both, or recasting them as the facts they rest on, would leave the
row with no lean at all.

## MAJOR-1's mutants, and the m2 mutants, on the frozen head

Each mutant was planted in `crates/topo/src/props.rs` and rebuilt (a
`Compiling topo` line was confirmed). The set run was `role_battery_tests::*`,
`pieces::tests::*`, the needle row and the tier-3 row, with `--features probe`
and `--run-ignored all`, at ε 1e-9 and 1e-12. Unmutated, all 19 rows are
green at 1e-9, 1e-12 and 1e-6.

| mutant | red at 1e-9 | red at 1e-12 |
|---|---|---|
| M6 `let bound = bound * T::zero();` in `lane_free` | `a_duals_structural_door_names_the_scalar_limit` | none (that row stands down) |
| M6′ `let bound = T::zero();` | the above + `a_duals_poisoned_sign_refuses_as_poisoned` | (not run) |
| M7 `Unresolved(.., Scalar)` → `Open` | `a_duals_structural_door_names_the_scalar_limit` | none |
| M8 lane-free poisoned arm deleted | `a_duals_poisoned_sign_refuses_as_poisoned` | same |
| M9 `rounding_bound` reads `face.expect_described()` | `a_dual_reads_the_far_anchored_slab` | same |
| certifying read forced to `None` | battery, needle row, `…names_the_scalar_limit` | battery |
| every certified role swapped | battery, predicate row, tier-3 row, needle row, `…names_the_scalar_limit` | battery, predicate row, tier-3 row |

This matches the PR body's table, with one nuance (n-a below).

## New findings from the delta

No MAJOR. No MINOR.

**n-a. The poisoned row is poisoned by the stated bound, not by the sums.**
NOTE, DEMONSTRATED, sure. Under M6 as the review wrote it
(`bound * T::zero()`) the poisoned row stays green. Under `bound = T::zero()`
it goes red. So that cube's NaN enters through `rounding_bound`, which levers
from the NaN plane origin, while the walk's sums are finite (the polygon
route reads only vertices; first review n3). The row's doc says "no enclosure
decides a NaN". What it pins is the arm (M8 is red), through a NaN bound. The
PR's "the dual's bound zeroed → red on the poisoned row" holds only for the
`= 0` form.

**n-b. The predicate row cannot go red for the class item 5 guarded.**
NOTE, BY-INSPECTION, sure. It checks each `Holds` against the volume and
`settled > 0`. A predicate that settled before and now refuses (`Err`), or
now stops at `Band`, only prints. So the stop condition is a measurement in
the PR body, not a guard. Asserting `Err` count 0 on bodies the structural
door validates would make it one: today that count is 0 at all three ε.

**n-c. `turned_brick` fixes one axis and angle.** NOTE (style Q1),
BY-INSPECTION, likely. The same file the fix touched,
`crates/topo/tests/shell_role_reader.rs`, still carries two more hand
Rodrigues matrices: `rot` in
`a_boolean_leaving_a_turned_needle_builds_it_in_every_pose`, and `turn()`
about (1,2,3) by 1.1. Further copies sit in `narrow_needle_containment.rs`,
`edge_meeting_ray_probes.rs`, `needle_cavity_probe.rs` and `props.rs`'s rows.
`geom_core::Affine3::rotation_about_axis` exists. S3 asked only for the
(37,−21,13) copies, so this is a pre-existing class the helper's shape cannot
absorb, not a regression.

**n-d. `door_reads` and the predicate row still name a verdict by the
alphanumeric prefix of its `Debug` text.** NOTE, likely. This is the shape S5
retired for the `Scalar` limit. It is harmless as a print key, but it is the
column the battery compares the two doors on.

## Style (on the delta)

Exercised:
- **Q1.** Copies of the rotation: n-c. `far_anchored_slab` now has one home.
- **Q2.** Comments justifying code: the editor-core "Raw door" comment is
  short and true.
- **Q3.** Can it go red: the four MAJOR-1 rows (yes), the battery (yes), the
  predicate row (n-b), the drum row (yes, under the bare-sum mutant per the
  PR; not re-run).
- **Q4.** Premise sweep: re-done by grep, nothing stale.
- **Q5.** The module doc of `role_battery_tests` against its contents: true.
- **Q8.** Whole-file read of the largest file the delta touched,
  `crates/topo/src/role_battery_tests.rs`.

Not exercised: Q6 and Q7 beyond the notes above.

## The hosted run on the frozen head

- **CI 48917293393: success.**
  - `gate ok`.
  - lint (fmt, clippy, gates): green.
  - test (kernel): 5057 passed at default ε, then 4940 at each extra ε. The
    four new dual rows and the needle row ran at all three ε.
  - slow set: 15 passed, the battery and the predicate row among them,
    default ε only.
  - test (app), mesh meter, tools, corrupt input: green.
  - Skipped by the change filter: python, interval, STEP fixtures, both demos
    jobs, sym instrument, viewer app.
- **closure 48917293396: one red**, step "test (default eps, the closure less
  the seeds…)": `pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`
  (5573/5574). This red is **main's**. It is the clevis audit, fixed on main
  by `42fc0310e3f`, which is not an ancestor of the head (`git merge-base
  --is-ancestor` says so). The head's last merge of main predates it. I read
  this from the run record and did not reproduce it.
- Not run hosted: the battery and the predicate row at 1e-6 and 1e-12, and
  `--features probe`. I ran both locally, green (above).

## What I executed and what I only read

Executed:
- the 19-row set at three ε on the head;
- the seven mutants above;
- the predicate row on base and head at three ε, diffed;
- the phrase-family grep.

Read only:
- the filed rows' text;
- the PR body;
- the hosted logs;
- `editor-core`'s row (not built: the hosted app job ran it green).

The drum row was not re-run under the bare-sum mutant.
