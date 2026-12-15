# Delta read of PR 9005 (`sine-pose`), fix pass 1

Frozen head `9fd17fadb29b804d282a9d405996e2f7f8b968f1`. My checkout was that sha.
First review read `b88ff13976`. The report is `review/PR-9005/report.md` on
`oneround/review-sine-pose-c1d82cf9`. The fix list is `briefs/sine-pose-fix-1.md`.
The delta is the lane's four commits: `a17a79bdb5`, `685ab8a632`, `8b20d92726`
and `308a9dcae1`. The rest is main merged in.

## VERDICT: MERGEABLE-AFTER

What is left is small and written down below:

1. **Correct the body's count of the class.** It says "All 16", but its own
   table adds up to 13. It also says the class has "none on the cone wall".
   On the head, every one of family G's 70 cone-wall splits refuses at 1e-9,
   so that grid cannot show an `Ok→Err` there (N1). Say so, or give the cone
   rows a wall that builds.
2. **Rows to clear before landing.** Every hosted red is main's. The closure
   red goes away once `origin/main` (42fc0310e3f) is merged (see the run
   section).

These are the orchestrator's call, not blocking:
- the Boolean's tangency still does not use the word "tangent" (fix 3; the
  lane disclosed this with its reason);
- no row reaches the new `section_cone_pair_axes` arm (D4, N2).

## Per item

| Item | State | Evidence | Conf. |
|---|---|---|---|
| M2 / Fix 1: lever unpinned | **FIXED** | Mutant `Margin::of(sine)` is red in `vertex_section::tests::a_sines_pose_reads_its_reach_either_way` (reach `[100,140]` and `[0.01,0.014]`) and in `a_sections_sine_is_posed_at_the_walls_reach` (r 100). | sure |
| M2 / Fix 1: pose on the first face only | **FIXED (unit row)** | Mutant red in `every_entered_faces_sine_is_posed`, which reads `least_posed` with synthetic face keys. The geometric two-face body was not built; the body discloses this. | sure |
| M3 / Fix 2: rounded cosines | **FIXED** | Mutant `cos_diff = c1 − c2` is red in `intersect::apex_fan_rows::near_coaxial_fans_stay_on_both_cones` and in `fan::rows::near_coaxial_fans_meet_wherever_their_axes_stand_apart_across_the_grid`. Tilts 1e-14 and 1e-15 are dropped (now `3..=12`). The fan grid tilts out of the x–y plane, and its apertures are half the tilt apart. | sure |
| M1 / D1: class re-measured and stated whole | **FIXED, with a count slip** | Stated by its condition (`ε < |miss|/sin ψ < Kε`), over nine ε. I re-ran family G at 1e-9 on the head: 25 `SliverSection{vertex_section_side}`, every reading between 1.03ε and 9.41ε, none outside the band. Witnesses (2.2, 1e-5, 175 / 270) refuse at 1.377ε / 1.145ε. The slips are N1. | likely |
| M1 / D2: the PR 4812 sentence | **FIXED** | It has its own paragraph in the body: what it said, the provenance (`efa3830bc7`), what replaces it, and that Ev has been told. | sure |
| m4 / D3: `skew` | **FIXED** | `skew` and `vertex_section_side_straddle` are gone (grep). The reading is `plane_offset(plane.origin, unit, at)` with the table's normal. The door's normal gives only the sign (`vertex_section.rs:237–239`). No bound is held at `f64`. | sure |
| m5 / D4: third caller divides unposed | **FIXED (by type)** | `cone_cone_apex_meeting` takes `ApartAxes`. Outside `geom-brep`, the only constructors are `ApartAxes::posed` and the `test-support` `fixture`. All three callers pose under their own name (`bool_fans_coaxial`, `bool_join_apex_coaxial`, `section_cone_pair_axes`). No row reaches the new arm (N2). | sure |
| m6 / Fix 3: refusal words | **FIXED at the split, PARTLY at the Boolean** | There are three variants now: `Section`, `Tangent{face,kind}` and `TangencyUndecided`. The split gives `TangencyUnsupported` and a "tangent" subject. The Boolean gives `CurvedBooleanUnsupported{kind}`, which does not say "tangent" (disclosed, with the public-enum reason). The `VERTEX_SECTION_SINE` doc says metres. `SliverSection` now renders `diag.ending`, so the tolerance is offered. | likely |
| m7 / Fix 4: weakened rows | **FIXED** | The far-stated row again asserts "default band, ψ 3e-4 builds", and accepts only `Join` or `Finish` past the reading. The saddle row asserts `CurvedBooleanUnsupported{Torus}` with a Zero sine verdict, and at 30ε `GermSectionUnbuilt{Torus,Plane}` with every sine Positive. The touching-plane row is back to main's form. The witnesses are pinned in `a_far_stated_planes_in_band_reading_refuses_on_its_section`. All pass on the head. | sure |
| m8 / Fix 5: thin far wall | **FILED** | `site-rounding-charges-owed-a-re-posing` has a section measured through the kernel (r 1e-2, L 500: 18%). | sure |
| n11 / Fix 6: `√(1−c²)` sites | **FILED** | Four rows exist (`shared-row-crossing-…`, `one-sided-polish-window-…`, `a-cone-partners-sine-…`, `ruled-pivot-levers-cosine-…`). `circle_torus.rs:695` is disposed of as U3b's. `work.py lint` is ok. | sure |
| n9, n10, n12, n13 / Fix 7: body notes | **FIXED** | The four reds are listed with their rows, and the bases are named (`0b4ea1f793`, `f414657b26`). The `pcurve_cache` caller is named. On interval: an `Interval` row (`the_meeting_at_interval_encloses_its_rulings`, green here) plus the meter's Interval readings. The CI `interval` job is explained as not the kernel's lanes. | likely |
| Fix 8: style | **FIXED** | The battery is committed as `#[ignore]` with its run command. `on_both` reads `geom_brep::apex_ruling_miss`, so the check has one home. `bool_join_apex_coaxial` is the second name. `axes_apart` is gone and the pose is returned. | sure |
| YOUR CALLs | **answered** | Types (`ApartSine`, `ApartAxes`). `Reach` stays `ClassificationInvariant`, with the finished-gate reason. `read_kind` is unchanged. | sure |

