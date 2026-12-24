# Review of PR 10437

**Verdict: APPROVE-WITH-FIXES.** I found no cover that misses a point of its face, and no wrong side. The fixes are a false doc sentence, a cache keyed by position, and stale tracker text. The gate has not run on this head (draft: every job skipped, `gate ok` is vacuous), so the verdict rests on the body's local runs and mine.

Frozen head `f02b64396c0`, merge base `f4e095300d3`. `origin/main` has since moved to `94615570618`; nothing was re-run on a fresh merge.

## Findings

1. **MINOR, DEMONSTRATED, sure. "A harmonic image's box is exact" is false** (`crates/topo/src/cover/stretches.rs:189-199`, `StepRead::spanned`). `Pcurve::chart_box` for a harmonic image is chord ± `M·h²/8` met with `±M` (`geom-brep/src/pcurve_cache.rs:1372-1432`).
   - Probe `harmonic_window`: `(t, cos t)` over `(-1, 1)` has true `v ∈ [0.5403, 1]`; `spanned` reads `v_min = 0.0403`.
   - With the shortcut off (`ZZ_MUT=11`) the same image reads `[0.5403, 1]` exactly, and every row I ran stays green.
   - Sound, since it is an enclosure. It is exact only for the channels a sphere, torus or spindle window actually reads (angle, constant, linear).
2. **MINOR, BY-INSPECTION, likely. `separating::apart`'s cache is keyed by slot, not by face** (`crates/topo/src/separating.rs:257-263`). Slot 1 is "anything that is not `x`'s face". It is correct today because `apart_along` hands `span_by` exactly `[xi]` and `[yi]`. `span_by` takes any list of items, so a second face on one side would silently get the first one's cover: a wrong cover in a pruning reader. Nothing enforces the one-item premise.
3. **NOTE, DEMONSTRATED, sure. The new image reading is not uniformly tighter than the old 16-box one.** Per image, the uncut `spanned` against the old boxes, on 709 projected images from random plane cuts: latitude excess tighter on 491, the same on 54, looser on 164 (max 0.0141 rad, 95 over 1e-3).
   - `TURN_ROOM` is absolute: a rim whose latitude varies by 0.0074 rad is read 0.0119 past itself (case 310).
   - Every such face in my runs carried a strut, so it had no window before and none got looser. A seamless tilted rim (`latitude_window`, uncut stretches) could; I did not build one, so the body's "None got looser" is not settled for that shape.
