# Review of PR 9031 — `oneround/frame-rotation`, frozen head `d54f9ad9a9`

Unit: `a-stored-frame-is-read-as-its-rotation-and-nothing-measures-its-defect`.
Tier: single FULL review. Base for every comparison: the merge base
`71ff35a37c` (main), in its own worktree and target directory.

## VERDICT: NOT-MERGEABLE-AS-IS

One MAJOR by the dispatch's own criterion (M1): at `f64` the certifier
now certifies pcurves whose carrier is farther from the surface than the
envelope says, against the oracle the dispatch names (the surface and the
carrier each read as the polar factor of its stored axes). It is
measured, it is new on this head, and the PR body's "0 certified below"
does not survive a sharper oracle. Everything else I could attack stands:
the `Interval` lane is clean in every case I ran, nothing newly refuses,
and the hosted reds are main's.

What M1 needs may be a ruling and a row rather than code. The largest
true distance I could get certified is 0.94 ε, never past ε. If the
orchestrator rules that this is the charter's "computed as if exact"
working as designed, the fix is: correct the body's soundness claim,
state the size next to the code, and pin it. As the head stands, the
body claims something a probe refutes, so I do not mark it mergeable.

## Findings

### MAJOR

**M1. `crates/geom-brep/src/pcurve_cache.rs`, `periodic_envelope_shown` /
`incidence` (the deleted `EnvelopeTerm::Frame`) — at `f64` a certified
envelope stands under the carrier's true distance from the surface.
DEMONSTRATED. Confidence: sure of the measurement; unsure whether the
charter makes it acceptable.**

Oracle: 50-digit `mpmath`; each frame's rotation is the polar factor of
its stored `[u v w]`; the carrier circle is evaluated on its rotation and
its distance to the surface read in the chart's rotation, the worst of 48
parameters (a lower bound on the map residual the envelope bounds).

| battery | lane | certified, head | under the oracle, head | under the oracle, base |
|---|---|---|---|---|
| composed frames, 2,304 cases, ε 1e-9 | f64 | 1,665 | 87 | 3 |
| same, ε 1e-12 | f64 | 1,305 | 70 | 3 |
| worst frames at levers 100–900 m, 480 cases, ε 1e-12 | f64 | 303 | 7 | 0 |
| same, ε 2e-13 (the least admitted at K = 10) | f64 | 100 | 5 | 0 |
| all four | Interval | 2,702 | **0** | 0 |

- Base's three per ε are a torus of `r = 1` under by about 10 u·r
  (1e-15 m): `f64` rounding of the terms, not the frame. Head's are the
  frame: the deficit is the axis's distance from its rotation times the
  carrier's height along it, the product the deleted term charged.
- Worst case: 100158, a cylinder rim 900 m up the axis of a composed
  frame, the same stored frame on carrier and chart: envelope
  `1.46e-15`, true distance `1.88e-13` (128 times, the largest absolute
  deficit too). At ε 2e-13 that is certified at 0.94 ε.
- No certified case had a true distance past ε, at any ε I ran.
- Only cylinders went under in the long-lever battery; cone, sphere and
  torus either refused or certified over the oracle there. I did not
  establish why.
- The bound the type allows is larger than what I drew: the mint
  invariant is 32 u, `check_rigid` admits raw numbers up to 26.9 u off
  (measured, 172,267 admitted of 280,000), and 32 u at the box's edge is
  3.5e-12 m per frame, twice `ADMISSION_FLOOR` (16 u × 1e3 m = 1.8e-12).
  The worst frame I could compose was 14.3 u.

Commands (probe and oracle are beside this report as
`zz_review_probe.rs.txt`, `oracle.py.txt`, `worst.py.txt`; the probe is a
suite file for `crates/geom-brep/tests/`, with a `#[path]` line in
`all.rs`):

```
CAD_TOLERANCE_EPS=1e-12 cargo test -p geom-brep --test all zz_review_probe -- --nocapture | grep ^PROBE > probe-head-1e-12.jsonl
python3 oracle.py 1e-12 <dir>     # prints MOVES and CERTIFIED BELOW TRUTH_R
python3 worst.py <dir>
```

Output, head, ε 1e-12: `CERTIFIED BELOW TRUTH_R: 73  by (tree,lane):
{('head','f64'): 70, ('base','f64'): 3}`.