## The first review's demonstrations, re-run on the frozen head

I planted all three survivors under one build, gated by the environment, and
ran the touched rows (40 tests, default ε):

```text
DELTA_MUT=none   39 passed, 1 failed  (a_vertex_on_a_grazing_plane::the_boolean_reads_a_grazing_vertex_against_its_section, main's)
DELTA_MUT=lever  red: a_sections_sine_is_posed_at_the_walls_reach, a_sines_pose_reads_its_reach_either_way
DELTA_MUT=first  red: every_entered_faces_sine_is_posed
DELTA_MUT=cos    red: near_coaxial_fans_stay_on_both_cones, near_coaxial_fans_meet_wherever_their_axes_stand_apart_across_the_grid
```

The patch I applied (then reverted):

```diff
-            |arm| Margin::levered(sine, arm),
+            |arm| if std::env::var("DELTA_MUT").as_deref() == Ok("lever") { Margin::of(sine) } else { Margin::levered(sine, arm) },
-    for (face, sine, reach) in read {
+    for (i, (face, sine, reach)) in read.into_iter().enumerate() {
+        if i > 0 && std::env::var("DELTA_MUT").as_deref() == Ok("first") {
+            let sine = ApartSine(sine);
+            least = Some(least.map_or(sine, |l| l.least(sine)));
+            continue;
+        }
-    let cos_diff = two * ((alpha1 + alpha2) / two).sin() * ((alpha2 - alpha1) / two).sin();
+    let cos_diff = if std::env::var("DELTA_MUT").as_deref() == Ok("cos") { c1 - c2 } else { two * ((alpha1 + alpha2) / two).sin() * ((alpha2 - alpha1) / two).sin() };
```

I did not re-run the first review's 330-body probe base against head. I
re-ran the lane's own family G on the head at 1e-9 (above).

## New findings from the delta

**N1 (MINOR, DEMONSTRATED in part): the body's statement of the class
miscounts, and its cone-wall leg cannot see an `Ok→Err`.**
- **The count.** The body says "All 16 are cylinder walls". Its table gives
  3+3+3+3+1 = 13.
- **The cone wall.** Family G's cone wall refuses everywhere on the head at
  1e-9: 50 `Join:OpenConicChord` and 20 `SliverSector:enters_material` out of
  70. So "none on the cone wall" is not evidence about the class there.
- **The origin grid.** G's `l` grid is {0, 1, 10, 30, 100, 175, 270, 400, 700,
  1000}. It drops the first review's 125 and 150. That is why G finds 3 at
  1e-9 where the review found 4 (φ 0.7 ψ 1e-5 l 150). The defining condition
  is still right. Only the per-ε counts are the grid's.
- **Command.** `BATTERY_ONLY=G BATTERY_OUT=g9.tsv CAD_TOLERANCE_EPS=1e-9 cargo
  nextest run --profile ci -p sweep --test all --run-ignored only -E
  'test(sine_pose_battery)'`, then a count of outcomes by family.
- **Confidence.** Sure on the count and on the head's cone outcomes. Unsure
  whether base built any cone body, since I did not build base.

**N2 (NOTE, BY-INSPECTION): the new `section_cone_pair_axes` arm is unrowed.**
`section_cert.rs:1257–1263` maps `Coaxial | Err` to `Section::Tangent(AXES)`.
No test names `section_cone_pair_axes` (grep over `crates`). The type proves the
division cannot be reached unposed, which is what D4 asked. The refusal arm
itself is unpinned. Confidence: sure.

**N3 (NOTE, BY-INSPECTION): a valid class newly refusing because of the delta.**
I found none. Two things changed against `b88ff13976`:
- `skew` removed: a straddle could only refuse, so removing it can only decide;
- the tangency re-mapped: refusal to refusal.

The lane's families A–G show base against head `Err→Ok` 0, with `Ok→Err` only
in the stated class. My 1e-9 G run agrees on the head side. Confidence: likely.

