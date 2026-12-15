# Delta read of PR 9006's fix pass (`squaring-cross-form`)

Frozen head `1ea6c25b5352c9ea08311c76ccd0c4c088fb7efa` (the checkout was
that sha). The first review read `e17380004c`. The fix pass is five
commits: `666060d6b`, `f700f3053`, `87f088fdc`, `2afe39b9b` and
`10adf70a4`, plus two merges of main (`7fd5c83d0`, `1ea6c25b5`).
Read first: the first review in full
(`oneround/review-squaring-cross-form-4706e42e:review/PR-9006/report.md`),
the fix list (`briefs/squaring-cross-form-fix-1.md`) and the PR body.
PR 9031, which is stacked on this branch, is not reviewed here.

## VERDICT: MERGEABLE-AFTER

All four reds are green, on the hosted run and locally. The admission
claim is now true as written, and its valid side is measured; I re-took
that measurement independently. The parallel-pair defect is filed. The
lifted row compiles and goes red with the old form, and so does the
new enclosure row. No body that built on main refuses on the head.
Four small items remain, all documentation, and none blocks the code:

1. `crates/geom-core/src/real.rs:209`: `Witness`'s doc still opens with
   "**Two contracts read it, and that is the point**", then adds a
   paragraph saying a frame reads it too. Re-state the count, or say
   that the pin paragraph after it ("they cannot drift") covers only
   the two sym contracts and not the frame's reading.
2. PR body, Pattern 2: `topo/src/boolean/section_cert/cone_search.rs:300-301`
   (`lever`, `margin`) are scalar readings, not "a reference
   pre-projected, then squared by a mint". Re-file them. Their verdict
   (no seam) stands.
3. `crates/sweep/tests/bool3_torus_doors.rs:778`: the belly allowance is
   narrowed to the crossing fixture, but within that fixture it is
   still a whole predicate name. Either say in the row why a name is the
   right grain there, or narrow it to the reading's value (`0.7`).
4. The filed row's body carries no `file:line` citations (the fix list
   asked for the finding's citations; `entities.rs:617, 661, 2772`,
   `recognize.rs:392, 594`, `recognize_curve.rs:653`, `adopt.rs:611` and
   `snap.rs:896` are in the first review).

## Per finding / item

