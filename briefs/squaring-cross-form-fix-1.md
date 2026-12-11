# PR 9006 (`oneround/squaring-cross-form`): the fix list from its review

The review read the frozen head `e17380004c`. Verdict NOT-MERGEABLE-AS-IS. The formula change is right and does what it says: base against head over widths 1e-1 to 1e-16 and lengths 1e-160 to 1e300, the cross form holds every squared `f64` frame to at most 2.4 units of roundoff where the old form was `u/width` off; four of five planted mutants are killed. What is wrong is around it: four reds on the frozen head, and the admission claim. You have since pushed `666060d6b0` (the doc link, the section-end poses and the recognized seam re-pinned) and a merge of main; say per item below what that push already did. Push ONCE more when the pass is done (interim commits to `oneround/squaring-cross-form-wip`), poll the hosted run to its end, and report per item. The reviewer reads the delta after it.

## MAJOR, all demonstrated, all taken

1. **`step-import` `decided_frame_rows::a_recognized_frame_keeps_the_doors_bits_and_refuses_a_seam_along_its_axis` was red on the frozen head** (default ε, 1e-6, 1e-12): the pin was half moved (`axis * 4.0` in the decided call, `axis * 3.0` still under the "poisoned" assertion). If `666060d6b0` fixed it, say so and name the run.
2. **The rustdoc gate was red**: the module docs link a `#[cfg(test)]` constant (`MINT_UNITS`). Same.
3. **`sweep` `section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation` at ε 1e-12: three poses change what a build returns** (green on the merge base, red on the frozen head; not among the body's ten moved pins). Re-pinning is not the answer by itself. For each of the three poses, `(0.95, 1, 3e-5, 0.3)`, `(0.7, 7, 1e-4, 0.5)`, `(0.95, 2, 1e-4, 0.5)`: what the base returns, what the head returns, and whether the new return is right (`docs/prompts/implementer-discipline.md` §3). **If any pose built on the base and refuses on the head, that is a newly refusing body and I need it before anything lands** (Ev's condition); if all three are a refusal moving to another refusal, say that in the PR body with the three pairs. The body's verification ran default ε only: run the 1e-12 rows of every crate the diff reaches before you push.
4. **`demos/tour` `skinned::start_frame::every_tube_station_is_the_normal_plane_turned_by_the_authored_roll` is red on the head** (station 5 off by 1.04e-15 against a hand ceiling of 1e-15; green on the base; the hosted run skips the demos). A public-API reading got worse and nobody has looked: find why a station's normal stands 9.3u from the spine's tangent where it stood under 9u under a frame that is closer to its rotation, then either fix it or re-state the ceiling with its derivation. Run the tour suite on your head before you push (`cd demos/tour && cargo nextest run --cargo-profile ci-tour --profile ci --no-fail-fast`), and `demos/tour` clippy.
5. **"Admission is unchanged" and "an exact multiple of its axis still refuses" are false at `Band::least`, in both directions.** The reviewer's table (reference `k·axis`, 20,000 drawn axes per cell, admitted on base → head): unit axis, k = 1: 8,700 → 3,492; k = 3: 12,060 → 14,669; six printed digits, k = 1: 11,219 → 13,770; fifteen digits, k = 1: 10,948 → 10,271; one zero component, k = 1: 8,059 → 1,615. `4·axis` refuses only for an axis whose normalization returns its own bits, which the pin's two fixtures are. At the witness band the claim stands (400,000 pairs through two doors, 800,000 decisions hash-identical). What comes out differs: on the base an admitted parallel pair is not a rotation (axis `(1, 1, 1)`, reference the same: `Ok`, `u = −w`); on the head every admitted frame is a rotation to 2.6u with a seam drawn from rounding, reported `PlacementReMinted`. The head is the better of the two and that part stands. What is owed:
   - **The PR body and the re-stated pin's doc say what is true**: unchanged at the witness band, counted; at the least band parallel pairs flip both ways (the table), and what the head admits is a rotation where the base's was not.
   - **Measure the valid side at the least band**, which the reviewer did not: pairs that are NOT parallel, widths from 1e-8 down to 1e-15, the same axis families, through the least-band doors (`placement_built`, `unit_line_direction`, `try_plane`, `decided_frame`, the recognized circle, `line_frame`, `snapped_frame`): admitted on base and refused on head, and the reverse. A valid pair the head newly refuses is a class for Ev; report the count either way.
   - **File the defect that remains on both sides** (it is outside this unit): a reference along its axis is admitted at the least band by its own rounding, so the importer's contract ("a reference parallel to its axis states no frame", `entities.rs`) is delivered by neither tree, and on main the admitted frame is not rigid. `work/oneround/`, P1, `refs: [9007]` (the question of what makes twelve numbers a rigid motion is with Ev there); body: the table, the two named inputs, the seven doors, and the reviewer's first row below as its acceptance. Do not fix it here.
   - **Lift the reviewer's second row** (green on the head, red with the old form) into `mint_rows`; it was written from probe results and not compiled, so compile and correct it:

