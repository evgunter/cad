(lattice-node-out) The odd-n turned-chart control, plus the memo-key paragraph. Probe: scratch `lane_cone_cyl` (pushed with the next commit).

THE CONTROL, measured:
- The body: a triangle (1, 0), (2, 0), (1, 1) revolved a full turn about y (the issue685 profile, full turn instead of π/6), giving a cylinder face 3v1 and a cone face 4v1 sharing the circle at (1, 1).
- Its charts are turned: DIV2's least-key walk reads the cone's offset as −π against the cylinder (logged, DIV2OFF).
- δ 0.3 → 0.02 gives n = 8, 8, 8, 9, 10, 10, 12, 13, 15, 16, 19, 23. The odd n: 9 (δ 0.15), 13 (0.06), 15 (0.05), 19 (0.03), 23 (0.02).
- DIV2 with (b), removal off: meshes and check_mesh passes at every δ, odd n included. No fold or correction round. route_disagree = 0. laid_once 1–3 at a few δ (points within the fold read's bound in space laid once).
- The old arm (LANE_DIV), same δ, with and without the phase walk: both mesh, no round. Without the phase: 8 origin mismatches, so the cone's columns are half a step off the shared rim's points at odd n. With it: 0.
- So at odd n the turned chart is visible to the division as a half-step, the phase walk removes it, and this body meshes either way. A phase of π is not invisible at odd n; it just did not fold here.

MEMO KEY, one paragraph (TRACED in `memo.rs`, no build). `FaceInputs::gather` folds, per face: δ, ε and k; the surface kind and fields; the sense; for each loop edge its direction, carrier and interval, chord-point positions, the identity relabeling of chord ids, and the chord PARAMETERS. It is read after the chord pass, so any change to a rim's chords is keyed. What a division unit adds that is NOT a function of those bytes is the face's COLUMNS (the run's n and phase, and under (b) other faces' ends). Two bit-identical faces in different runs could then share a patch with the wrong columns. The unit must therefore fold into the key either the face's laid column values themselves (exact, and what the lane reads) or the run's n, the face's phase and its extra lines. The first is the safer statement of "the key holds every input the lane reads": the lane would read columns, so the key holds columns. With either, `tests/patch_memo.rs`'s "mutate each input singly" needs a row mutating a neighbour's rim (which moves n) and asserting a miss.

Next: B (mid-step two-rim cells at tubes 0.01 and 0.005, the outer face), C (a neighbour across a meridian rim), `repeat_columns`' one cell, the sliver cells ×1e3 / +1e6, the wide tilted cylinder's correction round.