| # | Item | State | Confidence |
|---|---|---|---|
| 1 / M1 | `step-import/src/recognize.rs` `decided_frame_rows::a_recognized_frame_keeps_the_doors_bits_and_refuses_a_seam_along_its_axis` | FIXED (`666060d6b`: fixtures moved to exact axes `ẑ`, `−x̂` at `3·`; doc says a tilted axis's multiple is admitted and names the filed row). Green locally at default ε, 1e-6 and 1e-12, and in the hosted run at all three. | sure |
| 2 / M2 | `geom-core/src/linalg/rigid_motion.rs:181` rustdoc link to the `#[cfg(test)]` `MINT_UNITS` | FIXED (`666060d6b`: named in code font, not linked). Hosted lint step 17 green; local `cargo doc -p geom-core` with `-D warnings` (private-link lint allowed, as the gate allows it) finishes clean. | sure |
| 3 / M3 | `sweep/tests/section_end_poses.rs` `a_section_ends_own_rounding_is_a_kernel_limitation` at ε 1e-12 | FIXED. Re-pinned (`JUNCTION_OPEN` 2 → 3, `MAP_RESIDUAL`'s second pose swapped), and the body gives the three base/head pairs, each a refusal on both sides: end refusal → `pcurve_map_residual`; end refusal → `props_chart_junction_open`; `pcurve_map_residual` → end refusal (`carrier_endpoint_start`). Green locally at 1e-12, and in the hosted run at 1e-6 and 1e-12. That each was a refusal on main I read from the base pin's structure (base `JUNCTION_OPEN` and `MAP_RESIDUAL` lists; every other `AXIAL` pose refuses at its end) and did not re-run on main. | sure on head; likely on the base side |
| 3b / M3b | `demos/tour/tests/skinned.rs` station ceiling | FIXED, with the ceiling re-derived: `1e-15` → `4e-15`, as 32u (the mint invariant) plus "a few u" each for the turn's landing and the tangent's normalization. The measured value is 9.3u against the ceiling's 36u. Green locally (`ci-tour` profile) and in the hosted `demos (tour + wild)` job. NOTE: only about 4u of the 36u is left for the two uncharged "few u" terms. | sure |
| 5 / M4 | Admission claim; least-band measurement; filed row; lifted row | FIXED. Body: "unchanged at the witness band, counted; at `Band::least` flips both ways (the table); the head's admitted frames are rotations". The step-import pin's doc states it too. Valid side: the body reports 631,000 non-parallel pairs with no flip. I re-took it independently (below): 159,910 pairs, no flip. FILED: `work/oneround/a-reference-along-its-axis-is-admitted-at-the-least-band-by-its-own-rounding.md`, P1, `refs: [9007]`, with the table, the two inputs, the seven doors and the acceptance written as prose (lint ok; no `file:line`, remaining item 4). Lifted: `mint_rows::what_the_least_band_admits_is_a_rotation`, compiled; red with the old form (below). | sure |
| 6 / m5 | Three docs stating the old formula | FIXED (`87f088fdc`: `squared`, `gram_schmidt`'s D9 order and `−0` reason, and the bit-for-bit row's doc). | sure |
| 7 / m6, n14 | `Interval` and `−0` claims | FIXED in the body ("every `Interval` frame stated by certified points" moves; "for references with no `−0`, 6 of 320"; "a zero component *of the seam*" in `square_part`'s doc). | sure |
| 8 / m7 | `FLAT_IMAGE_ULPS` 104 → 132 | FIXED by explanation: the moved term (focal envelope remainder, `2.5e-14` → `5.7e-14` m at the third pose) is named in the constant's doc and in the body. I read this and did not instrument it. | likely |
| 9 / m8 | `KEPT_TORUS` 19 → 28 | FIXED. The nine are named (`v0`, `v1` legs: one frame refuses at `curve_face_pose_plane_offset` where another answers), and the row now asserts that no frame answers against another (`torus_region.rs`, the `answers` assert can go red). | sure (the assert); likely (the nine) |
| 10 / m9 | Belly allowance | PARTLY: narrowed to the crossing fixture, still by predicate name within it. Remaining item 3. | sure |
| 11 / m10, m11 | The sweep | MOSTLY DONE. Pattern 2 is run, and I reproduce the body's 124 `let` matches. The 30 production hits each carry a disposition, and `reject_from` and `perp_unit` are named. The three misfiled dispositions are re-filed (`pcurve_cache.rs:7419`, `recognize.rs:615`, `chart.rs:57`). The body counts 30 hits outside test modules where the fix list counted 80 outside test-named files: a different count, which it states. One new misfiling: remaining item 2. | sure |
| 12 / S1, S3 | `square_part` beside `Vec3::reject_from`; the `Witness` reader | FIXED at the site (`square_part`'s doc names `reject_from` and why it does without the division). `Witness` names the frame reader, but its opening sentence still says two (remaining item 1). | sure |
| 13 / n12, n15, S2, S4, S6 | `mint_rows` | FIXED. The bound is derived in the module docs (Gram charge 35u → column under `√3·35u/2 = 30.3u`), so the chain row cannot flake past 32u. The stale "2.0u" is gone. `spun_onto` is drawn. The hand-spelling row no longer copies the seam. A static witness row `the_decided_mints_admit_written_pairs_within_the_bound` covers the decided mints' `Ok` arms; the sweep's arms themselves are still uncounted, but the witness was the option the list gave. The enclosure row kills M5 where the choice is made. | sure |
| 14 | Pin count | FIXED: 13 listed, by crate (the twelve plus the torus pose below). | sure |
| Your call | Header sentence, running histories, premise floor, rk probe | Each is stated in the body; the header is rewritten as the derivation and the doubled `//!` is gone. | sure |

## The first review's MAJORs re-run on the frozen head

- M1: `cargo nextest run -p step-import --lib decided_frame_rows` at ε
  unset, 1e-6, 1e-12: `Compiling step-import`; 1 passed each time.
- M2: `RUSTDOCFLAGS="-D warnings -A rustdoc::private-intra-doc-links" cargo doc -p geom-core --no-deps --all-features`: clean.
- M3: `CAD_TOLERANCE_EPS=1e-12 cargo nextest run -p sweep --test all -E 'test(=section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation)'`: `Compiling sweep`; 1 passed.
- M3b: `cd demos/tour && cargo nextest run --cargo-profile ci-tour --profile ci -E 'test(/skinned::start_frame/)'`: `Compiling demo-tour`; 2 passed.
- M4: mutants on `square_part` (`rigid_motion.rs:1410-1411`), with
  `cargo nextest run -p geom-core --lib mint_rows rigid_motion::tests`
  (29 rows):
  - M1 (old form `x − a(a·x)` at `f64`): 4 red. These are
    `what_the_least_band_admits_is_a_rotation`,
    `the_squaring_mints_store_a_rotation_at_every_width`,
    `the_decided_mints_admit_written_pairs_within_the_bound` and
    `every_mint_stores_a_rotation_within_its_bound`.
  - M5 (cross form at `Interval`): 1 red,
    `at_an_enclosure_the_seam_is_squared_as_the_difference`. This
    mutant survived the first review.
  - Unmutated: 29 passed.

## The valid side at `Band::least`, re-taken

I appended a probe module to `rigid_motion.rs`; it is not committed and
was reverted after the run. It draws four axis families (unit; printed
to 6 digits; printed to 15; one zero component), 20,000 axes each, and
a reference `k·axis + k·w·p`, with `p` a unit vector square to the
normalized axis, `w` log-uniform on `[1e-15, 1e-8]` and `k ∈ {1, 3}`.
Each pair goes through `from_axis_and_reference` and `gram_schmidt` at
`Band::least`, and the decisions are hashed. I ran it twice: on the
head, and on the head with `square_part`'s `f64` arm restored to the old
form, which is the only semantic change at a point scalar.

```
== head      DELTA ok 159910 err 0 gs_ok 159910 hash fa6914529fc87ff7
== old form  DELTA ok 159910 err 0 gs_ok 159910 hash fa6914529fc87ff7
```

No valid pair flips. This matches the body's 631,000. The probe calls
two doors. The importer's seven decide through those two at the same
band, which the first review found to give identical counts.

## New from the delta

**MINOR a. `crates/geom-core/src/real.rs:209-222`, `Witness`: the premise sentence is now stale.** BY-INSPECTION, sure. "Two contracts read it, and that is the point … they read one marker rather than two roster copies" is followed by "A frame reads it too", which names `map_scalar`, `measured_frame` and `square_part`. The pin paragraph after it ("That they cannot drift is a property of the PIN") pins the two sym contracts only. The frame's reading is a different question that happens to split the same way, and nothing pins that it keeps doing so. (Q4.)

**MINOR b. PR body, Pattern 2: `cone_search.rs:300-301` misfiled.** BY-INSPECTION, sure. `let lever = (p0 - k.apex).dot(n).abs() + …` and `let margin = (n.dot(k.a).abs() - s) * lever` are scalars. They are filed as "a reference pre-projected, then squared by a mint". This is the class of error the fix closed in m11, so I suspect the dispositions were assigned by pattern rather than read one by one. The verdict (no seam) holds for both.

**NOTE c. `crates/sweep/tests/section_end_poses.rs:786-794` (`f700f3053`): a thirteenth moved pin, now disclosed.** BY-INSPECTION, likely. At pose `h = 0` the torus row now also accepts `JoinError::RingHoming` reading `point_in_loop_plane`. The body says main escalates the same pose as `SquareToAxis` and that the face sits exactly on the band's zero (a millionth inside builds). This moves a refusal to another refusal, not a newly refusing body. The allowance is narrow: one pose, one error, one predicate. I did not run this pose on main. The hosted slow set ran the row green on the head (38.7 s).

**NOTE d. `rigid_motion.rs` `at_an_enclosure_the_seam_is_squared_as_the_difference`** compares `square_part` against the same expression written again (`xi − ai·(ai·xi)`), the shape S2 objected to. As a pin of which form is chosen it does its job, since it is red under M5. It would not catch an error inside the difference form itself. unsure that it matters.

**NOTE e. `crates/topo/src/torus_region.rs`** prints every disagreeing query on every run (`println!` in the loop), not only on a failure as the body says. Cosmetic. sure.

No door is added to `geom_core::running`. The new numeric claims (the
30.3u derivation, the 4e-15 ceiling) are bounds stated over the reals
and held by test rows; none is a rounding bound read at `f64` by
production code. Not one of the new assertions is vacuous: each row
I mutated went red, and `what_the_least_band_admits_is_a_rotation`
carries its own `seen > 0` floor.

## Valid bodies that change

At `Band::least`, parallel-in-intent pairs flip both ways. They are
invalid input, the body now states it, and it is filed. Valid
non-parallel pairs do not flip (measured above). The three ε 1e-12
`section_end_poses` poses and the torus `h = 0` pose move from one
refusal to another. I found no class that built on main and refuses on
the head, so nothing goes to Ev under the 2026-12-12 rule.

## Style (over the delta)

Questions exercised:
- Q1, parallel roles: `square_part` against `reject_from` is now
  explained at the site; the delta adds no new duplicate.
- Q2, a comment doing the code's work: the belly allowance is still
  justified in prose (item 3).
- Q3, can it fail: I mutated every new geom-core row; `KEPT_TORUS`'s
  new assert can fail; NOTE d.
- Q4, a premise invalidated: MINOR a.
- Q5, promises: the "red with the old form" claims hold (checked); the
  static witness does what its doc says.
- Q6, deviations: the torus `h = 0` allowance (NOTE c) and the tour
  ceiling (re-derived, thin margin).
- Q7, how I'd have done it: I would have split the `Witness` question
  rather than adding a third meaning in prose. Taste.
- Q8, the whole file: I did not read `rigid_motion.rs` (6,160 lines)
  end to end. I read its module header (1-310), `square_part` and its
  neighbours (1280-1420), `gram_schmidt`'s doc and body (2040-2110), and
  `mint_rows` whole (5760-6165). The other files the delta touched I
  read at the hunks and their surrounding functions.

## The hosted run on the frozen head

CI run 48907154855 (pull_request); the `closure` and `merge ref` runs
are also green.
- `change filter`: green.
- `lint (fmt, clippy, gates)`: steps 3-17 green, including 12 gates,
  15 rustfmt, 16 clippy and 17 rustdoc (M2 fixed).
- `test (kernel)`: all steps green.
  - Step 13 default ε: 12,382 passed. `decided_frame_rows` passes.
  - Step 15 ε 1e-6 and 1e-12: 11,028 passed at each. `decided_frame_rows`
    and `a_section_ends_own_rounding_is_a_kernel_limitation` pass at
    both.
  - Step 16, the slow set: skipped by design.
  - Step 17 doc-tests and step 18: green.
- `test (app)`: green.
- `slow set (the tests this diff adds or edits)`: 10 run, 10 passed.
  These include the chain row, `a_torus_section_read_square…` (38.7 s),
  the two `torus_region` patch rows and the editor-core r2 probe.
- `demos (tour + wild)`: fmt and clippy green; tour suite 98 run, 98
  passed, including `skinned::start_frame::every_tube_station…`.
- `demos (tour walk at eps 1e-12)`: green.
- `corrupt input`, `mesh budget meter`: green.
- Skipped by the filter: tools, python suite, viewer feature, sym
  instrument, interval, freecad fixtures.
- `gate ok`: green.

No reds to attribute.

## Executed, and read only

Executed:
- The M1–M3b rows on the frozen head, as listed above. Each run had its
  own `CARGO_TARGET_DIR` (`/home/user/delta-target`, and
  `/home/user/delta-target-tour` for the tour), and each showed a
  `Compiling` line for the crate under test.
- Two mutants of `square_part` over the 29 geom-core rows.
- The least-band valid-pair probe, on the head and with the old form.
- The Pattern 2 regex: 265 lines, 124 `let` matches.
- `scripts/work.py lint`: ok.
- The hosted run's job records, and the logs of the kernel, slow-set
  and demos jobs.

Read only:
- The `FLAT_IMAGE_ULPS` term attribution.
- The nine `KEPT_TORUS` queries.
- The base-side readings of the three ε 1e-12 poses and of the torus
  `h = 0` pose (taken from the pins and the body).
- The 30.3u derivation, checked by hand.
- The Pattern 1 dispositions, beyond a spot check.