```rust
/// Whatever a decided mint admits at the least band is a rotation: a
/// pair parallel in intent that its own rounding lets through is not
/// stored as a seam along the axis.
#[test]
fn what_the_least_band_admits_is_a_rotation() {
    let least = crate::Band::least();
    let o = Point3::origin();
    let mut seen = 0;
    for a in [[1.0, 1.0, 1.0], [1.0, 1.0, 0.0], [0.1, 0.2, 0.3], [0.3, -0.4, 0.866],
        [0.267261241912424, 0.534522483824849, 0.801783725737273], [0.6, 0.0, 0.8]]
    {
        let axis = Vec3::new(a[0], a[1], a[2]);
        for k in [1.0, 2.0, 3.0] {
            if let Ok(m) = RigidMotion::from_axis_and_reference(o, axis, axis * k, SITE, least) {
                seen += 1;
                let cos = m.u().get().dot(m.w().get()).abs();
                assert!(cos < 1e-15, "{a:?} × {k}: u·w = {cos:e}");
                assert!(units(&m) <= f64::from(super::MINT_UNITS), "{a:?} × {k}");
            }
        }
    }
    assert!(seen > 0, "the fixtures admit none: the row reads nothing");
}
```

   The row for the filed defect (red on the head and on main; it goes in the row's body, not the suite): every `axis * k` for k in `[1, −1, 2, 3, 4, 0.1, π]` over drawn unit axes refuses at `Band::least` through `from_axis_and_reference`.

## MINOR, taken

6. **Three doc sites still state the old formula**: `squared` ("`u − a(a·u)` over its own length"), `gram_schmidt` ("Evaluation order (fixed, D9) … `v_perp = v_raw − u·(v_raw·u)`", and its `−0 → +0` explanation), and the row `gram_schmidt_keeps_an_exact_pair_bit_for_bit`. An evaluation order labelled fixed changed and its statement did not.
7. **"`Interval` frames are bit-identical to main" is false for frames stated by certified points** (they mint at `f64` and read the enclosure: 2 of 4 differ). Say what is true in the body. Also "bit-identical" for exact frames needs "for references with no `−0`" (6 of 320 differ, each a reference's own `−0` now written `+0`), and "a zero component reads `+0`" is true of the seam alone.
8. **`FLAT_IMAGE_ULPS` 104 → 132** (`pcurve_cone_section.rs`): the third pose's envelope went 98u → 120u under a frame closer to its rotation, and neither the constant's doc ("the image has not got worse") nor the body says why. Find which reading moved; then the new number is right and said so with its reason, or it is a defect.
9. **`KEPT_TORUS` 19 → 28** (`torus_region.rs`): what the nine are, and whether the row asserts "none answering against another" for 28 or only its doc says so.
10. **`a_boolean_on_a_torus_decides_no_ring`'s allow-list gained `curve_face_pose_belly_graze`**: every reader at that name now passes the watch. Narrow the allowance to the reading that coincides, or say in the row why a name is the right grain.
11. **The sweep's stated gap was not swept.** The reviewer's pattern for a dot product bound a line earlier, `rg -nU --pcre2 'let (\w+) = [^;\n]*\.dot\([^;]*;\n(?:[^\n]*\n){0,3}?[^\n]*-\s*[\w.()]+\s*\*\s*\1\b'` over `crates benches demos tools interval-transcendentals`, gives 210 hits, 80 outside test-named files; the helper pass missed `Vec3::reject_from` and `sweep::blend::arms::perp_unit`. Put the 80 in the body's hit list with a disposition each (the twelve the reviewer read are readings, none stores an axis). Three of the ten dispositions already listed are under the wrong class (`pcurve_cache.rs`'s and `recognize.rs` `radial_of`'s are a reference pre-projected then squared by a mint; `composite/chart.rs` builds a chart's three axes by hand): re-file them; the verdicts stand.
12. **`square_part` is a second spelling of `Vec3::reject_from`** (`geom-core/src/linalg/vec.rs`: the cross-form rejection, with an accuracy contract, evidence rows and its overflow bands), calls itself "the one spelling", and does not mention the first. One home: use it, or say at the site what the unit-axis form needs that it lacks. Its branch on `T::WITNESS` reads a marker whose doc gives it two other meanings: say there that this is a third reader, or split the question.
13. **`mint_rows`**: the doc's "at most 2.0u" / the body's 2.6u against 3.78u over 150 seeds; the chain row draws a fresh seed with a margin of 1.3 (24.5u of 32): derive the bound or state the margin's reason, since a row that can flake is not a gate; the decided mints sit behind uncounted `if let Ok` arms (count them, with a floor as a static witness, not bolted onto the sweep); `spun_onto` is a mint the every-mint row does not draw; the "hand spelling" row copies the implementation's expression and would follow any error in it; the cross form at `Interval` (the reviewer's fifth mutant) is killed only by a sweep-crate floor two crates away: one row where the choice is made.
14. **The body counts ten moved pins; there are twelve** (items 3 and 4). List all twelve with what moved and why.

## Your call, stated in the PR body either way

The module header's invariant sentence (fourteen lines, four semicolon clauses; a doubled blank `//!`); constants whose docs are a running history extended by one more parenthesis (`torus_region.rs`, `pcurve_cone_section.rs`); the premise floor 1e-15 → 4e-16 in `pcurve_frame_premise_rows.rs` (a floor lowered with a factor of two in hand); `review_blend_k_rk_probes.rs`'s moved fixture and `print_rk_probe`'s stale doc line.

## Not taken

`square_part` far outside the box at length 1e-300 (past the session box; nothing admits it); the pre-projections that feed a mint as "second spellings" (harmless after the mint; the reviewer is unsure).

## What the report must carry

Per item, what changed; the hosted run on the pushed head step by step, with the 1e-12 rows and the tour named; the least-band measurement on valid pairs; the row you filed; the twelve pins.
