# PR 9031 — delta read at `106b1caa67`

Unit `a-stored-frame-is-read-as-its-rotation-and-nothing-measures-its-defect`,
head `106b1caa67fd32978d36f03658449e3db5e725ef`, merge base with main
`59a5012296`. Read against the full review at `d54f9ad9a9` (`report.md`
beside this file) and the brief `briefs/frame-rotation-delta-1.md`.

## VERDICT: APPROVE-WITH-FIXES

No MAJOR. M1 is closed as ruled (the ratified reading; the body's claim
corrected, the size stated at the code). Four MINORs, all on what the fix
pass says about itself rather than on what the code does:

- **d1** — the M1 pin row cannot tell this head from the base at any ε
  row CI runs, and stays green under the point-wise lift. DEMONSTRATED.
- **d2** — the size sentence counts one frame over a 1 km lever; the
  paragraph's own account sums two frames, and the box's farthest offset
  is its diagonal. By those terms the worst case is twice PR 9580's
  floor, the floor the merge order rests on. BY-INSPECTION; needs the
  orchestrator's ruling.
- **d3** — the body's "no verdict moves" for cone and torus sections was
  measured on a battery that reaches two of the five converted arms. On
  the other three, `f64` verdicts on cases built exactly at the band's
  edges move both ways, decided to refused among them. DEMONSTRATED.
- **d4** — Style 2 was fixed at the sites the review named and not as a
  class: five more stale citations stand. DEMONSTRATED (grep).

