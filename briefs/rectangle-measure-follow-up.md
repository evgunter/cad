# Rectangle measurement, second pass: cone faces with no rows, the pole count, and which refused faces are bodies at rest

From the TESSLANE orchestrator, 2026-12-05. Your report is in and is being weighed. Three facts it does not hold decide how the question is put to Ev. Same branch (`tesslane/rectangle-measure`), same harness, same rules as the first brief: a measurement, nothing merges, no PR, `docs/prompts/implementer-discipline.md` binds (foreground runs, detached jobs polled, your own target directory). Push data and tables as you go; report by message when done, and send an interim line if a part lands early.

## 1. Cone faces with no rows (the main one)

A second switch (env, beside the first): the chart lane's cone arm lays no lattice rows, as its cylinder arm does since PR 7526; the certificate and the correction decide. This is the measurement the open item `a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays` owes.

Measure on EVERY cone face the chart lane meshes, in two populations kept apart:

- (a) the cone faces the chart lane already takes on main (non-rectangles: split sides, rings, trims), rows on (main) against rows off;
- (b) the cone rectangles, with the first switch on: curved lane, chart lane rows on, chart lane rows off.

Over `mesh`'s suite and `sweep`'s meshing modules, at δ, 2δ and δ/2, default ε. Per face: triangles; refusals by variant, cause read at the raising site; correction rounds against `MAX_CORRECTION_ROUNDS` and points added; fold rounds and fold points; worst sampled deviation over δ; time. Report near-apex faces apart from the rest (give the ratio of the face's least to greatest distance from the apex, and say where you cut), and near-cylinder cones (small half-angle) apart too. The arm's own doc says a face ending near its apex "holds triangles truly past δ" without rows: that sentence predates the correction, and it is the case to watch.

Also answer:
- Does the needle frustum still allocate 5.4 GB, and does `quadric_pair_sections` still abort?
- Does `split_rulings::a_cone_band_shorter_than_the_developments_resolution_meshes` still refuse `DevelopedMerge` with rows off? Does a rowless cone still go through the development at all?
- With both switches on, which `mesh` tests fail that pass on main (the pins table again, cone rows off), and one run of `mesh` at ε 1e-6 and one at 1e-12 with both switches on against the same runs with both off (`--no-fail-fast`): the difference only.

## 2. The pole count (small)

On the sphere pole faces whose ratio was not 1 (85 in `mesh`, 9 in `sweep`, 24 in the tour): what is the least column count at or above nu that the chart lane's own guard accepts (no repeated id with exactly one lattice column between its copies), against what `repeat_columns` returns and what `pole_columns` returns? A table of nu, least accepted, doubled, curved. Read it from the code and confirm on a handful by running; no third switch is needed unless it is trivial.

## 3. Which of the refused faces belong to bodies at rest

For each distinct body behind the chart-lane refusals of your section 3 (the 8 `OuterOpen`, the 5 `LiftGap`, the slit ball's `SelfTouchingTrimLoop`, the strutted cap, the thin lemon): how is it built (public verbs, or hand-placed Euler operators in a test helper), and does it pass validity as a body at rest: run what the suite's own helper runs (`assert_sound`-family, `AtRestBody`'s door, `topo::validate` at each tier) and say which tier refuses it, quoting the refusal. Name any that are valid at rest and still refuse on the chart lane; for those say what their outer loop's stored lift is (the `Pcurve` rows, the winding). In particular: the D9 corpus cylinder body whose 9 faces answer `LiftGap` (is that corpus entry finished? which builder made it?), and `wrap_tip_hemisphere`'s seamed cap (does it mesh on the chart lane?).

## Report

Tables under `measure/rectangle-lanes/` as before, and a message of at most 120 lines: the three sections, corrections to this brief first, what you did not measure last.