### MINOR

**m1. `crates/geom-brep/src/intersect.rs`, `pair_bound` (`tau`) — the
kept constant lost its derivation.** BY-INSPECTION. `τ = 6u` was
`Frame::square`'s bound on its own seam (under 6u where `width ≥ 16u`).
The reader now takes the stored seam, which the mint invariant holds to
32 u, and the doc says "its seam a tilt τ = 6u off square to it" with
nothing behind it. The body says "value unchanged" and does not say the
quantity it bounds changed. The charge is U6's to delete, but while it
stands it under-states its own step 5. Confidence: likely.

**m2. `crates/geom-brep/src/pair_section/ruling.rs`, `coverage` — a
reader this PR edits lifts the stored `f64` axes to `Interval` point by
point.** BY-INSPECTION. `v3(carrier_frame.axis())`, `v3(u)`, `v3(v)`
with `lift = Interval::from_computed` give boxes that do not enclose the
rotation; the body's principle is that at `Interval` a frame is
`Frame::map_scalar`'s enclosure. Base did the same with the squared
frame, so it is not new, but it is the one production reader my sweep
found that contradicts C2, and the diff touches its two arms. In the
enclosure probe 625 of 1,800 stored entries lie outside the enclosure of
their own rotation's entry, so a point box is a different claim.
Confidence: likely.

**m3. `crates/geom-brep/tests/a_far_sections_chart_image_is_read_from_its_stored_point.rs`,
`a_far_chart_origin_is_read_on_the_rotation_its_frame_holds` — cannot go
red for the reason its name gives.** DEMONSTRATED. The head's file,
copied onto the base (where the plane envelope still charges the
frame's rounding), passes at ε 1e-9 and 1e-12: `envelope < band().zero()`
is what "certifies" already means. It also stays green under all three
of my mutants. Confidence: sure.

**m4. The five restated rows do not pin the reading they are named
for.** DEMONSTRATED (mutants surviving). Results under S3 below: the
point-wise `Interval` lift turns none of them red (only `geom`'s older
`every_enclosure_mint_encloses_the_rotation_it_stands_for` catches it);
a mint that skips re-squaring turns none red (only #9006's chain row);
`v_ref` read from the stored `v` turns nothing red anywhere I ran.
Confidence: sure of the runs; likely that it matters, since the older
rows do hold the first two.

**m5. Hosted reds with no `work/green` row.**
`enclosure_mints::every_variant_of_held_is_a_named_mint` and
`recourse_roster::every_decided_name_is_read` (`NODE_RAY_SENSE`,
`ON_PARTNER`, `OFF_PARTNER`) are main's (reproduced on `71ff35a37c`,
below), and no row under `work/green/` names either. The body's
Verification section names `WALL_FRAME` for the roster and does not
mention these three or the `Held` census. Confidence: sure.

**m6. PR body, "Soundness of the certifier without the term" and
`bare-rounding-sites.tsv`.** The body's oracle (centre against the
stored axis) cannot see the frame's distance from its rotation, which is
the one thing the deleted term measured; M1 is what it missed. The body
also still lists per-file counts for `scripts/gates/bare-rounding-sites.tsv`,
which the last merge deleted. Confidence: sure.

### NOTE

**n1. The mint invariant against the admission rule.** `check_rigid`'s
doc ties its charge to "the floor budgets `16u·S`", while the invariant
it feeds is 32 u, so a frame's defect levered by the box is up to twice
the one statement about rounding the charter allows. #9006's text, not
this PR's, but this PR is what makes it load-bearing. Confidence: unsure.

**n2. `Frame::v_ref` against the stored `v`** is filed
(`a-frames-second-axis-is-read-off-two-sources`), and my mutant C
confirms no row turns on it. Confidence: sure.

**n3. Sections of cones and tori with tilted seams (C6) were not
executed by me**; see the claims table.

## Per claim

