PR 8331: the three sweep rows are pinned as ruled, and hosted gate ok is green on 9c0aa44abd. One push, nothing else.

MEASURED FIRST (reviewer probe, release, head 3f19863361; the r 0.01 ball 1e-5 rad from the pole, all six ops, against the unit ball and against the trimmed ball, unit less x ≥ 0.9):
- ε 1e-9: all 12 cells refuse Escalated { Coincidence(SectorSide, Moot) }, margin 4.9997e-9 (a∪b, a∩b, a∖b) and 4.9997487e-9 (b∪a, b∩a, b∖a), predicate curve_face_departure.
- ε 1e-6: all 12 refuse otherwise. FallbackExtentUnsupported on A's sphere face for a∪b, a∩b, a∖b; Escalated { Sphere(CutIn) }, margin 1e-5, for b∪a, b∩a, b∖a. The rows already stand down at 1e-6.
- ε 1e-12: all 12 build and mesh closed.
- Control: the 1e-7 pose at ε 1e-9 still builds every op and folds where the rows expect (both unions and a∖b, both bodies).

REFUSAL TABLES AS LANDED. One helper, refuses_its_departure(pose, a, b, ops): it asserts each op is Err(BooleanError::Escalated) whose payload names curve_face_departure (citing work/splice/a-sphere-section-edge-within-the-band-of-its-partner-refuses-its-departure.md), then stands the pose's meshing down loudly with test_utils::vacuity::stood_down, as the tilted pair does.
- a_circle_beside_a_pole_builds_and_draws_but_folds_nearest_the_pole: pose 1e-5, all six ops refused. 1e-7 and r 1e-3 keep their full assertions.
- a_circle_beside_a_pole_meshes_across_the_delta_sweep_where_the_fold_cure_converges: off 1e-5, its three ops (a∪b, b∪a, a∖b) refused. 1e-3 and 1e-7 keep every δ cell; the doc's "11 rounds at 1e-5" clause is removed.
- a_trimmed_face_cut_beside_its_pole_builds: δ 1e-5 on the trimmed ball, all six ops refused. 1e-3 and 1e-7 keep assert_six.
- No pose, tolerance, spin or δ moved. Each row's doc says what 1e-5 now does.

WHERE THE 1e-5 MESHING IS READ NOW: NOWHERE. All three rows run only at ε 1e-9 (they stand down at 1e-6 and 1e-12, by their own band-relative gating, unchanged). At 1e-9 the pose refuses; at 1e-6 it refuses differently (above); at 1e-12 it builds but these rows do not run there. Your ruling.

TEXT: split's doc now reads "No body was found that does: none in a census of 300 cells beside a sphere's pole, and none at a cone's apex, where it was sought" (the filed row cited). In the PR-body join paragraph, replace "no body through a public door reaches it" with "none found: none in the 300-cell census, and none at the cone apex, where it was sought (work/tesslane/a-split-point-on-its-own-triangles-apex-refuses-where-a-cure-is-possible.md)".

HOSTED RUN ON 9c0aa44abd:
- change filter, merge ref, lint, mesh budget meter, test (app), test (kernel), gate ok: all success.
- The kernel slow-set step is 50/50, the three pinned rows included: 3.3 s, 10.8 s and 2.1 s.
- closure was still in progress at send.

ROWS THE MERGES OF MAIN MOVED (from the hosted runs on the merge heads, not memory):
- af2a1d6398, test (app) and mesh budget meter: chords::tests::near_a_pole_the_count_grows_as_the_log_of_the_distance. Main's PR 8579; d 1e-4 unspun pinned at ε 1e-9 in 982b6e0382.
- af2a1d6398 and 3f19863361, test (kernel): the three spheres_crossing rows above, same cause, pinned in 9c0aa44abd.
- Nothing else failed on either merge head.
- These are the branch's edits of rows main also holds: main's own copies (a_circle_beside_a_pole_builds_though_the_mesher_refuses_it, a_trimmed_face_cut_beside_its_pole_builds) expect the same poses to build, so main's tree should go red on them at its next nightly. Not reproduced on main's tree here.

HEAD 9c0aa44abd. Pushing nothing more.