## Style

I exercised Q1, Q2, Q3, Q4, Q5, Q6, Q7 and Q8 on the delta.

- **Q7 / Q5** `vertex_section.rs:302` `struct ApartSine<T>(T)`. The body says
  "Skipping the pose is no longer a deleted line but a type error". That holds
  outside the module only. Inside it, `ApartSine(sine)` constructs one
  unposed, and my `first` mutant does exactly that and compiles. `ApartAxes`
  (private fields, `pub` in `geom-brep`) does hold across crates. **sure.**
- **Q1** `intersect.rs:2408–2447` `apex_ruling_miss`. The reference forms
  `cos α₁ − cos α₂` by the same product-of-sines identity, and
  `s·δ/(‖a₁‖+‖a₂‖)` by the same re-posing as the formula under test. It kills
  the rounded-cosine mutant. Its `on_sum` leg is independent. A defect common
  to both derivations would pass the azimuth leg. **unsure** that it matters.
- **Q3** `a_far_stated_planes_in_band_reading_refuses_on_its_section` reads
  nothing at any ε but 1e-9 and 1e-12, so it is vacuous on CI's 1e-6 leg. Its
  1e-12 witnesses refuse on both trees (D1 counts 0 at 1e-12), so they pin
  the in-band refusal, not the class. The doc says this. **sure.**
- **Q3** The cone leg of family G (N1): a grid leg every body of which
  refuses before the reading is a premise that excludes the failing mode.
  **sure** (on the head).
- **Q6** The meter's table is still measured on `b88ff13976` with an
  uncommitted patch. The body says why it was not re-run (the refusal mapping
  and `skew` are pinned or measured otherwise). That is acceptable as a stated
  reason, but it sits in the body, not at a claim site. **likely.**
- **Q7** `section_cert.rs:1262` folds `Err(_)` (an escalation) into
  `Section::Tangent(AXES)`. This matches the file's own `sign_as → None →
  Tangent` convention, but it is a different shape from the other two
  callers, which escalate typed. **unsure.**
- **Q7** `reduce.rs:806` sends `TangencyUndecided` to
  `Coincide::VertexOnSection`, while `decision_words` gives
  `VERTEX_SECTION_SINE` its own tangency subject. There are two subjects for
  one refusal, depending on which the renderer reads. **unsure.**
- **Q4** `FaceReach::Below` is gone with its split mapping. Its target
  `FaceReachUnread` keeps a producer in `parallel_face.rs:147`, so the variant
  is not orphaned. No finding. **sure.**
- **Q8** I read `vertex_section.rs` (754 lines) end to end. It is the largest
  file whose substance the delta changed. The largest file touched is
  `boolean/mod.rs` (11,572 lines, 6 changed lines), which I did not read whole.
  The module doc matches the code. `read_kind`'s doc is still about twice its
  body, and the lane chose to keep it. **sure.**

## The hosted run on `9fd17fadb2`

**CI 48912218238.**
- Green: `test (kernel)`, `lint`, `mesh budget meter`, `corrupt input`.
- `slow set` step 11 red, 3 of 65:
  - `the_boolean_reads_a_grazing_vertex_against_its_section` (`ClassificationInvariant`, "a line whose ends straddle…");
  - `every_withdrawn_tolerance_stays_withdrawn`;
  - `the_square_wall_arm_agrees_with_the_traced_section`.
- These are the same three as the first review's n9, and they are red on base.
  The body's "Reds met" names their rows:
  `main-red-three-sweep-slow-rows-no-open-row-holds-at-7e8131eb` and
  `main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed`.
  `every_withdrawn_tolerance_stays_withdrawn` is listed as red on the merge
  base.
- Locally, the first one is red on the unmutated head too.
- `gate ok` is red because of these.
- `interval`, `demos` and `python` were skipped by the change filter.

**closure 48912218258.** Step 13 red, 1 of 6751:
`pncad::all the_north_star_audit_has_a_row_for_every_tour_stop`. This is main's
clevis audit red, fixed on main by `42fc0310e3f`, which is **not** an ancestor
of the head (checked with `merge-base --is-ancestor`). Merging `origin/main`
clears it.

No red is the PR's.

## What I executed and what I only read

**Executed:**
- a build of `geom`, `geom-brep`, `topo` and `sweep` at the frozen head, with
  `CARGO_TARGET_DIR` in my own scratch (`Compiling topo`, `geom-brep` and
  `sweep` seen);
- the 40 touched rows on the head;
- the three mutants, under one rebuild;
- family G at 1e-9 on the head (210 splits);
- `work.py lint`;
- the run's job and step records, and the logs of both red jobs.

**Read only:**
- the delta of `fan.rs`, `join.rs`, `section_cert.rs`, `reduce.rs`, `mod.rs`,
  `splitting/{mod,classify}.rs`, the gate lists, the five filed rows, the
  battery's source and the PR body.

**Not done:**
- base builds;
- the first review's 330-body probe;
- the whole fast set under each mutant;
- any ε but the default for the rows.
