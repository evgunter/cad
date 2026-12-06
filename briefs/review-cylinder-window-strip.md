# Review: cylinder-window strip (PR 8424)

PR https://github.com/evgunter/cad/pull/8424. Review the frozen head `997933ea0f`; tier: dual.
Discipline: `briefs/review-common.md` on this branch binds.
Row: `work/embedchart/a-cylinder-windows-strip-past-its-rim-is-covered-by-no-edge-once-its-rulings-end-at-their-corners.md`. Its "## Design (2026-12-06, two designers, converged)" section is the spec.
Designer probes: `embedchart/design-cylinder-strip-A` and `-B`.

## What it claims

**U1.**
- A new `Boundary::loops`, built in `clearance::boundary_of` (EMBEDWALK's file, logged): `extent_of` per loop, with no axis periodic, unioned. A loop whose met corner's vertex is unknown gives its unmet hull.
- `Extent::Wraps` now carries `[Option<(f64,f64)>;2]`, filled only on the axis with no period and only on a chart with no singular set. The gate is in `face_extent`.
- `sheets` clips that axis (Missed / Within).
- `lines_within` (factored out of `face_extent`) now runs on that axis too; a contradicting line refuses Structural.
- `window_of` is untouched.

**U2.** `vacuous` reads the clipped `rect`, not the raw cell.

**Soundness argument.** Off a singular set the chart is a local diffeomorphism, so a coordinate's extremes over the face lie on its boundary (every loop).

**Measured.**
- The collar ×1.1 pose is Embedded.
- topo lib: 3637 pass.
- Tour walk: identical to main, 82/85.
- CI is red only on flush_union at 1e-12, a known main-red.

## Probe hard

1. **Soundness of the hull as a bound on the face.**
   - Is "no singular set ⇒ extremes on the boundary" right for every chart kind that reaches the new arm (plane? cylinder; cone away from the apex; torus, where both axes are periodic)?
   - Is the hull taken over lifted rows consistent with the wrapping axis's lift? Could a loop's rows be lifted on a copy whose non-periodic reading differs?
   - Does "met corners" read the corner exactly as the images do (`corner_or_map`), or by `extent_of`'s own overlap test? If the latter reads narrower than the lines that cover it, that is fail-closed. If it reads narrower than the face, it is UNSOUND. Find out which.
2. **The fallback, "unknown met corner → unmet hull".** Is it sound, and is it wider?
3. **`sheets` returning Missed on a wrapping face.**
   - Every reader of Missed: is each sound when only one axis is clipped?
   - What does `placed` or `unplaced_line` do with a partly-known Wraps?
4. **U2.**
   - Does `vacuous` on `rect` stay sound when the rect is clipped by a hull that rests on the joint concession? The cell clipped away must hold no face point up to that same concession.
   - Check every caller of `vacuous`, not only `present_chart_in`.
5. **`lines_within` on the new axis.** Is the Structural refusal right, or can a sound face trip it at a rounding (a line held at the rim's v, ±1 ulp)?
6. **The `Extent::Unknown` blind spot,** filed P3: a wide row wraps and `extent_of` drops the outer hull. Is P3 right, or does it hide a soundness problem?
7. **The `posed_extent` recommendation** (no per-axis reading for poses; no row filed). Agree or not, with reasons.
8. **Mutants.** Re-run at least two of the listed mutants. Find one that should go red but does not.
9. **Docs, style, territory.**
   - The `Extent::Wraps` and `Boundary::extent` docs.
   - The test-support `Windows::loops` door.
   - The EMBEDWALK log entry.
   - Co-claimants of `injective.rs`.

Not in scope: U3, candidate 3. Pre-existing main-reds: flush_union eps 1e-12; `wedge_end_doors::a_plane_tangent_to_a_hole_answers_every_op` (filed P1 by this PR).

Probe on `embedchart/cylinder-window-strip-review-<A|B>`. Do not push to the PR branch, merge, or comment on GitHub. Report via send_message to "@parent" with findings ranked BLOCKER / MAJOR / MINOR / NOTE.