| claim | result |
|---|---|
| C1 mint invariant on every path | **stands (executed in part)**. Fields are private; every public mint but the exact world frames and re-placements is in #9006's `mint_rows`. I added the door's edge: 280,000 raw matrices jogged 4–48 u, 172,267 admitted by `check_rigid`, worst 26.85 u. STEP (`entities.rs:656`, `:681`) and the editor (`placement.rs:346`) enter by that door. No `Deserialize` on the type. Composition to depth 4,000 is #9006's row, green here. |
| C2 the lemma on the stored chart | **stands (executed at `Interval`, read in part)**. 300 frames lifted: all 2,700 entries of the polar factor, `axis × u_ref` against `Rŷ` included, lie inside the lift. `Interval` certified 2,702 pcurves, 0 under the oracle. `incidence`'s arms read origin and axis; `azimuth_lever` and the stretch meters read scalars only. I did not read every arm line by line. One production reader lifts point-wise (m2). |
| C3 sound without the term | **falsified at `f64`** (M1); stands at `Interval`. |
| C4 deleted refusals unreachable | **stands (read only)**. Each table decides `sin α`, `cos α`, then the width, in order, on one lever; width is 1 to rounding and `sin α < 1`, so wherever the width's margin is in band or zero the `sin α` row has already returned. No row on the base expects either name. |
| C5 readers well conditioned | **stands (read only)**, except m1. Every converted formula takes dot and cross products of the stored axes; none divides by or cancels against a norm. `UnitVec3::checked` on a stored axis keeps its bits (same 32 u charge as `measured_frame`). |
| C6 nothing newly refuses | **stands (executed)** for pcurves and circle against sphere. Pcurves, 2,304 cases × 2 lanes: ε 1e-9, 3 moves, all `Escalated` → certified; ε 1e-12, 408 moves, 291 refusal → certified, 117 refusal → another refusal (one `ResidualExceeded(Frame)` → `ResidualExceeded(Incidence)`), none from certified. Circle against sphere, 3,264 cases: ε 1e-9, 73 `curve_face_pose_extreme` refusals → `Tangent` at gap ±1e-9; ε 1e-12, 38 → `Tangent` (±1e-12, 17), `Apart` (+1e-11, 11), `Isolated` (−1e-11, 10). No decided → decided, no decided → refused. The new verdicts agree with the gap I constructed; I did not oracle them below the 1e-13 rounding of my own placement. Cone and torus sections with tilted seams: **not executed**. |
| C7 the `Interval` narrowing | **stands (executed)**. Half-widths, 300 frames: stored axis 0.5 ulp (1 u), `u_ref` 1 u, `v_ref` 3–5 u; base's `square()` axis 4.5–7 u, seam 29–48 u. Narrower and still an enclosure (C2). |
| C8 what is left | **stands (read only)**. `measured_frame`/`check_rigid` → U17/Q7 (`a-rigid-motion-is-made-by-a-construction-…`, parked); `lane_noise` → U3a; `frame_direction` → U15 (`the-march-keeps-a-state-within-eps-…`, parked); `pair_bound` → U6. U3a and U6 are lines of the parent row's table, not files. |
| C9 provenance | **stands (executed)**. `84e9dd4672` adds the "charges these … (fork 274 decision 1)" lines to `rigid_motion.rs`, `frame.rs`, `pcurve_cache.rs`; it belongs to PR 7323, not `[ev]`, 0 comments, 0 reviews. PR 7006's body states decision 1 as holding the frame as its witness with no gate reading it back. The checkout is shallow, so I read the commit itself, not `-S` history. |
| C10 merges of main | **stands (read; compiled)**. `plane_along_envelope`, `periodic_envelope_shown`, both focal arms, `carrier_net.rs`'s oracle and the far-origin row are converted as the body says; the head compiles with no reader of a deleted item. The far-origin row's re-statement is m3. |
| C11 rows | **falsified in part** (m3, m4). |
| C12 the last merge | **stands (executed)**. `pose.rs` `sphere_first`, `implicit.rs`'s `defect` block and `intersect.rs`'s `tau` select: each site and its marker are gone; `bare-rounding-allowlist.sh` is green (256 sites). Reds on the base: both census rows reproduce (below). Stale citations: Style 2. |
| S1 no rounding bound kept unsaid | m1 (`τ = 6u` kept, said, but re-based silently). No door added to `running`. |
| S2 newly refuses / newly builds | none found (C6). Newly certifies at `f64` what M1 measures. |
| S3 rows can go red | m3, m4. |
| S4 the sweep's gap | Style 1, m2. |
| S5 hosted run | below. |