4. **NOTE, DEMONSTRATED, sure. Two soundness-relevant constants are pinned only loosely by the rows.**
   - `ZZ_MUT=4` (`Stretch::window`'s overshoot at a quarter, `stretches.rs:101`) is green on all 88 `topo` `cover::`/`separating`/`boxes::` rows and on the PR's five sweep rows. A parabolic turn overshoots by exactly `min(a, b)·dt/4`, so the bound is about four times loose on smooth images and no row can tell.
   - `ZZ_MUT=13` (slack halved) is green everywhere too; the body's "a quarter: red" stands, so the rows pin the slack between a quarter and a half.
5. **NOTE, DEMONSTRATED, sure. The sweep rows are blind to the window arithmetic.** `ZZ_MUT=3` (`spanned` returns only the stretch ends' hull) is green on all five PR sweep rows. Only `a_tilted_circles_window_holds_it` goes red. The misses fall between the 17 samples per edge.
6. **NOTE, BY-INSPECTION, sure. The closing gap contributes nothing on a real loop** (`stretches.rs:328-336`). `about` is the first corner's `v` and the exit has that `v`, so the term is zero whenever the loop closes in `v`. `ZZ_MUT=2` (gap dropped) is green everywhere. It matters only for the unit rows' chord closures and for a second loop whose closing step is a polar run.
7. **NOTE, BY-INSPECTION, likely. The sign is decided with no margin against the row allowance.** Rounding cannot flip it for a buildable face: terms scale with the loop, since `v` is read about a corner and `u` enters as differences, so a flip needs a width below 1e-16 of the length. But images stand up to the band off their edges, and a loop thinner than that could read either side. `chart_region.rs:3338-3391` decides the same question with a `2A/P` margin at the band. I could not build such a face.
8. **NOTE, sure. Stale text:** `work/boxes/plan.md:21-25` still names `sphere-operand-box-is-the-whole-ball` and `cover::signed_area` as the one shape left; `stretches.rs:134` says "None" of a `Vec` field; `cover.rs:2189` says the outer area "is not positive" where it may also be undecided (the conclusion stands).

## Claims

1. **Held**, as far as probed. About 4,000 sphere and torus faces from random booleans at `f64`, each with 97 samples per edge plus interior draws against `face_cover`: zero misses.
   - Planes: 852 + 601 bodies at ε 1e-9, 300 at 1e-6, 337 at 1e-12. One to three cuts, any tilt, turn and offset, both sides, circles 1e-7 to 1e-2 from a pole, radii 0.01 to 100, random poses.
   - Balls cut by balls: 414 + 121 bodies, 1,216 faces, 62 ringed.
   - Rings: 13 bodies, 18 spiric images. Torus booleans take up to 110 s each in a dev build, on the pseudo-old reading as well.
   - Not reached: lemon and apple cuts (nearly all refuse, `CurvedPairUnsupported`), a seamless tilted rim, a Villarceau edge, `Interval` at face level beyond the PR's rows.
2. **Held.** Rederived: `P − P₀ = s·r̄` with `r̄` in the box by convexity; `|r × r′| ≤ |m_u|ΔV + |m_v|ΔU + ΔUΔV/2`; the integral is at most `w·dt²/2`. The `Interval` form encloses the true box's middle and widths. Probed on every rated image at ten dyadic levels: no area past its slack.
3. **Held for soundness; "exact" broken** (finding 1). The true overshoot is `ab/(a+b)·dt ≤ min(a, b)·dt`. The box intersection and the early return are sound. No stretch window missed a sample by more than 1e-11.
4. **Held.** Mean rates over sub-stretches lay inside `rate_box` on every real projected, harmonic and spiric image. geom-brep's `rate_rows` already ask the same property. Focal sections: by inspection only.
5. **Held.** `area_sense` agreed with a dense numeric area on every decided loop, and gave the same answer begun at each step. Joints off a pole stayed within tolerance.
6. **Held at `f64` and `Interval`; duals by inspection** (every decision reads the value). An `Interval` unit probe on tilted circles 1e-6 to 0.9 off a pole: slack, windows and `spanned` enclose the `f64` image, and sides agree. See finding 7.
7. **Held.** Each round cuts at least the widest stretch, so the cutting ends; NaN widths end it. The budgets only loosen: `ZZ_MUT=9` (8 stretches) and `ZZ_MUT=14` (no halving) turn rows red for looseness. Typical read 0.1 ms (dev); worst observed 1.4 ms unloaded.
8. **Held** by inspection; the closure sees only `xi`'s and `yi`'s faces. `ZZ_MUT=6` (one shared slot) is caught by `a_pair_only_one_of_two_nearly_parallel_axes_parts_is_parted`. See finding 2.
9. **The named verdict is right; "no other moves" not settled** (suites not re-run). Probe `cap_pole`: both orders build; the cap's cover is `z ≥ 0.36`, the sliver's `z ≤ 0.3246`, the parts lie in `z ≥ 0.6` and `z ∈ [0.05, 0.25]`, and no sample misses. The other changed rows read correctly by inspection.
10. **Roughly confirmed, lower on my workload.** 150 ball-by-ball cases, dev build, same binary with the old side reading switched in (`ZZ_MUT=20`): 17.6 to 18.7 s against 15.9 to 16.9 s, about 10%, on a loaded machine.
    - Window reads: 22,397 for about 190 operations, some 118 an operation, costing 2.5 s against 1.2 s.
    - A simple recovery is a window read once per face per body; that removes nearly all of it, the pre-existing part included. Not built.
    - Leaving nets out is a reasonable call, reported and filed.
11. **Held, with finding 8.** Both closed rows are finished by this diff for their stated shapes; the two filed rows say what is left.
12. **Partly.** Beyond the body's table: green on everything I ran are mutants 2, 4, 11, 12, 13 and 16; 3 is green on the sweep rows only. Mutants 2, 12 and 16 are equivalent. Caught: 1 (gaps between images), 6, 7 (exit sign, by `a_seamless_zone_lies_between_its_two_rims`), 9, 14 and 20.

## Spec deviations

- **Reported:** nets left out (filed); a circle through a pole (filed); rows stand 1e-5 from the pole, not a few ε; the slack argument is neither of the spec's two leads (an improvement); the boolean comparison harness is not committed.
- **Silent:** the rectangle fold now reads every rated kind on every carrier (focal sections, arc rims), where the old `step` abandoned them. The body names spiric only, and no row holds a face with a focal edge.

## Rubric

- **Idiom and structure: 4.** A small module with one reading for side and window, but the window depends on cut state left behind by `area_sense`.
- **Test quality: 4.** Rows state what breaks them and most mutants die; the sweep rows cannot see window-level faults (findings 4 and 5).
- **Doc and comment honesty: 3.** The derivations are true; one stated fact is false (finding 1), with small stale spots.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only around `cover.rs`' window section.

- **(matters most) Q7, likely.** `stretches.rs:175-187, 318`; `cover.rs:1990, 2183-2199`. `area_sense` takes `&mut` and leaves its cuts in the loops, and `spanned` then reads whatever is there. The same image gets a different (sound) window through `bounded_chart_window`, `latitude_window` with turns ±1, and `window_over`. A read that mutates what the next read sees is a coupling by call order.
- **(matters most) Q7/Q1, sure.** `stretches.rs:198-214, 217-250, 348-386`. Four ways to read an image's window: the harmonic shortcut (looser on a curved channel, finding 1), 16 boxes for unrated images, rate halving to `TURN_ROOM`, and whatever `area_sense` cut. There are two cutting policies with separate budgets (256, 8, 8, 1/64). With the shortcut off no row changes.
- **(matters most) Q1, likely.** `chart_region.rs:3341-3391` (`loop_measures`, `orient`) and `loop_winding.rs` decide a loop's orientation by a shoelace with a perimeter margin at the band; `area_sense` decides it band-free. The tracker row on several readers lists neither. Class: readers of a loop's side; also look in `merge_faces.rs:1373` and `splitting/join.rs:1133`.
- **Q1, unsure.** `Stretch` (an image read by ends and rate: chord slack, monotone window) is pcurve analysis living in `topo::cover`. `chart_boundary` (`cover.rs:2100-2115`) still boxes 16 pieces by hand, as `spanned`'s unrated arm does (`stretches.rs:209-214`).
- **Q7, likely.** `separating.rs:257-263`: the closure works out which side it was called for by pointer equality. Handing the two covers in would need no inference (finding 2).
- **Q2, likely.** `stretches.rs:59-72, 289-317`: the proofs are true, and longer than their code. `area_sense`'s paragraph on "as many rounds as that distance has digits" is a behaviour claim nothing pins beyond one row at 1e-6.
- **Q3, sure.** `a_ball_cut_at_any_tilt_lies_in_its_cover` cannot go red for a window short by less than its sampling (finding 5).
- **Q5, sure.** `stretches.rs:134` and `:189-190` (findings 8 and 1).
- **Q6, sure.** The cost claim (17 to 22%) and the "none looser" table rest on a scratch harness not committed, with no register that takes them again.
- **Q4, sure.** `work/boxes/plan.md:21-25` (finding 8).
- **Q7, unsure.** `TURN_ROOM` is absolute where the image's own extent would be the natural scale (finding 3).

## Probe rows worth keeping

All on `boxes/tilted-circle-review-qhzmtw`, commit `9297ee5fee0`. It carries instruments in the source and is not for merge.

- `crates/sweep/tests/zzmt.rs`, `planes` and `balls`: seed-varying fuzzers with dense edge samples against `face_cover`. Keep without the probe hook.
- `stretches.rs`, `review_probe_loops`: per real image, mean rate in its box, area within slack, stretch window holds samples, `area_sense` equal to a numeric area and the same begun at each step. The step-rotation and window parts would make a `topo` row.
- `stretches.rs` rows, `zz_interval_readings_enclose_the_image`: the readings at `Interval` against the `f64` image.
- `review_harmonic_window`: the demonstration for finding 1.

## What I ran

- **Ran:** the fuzz families above at three ε; the PR's five sweep rows on the frozen head (pass, 25 s); 88 `topo` lib rows (pass); 13 mutants on the sweep rows and 9 on the `topo` rows through `ZZ_MUT` switches; the cost comparison; the `Interval` unit probe.
- **Not run:** the full `topo` and `sweep` suites, `topo`'s `tests/all` (`props_sphere_cap_door`), clippy and gates, a release build, a comparison against a main checkout (the old reading was emulated by a switch), duals.
- **Glimpse of the other review:** one process listing showed another build's test-target name (`zzprobe`). I read nothing of it.
- **Times:** start 06:43 UTC, finish about 08:07 UTC. Slot waits: about 14 min once (07:31 to 07:45), several of 2 to 6 min. Logs are in `/home/user/review-dir/scratch`.
