certificate-decides: two numbers you asked for at once.

(1) THE SLOW ROW ON MAIN ALONE, final: `lift_probes::the_spline_section_bodies_read_lifts_that_close` on `origin/main` 985009a7b7, nothing of this unit's, took 1,096.6 s (it shared the box with a build for part of that; 1,177 s and 1,181 s on the merged head; 15.9 s before the merge). It passes.

(2) THE RATE OVER `mesh`, AND I AM TELLING YOU BEFORE GOING ON BECAUSE THE NUMBER IS NOT 2.8%, though I do not think it is the alarm you meant. A temporary meter (one line per lane call: lane, surface kind, rounds; removed again) over `cargo nextest run -p mesh --run-ignored all` less the body-building slow rows (`quadric_pair_sections`, the spline-section lift row, the crossing rods, the sphere-spline-section row), ε 1e-9. It counts every lane CALL of the lib's rows and the integration suite, forced rows included, so its denominator is not the reviews' (unique natural faces over both suites, `sweep` dominating). So I ran the same meter, same filter, on the pre-merge fix-pass head 51c7b5d54f to have a like-for-like:

| chart-lane kind | pre-merge: calls, took a round, rounds | merged 81173a5699: calls, took a round, rounds |
|---|---|---|
| cone | 470, 17 (3.6%), all 1 | 299, 23 (7.7%), all 1 |
| cylinder | 443, 40 (9.0%), 36×1 + 4×3 | 447, 40 (8.9%), 36×1 + 4×3 |
| sphere | 166, 12, 8×4 + 1×5 + 3×6 | 135, 8, 2×1 + 2×3 + 2×4 + 2×6 |
| torus | 106, 6 (5.7%), all 1 | 115, 9 (7.8%), all 1 |
| spline | 1,417, 4 at 6 | 1,568, 4 at 6 |
| analytic chart lane | 1,185, 75 (6.3%) | 996, 80 (8.0%) |

Reading: by this counting the pre-merge tree is already 6.3% in `mesh` (the reviews said "`mesh` alone about 4%" on unique faces), so the 8.0% is +5 calls on a denominator main shrank: main sends 171 fewer cone calls to this lane (the iso-rectangle lane, I take it), and 6 more cone calls and 3 more torus calls take one round. The cylinder is untouched. EVERY sphere call that takes a round, on both trees, is one of this unit's forced rows (no natural sphere face in `mesh` takes one), and the 4 spline calls at 6 rounds are the lib's forced sliver row; the sphere's change is those rows' first guess moving under `repeat_columns`. No natural face takes more than 3 rounds on either tree. The rectangle lane: 14,763 calls on the merged tree, 2 take a round, both the forced row.
Without the forced rows and spline: pre-merge 63 of 1,019 (6.2%), merged 72 of 861 (8.4%).
I have not identified which cone and torus faces are the new ones; I can, by printing the face per meter line, if you want them named. `sweep` is not metered yet.

GOING ON MEANWHILE with what your ruling already settled: the (b) re-pins with base runs, and the property row moved to a cell with rounds to spare. The probe on the merged tree found one: the tilted pair at δ 1e-2, first guess 4× coarse: the rule meshes in 4 of 6 rounds, centroid and longest side both refuse `CertificateExceeded` at 6. The row asserts the relation and "within the budget", not the count. If the rate reading above changes your mind about going on, say so and I stop.