### S3: mutants (head, geom-brep rows at ε 1e-9 and 1e-12)

| mutant | the five restated rows | what did go red |
|---|---|---|
| A. `map_scalar` f64 → Interval returns the stored entries | all green, both ε | `geom` `frame::tests::every_enclosure_mint_encloses_the_rotation_it_stands_for` |
| B. `measured_frame` never re-squares | all green | `geom-core` `mint_rows::a_chain_of_compositions_stays_within_the_bound` |
| C. `Frame::v_ref` returns the stored `v` | all green | nothing (geom-core `mint_rows`, geom `frame::`, the five rows) |

Rows run: the two `…_at_the_frame_cost_seed_certifies_every_draw`,
`an_in_band_cone_section_certifies_through_the_projected_lane`,
`a_lane_choices_envelope_refusal_ends_not_yet`,
`a_far_chart_origin_is_read_on_the_rotation_its_frame_holds`.
`a_turned_l_plates_run_builds_at_interval` (sweep) was read, not run.

### S5: the hosted run (CI run 50363150550, on the merge ref `3629fbf`)

Three failed tests, in `test (kernel)` and `slow set`; `gate ok` fails
on those two. Eleven jobs skipped.

| red | whose | evidence | `work/green` row |
|---|---|---|---|
| `geom-core::all enclosure_mints::every_variant_of_held_is_a_named_mint` | main's | red on `71ff35a37c` locally (`left: [… "Located"]`); its two files are identical on base and head | none |
| `geom-brep::all recourse_roster::every_decided_name_is_read` | main's | red on `71ff35a37c` locally with the same three names; none is in the diff | none for these names |
| `topo … square_search::the_square_wall_arm_agrees_with_the_traced_section`, seed `0x093f7c988ee751b3` | main's (by its row) | same class red on nightly 49725999592 at another seed; I did not replay this seed | `main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed` (open; this seed not listed) |

No hosted run exists for `71ff35a37c`; main's push CI has run no tests
since 15 Dec.

## Spec deviations

- The unit's item 1 conditions the twin's deletion on "if the lemma
  reads soundly on the stored chart". At `f64` that is M1: SILENT (the
  body asserts soundness).
- `pair_bound`'s `τ` re-based: reported as "value unchanged", the change
  of what it bounds SILENT.
- The far-origin row's `f64` half weakened to what certification
  implies: reported as a re-statement, its loss of bite SILENT.

## Style