The merge order (after PR 9580's unit) stands.

## 1. Each item: fixed, fixed in part, not fixed

| Item | State | How checked |
|---|---|---|
| M1 body claim | fixed | body read: "Soundness at `f64`, as it holds" states the deficit, its size and the merge order |
| M1 size at the code | fixed in part | `pcurve_cache.rs` `periodic_envelope_shown` doc and the `MapResidualClosedForm` frame paragraph read; the figure is d2 |
| M1 pin row | fixed in part | run on head, on the merge base and under two mutants; d1 |
| m1 `τ` | declined with a reason; the reason reproduces | `τ = 65` planted: `a_seam_off_square_to_the_axis_does_not_turn_the_pair` goes red (the row sets its own band, so at every ε row). Section 3 |
| m2 `coverage` lift | fixed | `pair_section/ruling.rs` read: every frame goes through `Frame::map_scalar`; `p3`/`v3` are gone. No row was run against a revert |
| m3 far-origin row | fixed | the head's row copied onto the merge base: red at default ε and 1e-12 (`envelope 4.03e-13` against `1.01e-13`); green on head |
| m4 mutants | fixed | C (`v_ref` returns the stored `v`): `the_second_axis_is_the_cross_of_the_axis_and_the_seam` red, run. A (point-wise lift): `every_enclosure_mint_encloses_the_rotation_it_stands_for` red, run. B not re-run |
| m5 GREEN rows | fixed, one now stale | both files exist, `work.py lint` ok; n2 below |
| m6 counts | fixed | body read |
| Style 1 | declined, filed | `work/oneround/readers-still-normalize-…` exists |
| Style 2 | fixed in part | d4 |
| Style 3 | fixed | the six `let twin = surface.clone()` are gone |
| Style 4 | fixed at two sites | `pair_bound`, `cones.rs` take `axis_unit`; the rest noted on the closed row |
| Style 5 | fixed | `circle_lane_rows` and the sweep helper pin one outcome per ε |
| Style 6, 8, 9 | fixed | read |
| Style 7 | fixed | one row closed, three annotated |
| Style 10 | declined with a reason | accepted |

Gates on the head, run here: `bare-rounding-allowlist.sh` OK (256 sites),
`work.py lint` ok.

## 2. The M1 pin as built

`pcurve_frame_premise_rows::a_rim_far_up_a_composed_frames_axis_is_never_contradicted_between_lanes`.

**Is "Interval certifies or refuses only in band, never definite" the
right contract?** Yes. Under the ratified reading each lane reads the
frame its own way, and the one thing the two may not do is disagree as
verdicts: `f64` certifying a distance `Interval` proves is past ε. A
refusal in band is not a verdict, so `f64` certifying while `Interval`
reads `Undecided` over `[0, 3.2e-12]` is not a contradiction in any sense
PR 9007's text forbids. The lanes do not agree there, and the body says
so in those words.

**Can the row fail?** On two of its three assertions, and neither is the
one its name carries.

| Run | default ε | 1e-12 | 2e-13 |
|---|---|---|---|
| head | green (`f64` 1.46e-15; `Interval` Ok 2.23e-12) | green (`Interval` Undecided `[0, 3.2e-12]`) | green |
| merge base `59a5012296`, the head's row copied in | **green** (`f64` 7.03e-13) | **green** | red (`f64` escalates on `EnvelopeTerm(Centre)`) |
| mutant A, `map_scalar` returns the stored entries as points | **green** (`Interval` Ok 1.38e-12) | **green** (`[0, 2.24e-12]`) | — |
| mutant C, `v_ref` returns the stored `v` | green | green | — |

- The `Interval` half cannot go red at this fixture. The carrier is
  `1.9e-13` m off the surface, under every ε run, so a sound enclosure of
  the incidence holds 0 and no reading is definite; an unsound one (mutant
  A) holds 0 too.
- The `f64` half goes red only where a charged envelope passes ε. The
  base's charged envelope is `7.0e-13`, so that is ε 2e-13 alone. CI's
  rows are the default (1e-9), 1e-6 and 1e-12 (`ci.yml:550`), and by PR
  9580's own arithmetic (floor `32·u·D ≈ 1.23e-11`, headroom `(K−1)·ε`)
  2e-13 is not a run that unit admits.
- The 32 u premise goes red if the pool's fourteenth frame leaves the
  mint invariant, which `mint_rows` already holds.

So the row pins "this case certifies at `f64`" and nothing about how.
`periodic_envelope_shown`'s doc cites the file for "at `Interval` … the
envelope is not under (`pcurve_frame_premise_rows`)"; no row in the file
asserts an `Interval` envelope against a truth, and under mutant A the
`Interval` envelope at the default ε is still over the oracle's `1.9e-13`
(the lever's own widths carry it), so this case could not show it either.
The lane's remark that a certified-truth check "reads nothing" here is
right; the consequence is that the sentence at the code has no row behind
it, and that the size the M1 fix states is held by the far-origin row
(m3, which does go red on the base) and by nothing at this lever.

This is **d1** (MINOR, DEMONSTRATED). The base's `f64` envelope at 1e-12
also corrects one sentence of the body: "on the base the charged `f64`
envelope refused with it" holds at 2e-13 and not at 1e-12, where the base
certifies `7.03e-13`.

**d2 (MINOR, BY-INSPECTION): the size.** The doc: "by each frame's
distance from its rotation times the lever it acts over: at most the mint
invariant's 32 u … times the point's offset from the frame's origin,
about `3.5e-12` m at the session box's edge."

- `3.5e-12 = 32·u·10³`: one frame, a lever of the box's half-extent.
- The sentence itself sums *each* frame. Check 4 reads two, the chart's
  and the carrier's, each with its own lever (the carrier's points from
  the chart's origin; from the carrier's own origin).
- The farthest a point stands from a frame's origin in the box is its
  diagonal, `D = 2√3·10³` (`tolerance.rs:106`; PR 9580's README text uses
  the same `D`).
- The invariant is per column (`rigid_motion.rs:181`), so a point with
  offsets along all three axes is moved by up to `32u·(|x|+|y|+|z|)`,
  `√3` over `32u·|p|`.

By those terms the bound is `2·32·u·D ≈ 2.5e-11` (and `√3` more on the
column count), against PR 9580's floor of `32·u·D ≈ 1.23e-11`. The body's
"within PR 9580's `32·u·D`" holds for one frame along one axis. What was
measured is far inside either figure: the worst deficit in the full
review's battery was `1.9 u` of its lever (`1.88e-13` m over 900 m), and
the worst composed frame stood `14.3 u` from its rotation. So this is a
statement that is short of its own account, not an observed overrun;
whether the merge order needs the sum to fit, or the floor is read per
frame, is the orchestrator's to rule.

## 3. `τ` at 6u

**Is the documented reading sound?** As a description, yes, and it is
honest about what it leaves: `6u` is what `Frame::square` charged on the
frame it re-squared; the reader now takes the stored seam, up to
`64u + 1024u²` off square to the stored axis (the arithmetic checks:
`w·u = R̂z·e_u + e_w·R̂x + e_w·e_u` with each `e` within 32 u); the rest is
uncharged.

What the doc does not say is that `6u` now bounds nothing under either
reading. Read as the rotation it holds, the seam is square and the tilt
is 0. Read as stored, the tilt is up to 64 u. Planted both ways: `τ = 65`
refuses the valid flat-cone pose (the lane's claim, reproduced); `τ = 0`
leaves every row run here green. So the constant is a leftover whose
value no row holds from below.

**Does anything at `f64` hold a rounding bound?** Yes, and it predates
the pass: step 5's whole `turn` in `pair_bound` (`intersect.rs:3171`,
marked `bare-rounding: re-pose`, U6's census row). The pass added none.
Keeping it and saying it is owed a re-posing is consistent with "Float
rounding" only as a scheduled exception, which the marker and U6 are.
NOTE **n1**.

## 4. Defects the pass introduced

`git diff 27a594b008 70823886a1`, `70823886a1 16b25b8fdc` and
`a56458d7f2 106b1caa67` read in full (1,165 lines).

- **Nothing main deleted came back.** No file deleted on main between
  `71ff35a37c` and `59a5012296` exists on the head; no line of 50
  characters or more that main deleted in that range is among the lines
  the PR adds over the merge base.
- **A displaced doc header** (`crates/geom/src/frame.rs:446`). The new
  row was inserted between `every_enclosure_mint_encloses_the_rotation_it_stands_for`'s
  doc comment and its `#[test]`. That test now has no doc, and its seven
  lines ("At an enclosure scalar every mint can hold the rotation…") head
  the new row's. Style S1 below.
- No behaviour defect found in the pass's code. Its only production
  changes are `coverage`'s lift (m2), two `axis_unit` hand-offs, and docs.

## 5. Tilted-seam and torus coverage

**Is "840 of 960 on the general rung" coverage of this unit's change?**
No, and neither are the other 120. The battery's torus half cuts tori
with planes. Between the merge base and the head `plane_torus_section`,
`plane_torus_parts`, `plane_torus_read` and `plane_torus_axis_normal`
are unchanged: the diff's only hunk in that region is one doc sentence on
`PlaneTorusSection::ConcentricCircles`. On the base none of them read
`Frame::square`. A plane × torus battery cannot see this unit.

The unit's torus reader is `coaxial_cone_torus`, with `coaxial_cone_sphere`
and `cone_cylinder_section` beside it. The battery reaches none of the
three; its plane × cone half does reach `plane_cone_section` and
`ApexFan`.

**Run here** (`zz_delta_probe.rs.txt` beside this file): merge base
against head, 48 frames composed of 8 or 256 turns with origins up to
35 m out, four half-angles, `f64` and `Interval`, ε 1e-9 and 1e-12;
96,672 sections per run.

- plane × cone, 29,568: 11 plane leans (across the axis, the parabola's
  lean and 1e-12, 1e-9, 1e-6 either side of it, along the axis), 7 gaps
  (through the apex to 3 m), two windows;
- coaxial cone × sphere, 14,976; cone × torus, 22,176; cone × cylinder,
  29,952: the partner on the cone's stored axes or on a frame squared
  again from them, 0.7, 5 and 60 m up the axis, 13 offsets from tangency
  or coaxiality (0, ±1e-13 … ±0.1).

Head outcomes at 1e-12, `f64`: plane × cone 8,248 open conics, 5,150
tilted ellipses, 2,112 apex points, 1,584 line pairs, 1,400 circles, 768
tangent lines, 10,306 refusals; cone × sphere 4,838 empty, 4,800 circles,
3,094 tangent; cone × torus 18,768 decided; cone × cylinder 19,272
circles.

| Lane, ε | Moves | What moved |
|---|---|---|
| `Interval`, 1e-9 | 226 | all refusal → decided: 176 plane × cone `pn_axis_normal` → open conic; 32 sphere, 18 torus `…_reach` → decided |
| `Interval`, 1e-12 | 464 | 424 refusal → decided (302 plane × cone `pn_axis_normal` → open conic); 40 `coc_coaxial` → `coc_coaxial_floor`, one refusal for another |
| `f64`, 1e-9 | 448 | plane × cone: 30, refusal → other refusal. The three coaxial arms: **264 decided → refused**, 154 refused → decided |
| `f64`, 1e-12 | 944 | plane × cone: 12, refusal → other refusal. The coaxial arms: **306 decided → refused**, 306 refused → decided, 320 among refusals and the general-rung route |

Every `f64` move on the coaxial arms sits on a case built exactly at ε or
exactly at `10·ε` from tangency or coaxiality (the offsets `±1e-9` at ε
1e-9; `±1e-12` and `±1e-11` at ε 1e-12). No case off the band's two edges
moves, in either direction. No `Interval` case moves from decided to
refused.

The likely cause (read from the diff, not isolated by a run) is the last bits of the axis: the base's arms read
`square().axis`, the stored axis normalized once more, and the head's
read the stored axis. A partner whose frame was squared again from the
cone's axis matched the base's bits and no longer matches the head's; a
partner holding the same stored axes matches the head's and did not match
the base's. At exactly the band's edge that decides the reading. The
cylinder arm at ε 1e-9 is lopsided (168 decided → `coc_coaxial`, 32 back)
and all its moved cases are of the first kind.

This is **d3** (MINOR, DEMONSTRATED). The body's "3,480 sections per run:
no verdict moves at any ε in either lane" and "Newly refuses: none" are
true of the battery that was run and not of the converted arms: on the
three it did not reach, verdicts on knife-edge cases move both ways at
`f64`. Nothing here shows a wrong verdict (no oracle was run on these),
and a case built exactly at ε has no right side to be on. No row holds
any of these arms on a composed frame.

## 6. Hosted run 50392117656

Jobs read (`actions/runs/50392117656/jobs`): `gate ok` failure, from two
jobs.

- `test (kernel)`: 13,798 of 13,799 at the default ε; red
  `geom-core::all enclosure_mints::every_variant_of_held_is_a_named_mint`.
  The ε 1e-6 and 1e-12 steps: 8,796 of 8,796 each.
- `slow set`: 104 of 105; red `topo boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`,
  4 mismatches at `CAD_FUZZ_SEED=0x767bcdd1799112b2`.
- `lint`, `corrupt input`, `mesh budget meter` green; `interval`,
  `demos`, `python suite`, `tools` and five others skipped by the change
  filter.

Both reds replayed on the merge base `59a5012296`, clean:
`every_variant_of_held_is_a_named_mint` red with the same lists (`Located`
unnamed); the square search red at that seed with the same 4 mismatches.
Main's, both. `origin/main` at `b775245944` still names three `Held`
mints.

## NOTE

- **n1** — `τ = 6u` bounds nothing under either reading (section 3).
- **n2** — `work/green/main-red-geom-breps-recourse-roster-misses-node-ray-sense-and-the-partner-consts.md`
  is filed `open`, and `recourse_roster::every_decided_name_is_read`
  passes in this head's hosted slow set (50 of 105). The row was true of
  `71ff35a37c` and is stale on the tree that carries it.
- **n3** — the seed `0x767bcdd1799112b2` is not yet in GREEN's
  square-search row (it names four others from earlier runs).
- **n4** — the body's probe paragraph still reads "Newly refuses: none …
  no suite row did" beside the pcurve and circle–sphere probes; that
  stands for those two probes (the full review confirmed it) and is the
  sentence d3 narrows.

## Style

Questions exercised on what the pass added: Q1 (parallel roles), Q2
(comments doing the code's work), Q3 (can the test fail), Q4 (premises
cited elsewhere), Q5 (promises), Q6 (deviations scheduled). Q8: `frame.rs`'s
test module read around the new row; `pcurve_cache.rs` not re-read end to
end.

- **S1** `crates/geom/src/frame.rs:446-452` — the doc header of
  `every_enclosure_mint_encloses_the_rotation_it_stands_for` now sits on
  top of the new row's doc, and that test has none (section 4). `sure`.
- **S2** (Q4, the class behind Style 2; this is d4) — stale after
  `Frame::square` and the orthonormal twin went:
  `crates/topo/src/splitting/join.rs:621` and
  `crates/topo/src/boolean/section_table.rs:158` ("a ruling of the cone's
  squared frame", the sentence the pass did fix on
  `PlaneConeSection::ApexLinePair`);
  `crates/geom-brep/tests/pn_apex_pair_over_a_span.rs:522` ("step 5's
  rounding charges for the squared frame");
  `crates/geom-brep/tests/chart_incidence.rs:1489` ("re-derives the image
  on the chart's orthonormalised twin");
  `crates/editor-core/tests/m10_bulge_interval.rs:91` ("on the chart's
  orthonormal twin"). The fix swept the instances the review listed; this
  is a half-fix by the lane's own rule. `sure` for the first three,
  `likely` for the last two (their rows' premises may need more than a
  word changed: `chart_incidence`'s row is about a read "on the twin"
  that no longer happens).
- **S3** (Q3) `crates/geom-brep/tests/pcurve_frame_premise_rows.rs:149` —
  the row's name says the lanes are never contradicted; its `Interval`
  assertion cannot fail at this fixture and its `f64` assertion fails
  only at an ε CI does not run (section 2). `sure`.
- **S4** (Q5) `crates/geom-brep/src/pcurve_cache.rs:8306-8307` — "At
  `Interval` … the envelope is not under (`pcurve_frame_premise_rows`)"
  cites a file with no row that asserts it. `sure`.
- **S5** (Q1) `crates/geom-brep/tests/pcurve_frame_premise_rows.rs:103-128`
  — a third copy of one xorshift draw with `unit` and `turn`, declared in
  prose as "the reviewer's probe's"; the review's probe is not in the
  tree, so the copy's source is a PR number. The row rebuilds a pool of
  6,000 frames to take its fourteenth, where the frame's twelve stored
  numbers would state the case directly. `likely`.
- **S6** (Q2) `crates/geom-brep/src/intersect.rs:3084-3093` — nine lines
  defending a constant the code keeps unchanged, ending "owed a
  re-posing". The justification is longer than the charge and says the
  number is not a bound. `likely`.
- **S7** (Q6) `crates/geom-brep/tests/pn_apex_pair_over_a_span.rs:513-524`
  — the row's doc says the pair once turned when "read off the seam as
  stored"; the reader reads the stored seam again, and the row holds
  because `Frame::new` squares the seam at the mint. The doc does not say
  so. `unsure`.
- **S8** (Q6) `crates/sweep/tests/band_open_mixed_chain.rs:172` — the
  strict helper still finds the touch by matching
  `predicate: Some("shared_row_touch")` in the error's `Debug` text; the
  body discloses it, nothing schedules it. `likely`.

## What was run

- Head rows at default ε, 1e-6, 1e-9, 1e-12, 2e-13: the pin row, the
  far-origin row, the rounded-axis row, the seam row; `geom`'s new row.
- Mutants on the head, each at default ε and 1e-12 with `geom`'s
  `frame::` rows: A (point-wise lift), C (stored `v`), `τ = 65`, `τ = 0`.
- The head's pin and far-origin rows on the merge base at default ε,
  1e-12 and (the pin) 2e-13.
- The section probe, merge base against head, ε 1e-9 and 1e-12.
- The two hosted reds on the merge base.
- `bare-rounding-allowlist.sh`, `work.py lint`.

Not run: mutant B; a revert of m2 against any row; an oracle on the
coaxial arms' moved cases; the workspace suites (the hosted run stands
for them).