Questions exercised: Q1 (copies, and the sweep's blind spot), Q2
(comments postdating or outliving code), Q3 (can it go red), Q4 (who
cited the old premise), Q5 (doc against content), Q6 (claims resting on
a measurement), Q7. Q8: I read the diff's 2,395 lines whole and
`frame.rs` whole; I did not read `pcurve_cache.rs` end to end.

1. **Hand re-squaring survives beside the deleted `Frame::square`**
   (Q1, the fix mints no new copy but leaves the old ones). Readers that
   still normalize or measure a frame's axis themselves:
   `geom/src/cover.rs:904`, `:1580`, `:1863`;
   `geom-brep/src/curve_pair/on_surface.rs:823`;
   `sweep/src/blend/battery.rs:3183`, `:3204`;
   `topo/src/offset_axial.rs:2953`;
   `topo/src/boolean/ops/interior_cuts.rs:323`;
   `topo/src/boolean/slit.rs:3489`;
   `topo/src/boolean/section_cert.rs:969` (the file this PR edits).
   The body's second pass looked for `dot(...) − 1` and `norm() − 1`;
   `.axis().normalize()` is the shape it could not match. Likely.
2. **Stale citations of deleted names** (Q4, Q5).
   `geom-brep/src/carrier_net.rs:114` (`Frame::rounding`);
   `intersect.rs:2334` ("the cone's squared frame") and `:2423` ("the
   squared frame's `a`, `u` (Gram–Schmidt in interval arithmetic)", now
   the caller's stated reason for `UnitVec3::checked` and no longer
   true); `pcurve_cache.rs:4895` ("its orthonormal twin") and `:4411`;
   `pcurve_cache/envelope_lemma_fuzz.rs:1026` ("the orthonormalised
   chart"); `tests/pcurve_frame_premise_rows.rs`'s title. Sure.
3. **`let twin = surface.clone();`** (`pcurve_cache/projected.rs:3635`,
   `by_turn_rows.rs:148`, four in `envelope_lemma_fuzz/projected.rs`).
   A clone named for a thing that no longer exists, and every `twin:`
   parameter and "twin net" doc downstream keeps the word. Sure.
4. **"A witness already", then checked again.** `intersect.rs`
   `pair_bound` and `pair_section/cones.rs:661` say the axis is a
   witness and call `UnitVec3::checked` on its bare vector;
   `axis_unit()` exists and `section_cert`'s `Cone::new` uses it. Likely.
5. **Rows that accept both outcomes** (Q3).
   `a_lane_choices_envelope_refusal_ends_not_yet` now passes on certify
   or on the escalation; `assert_shared_row_or_its_touch_unsettled`
   passes on either refusal, and finds its case by a substring of a
   `Debug` rendering (`predicate: Some("shared_row_touch")`). Neither
   can record a move back. Likely.
6. **`shallow_arc_extrude_grid_interval.rs`'s header** was edited from
   "`EnvelopeTerm::Frame`" to "the frame term" and still says check 4
   meters the chart's frame and that cells refuse because of it. The
   term is gone; the paragraph describes the base. Likely.
7. **Open rows now moot or false** (Q4):
   `work/onehome/squareframe-holds-its-axes-as-unitvec3.md` (open, about
   a deleted type),
   `work/onehome/a-frame-squared-from-a-near-axis-seam-is-square-only-to-eps-over-sine.md`
   (open; "It stays sound. PR 7323's `Frame::rounding` … charges it"),
   `work/pcert/gate-loops-return-on-an-in-band-gate-before-a-definite-one.md`
   (lists the two deleted gates). Likely; I would also look through
   `work/pcert/` and `work/germ/` for `frame_defect`.
8. **"A few units of roundoff"** in the rewritten frame paragraph of
   `EnvelopeStatement::MapResidualClosedForm`, for a bound that is 32.
   A claim resting on a measurement with no size at the claim site
   (Q6); M1 is where that size matters. Likely.
9. **`frame_moved` keeps its name** in `envelope_lemma_fuzz.rs` while
   its doc now says it turns the chart. Unsure.
10. **`chart_in_frame`** has one caller left (`limb2_twin`) and a doc
    saying so. Unsure it should stay a function.

## Rubric

- **Idiom and structure: 4.** The deletion is clean and total at its
  named sites (275 lines of `rounding` and its exact kit gone, two dead
  gates gone with their roster and audit rows); the residue is naming
  (`twin`) and the hand-normalizing readers.
- **Test quality: 2.** The rows deleted were the ones that measured the
  thing (`a_composed_frames_rounding_is_charged_at_a_large_radius`
  compared an envelope with an exact residual). What replaced them
  passes on the base (m3) or under every mutant (m4), and no row states
  how far an `f64` envelope may now stand under the truth.
- **Doc and comment honesty: 3.** The provenance claim is right and the
  per-site account is accurate; the soundness paragraph over-claims
  (m6), and a dozen comments still describe the squared frame.

## Executed, and read

Executed:
- Pcurve probe, base and head, ε 1e-9 and 1e-12: 2,304 cases × 2 lanes
  × 2 trees × 2 ε, each scored against the 50-digit oracle.
- Long-lever probe, base and head, ε 1e-12 and 2e-13: 480 cases × 2
  lanes.
- Circle against sphere near grazing, base and head, two ε: 3,264 cases.
- Enclosure check: 300 lifted frames, 2,700 entries; widths on the base
  against `square()`.
- `check_rigid` at its charge's edge: 280,000 matrices.
- Three mutants on the head, each over five restated rows at two ε, plus
  `geom-core` `mint_rows` and `geom` `frame::`; a control run first.
- The head's far-origin row on the base.
- Both census reds on the base; `bare-rounding-allowlist.sh`;
  `work.py lint` (ok).
- `git show 84e9dd4672`, the PRs' REST records.

Read only: C4, C5, C8, the lemma's arms beyond `incidence` and the
meters, the sweep and topo rows, the hosted logs (through a helper's
extraction, spot-checked by the two local reproductions). Not done:
cone and torus sections with tilted seams base against head; a replay
of the square-search seed; the suites at large.
