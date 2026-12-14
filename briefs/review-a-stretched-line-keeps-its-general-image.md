# Review brief — PR 9225, a stretched line keeps its general image (SCALAR, P0)

Read `briefs/reviewer-common.md` on this branch first, and `docs/prompts/reviewer-style-lane.md` by path. Tier: **SINGLE FULL**. A P0 live refusal of a normal body, the fix touches the transform, the finish door and the pcurve door, and correctness is meaningfully at risk.

- **Frozen head:** named in the dispatch message, on `scalar/a-stretched-line-keeps-its-general-image` (PR 9225). Review that head; do not review later commits.
- **The row:** `work/scalar/a-rigid-motion-that-stretches-a-line-refuses-its-general-image-as-corrupt.md`, at the head or on `scalar/orchestrator`.
- **The brief:** `briefs/fix-a-stretched-line-keeps-its-general-image.md` (phase 2, with the ruling the lane built: "the map reports what it dropped, and the door completes it"). Phase 1, the measurement, was dispatched by message; `work/scalar/log.md` (2026-12-14) records it and its STOP.
- **Ground:**
  - C4 in `crates/geom-brep/README.md`: a row is its placed image, and a lifted copy is never certified again.
  - DL5.2 and DL5.3 in `crates/geom-core/README.md`: a fit is a proposal, admitted only by its check; nothing maps an admitted value.
  - `Completed` / `moved_and_asked` in `crates/topo/src/finish.rs`.
- **Out of scope:** which pcurve arm holds an admitted fit (`[ev]` PR 9208's, merged), and how a lifted row is represented.

## Claims to falsify

1. **A squaring move keeps the body.** A `General` or `Fitted` row on a line the map stretched is dropped, never mapped, and every door that moves a finished body derives it again: the moved body holds the row, tier 3 certifies it, and it tessellates. Falsify with a caller of `map_isometry` that drops a row and returns a body nobody completes:
   - `transform_rigid`;
   - `mirror_body`;
   - `session_box`'s placement;
   - step-import's assembly placement;
   - editor-core's mirror node;
   - a leaf's `moved_by`.
   Or find a reader that meets the missing row before completion runs.
2. **A move that drops nothing runs no completion and changes nothing.** Falsify with a non-squaring motion whose rows, joints or certificates now differ from main's, or that runs `complete_in_place`.
3. **The knot scale is right.**
   - `NurbsCurve2::knots_scaled(k)` restates a `Chart` description's stated `General` image so that `q(k·t) = p(t)`, for every knot vector the tree builds: clamped, with interior multiplicity, rational, a domain not starting at 0, and `k` above and below 1.
   - `Fitted` stays `None`.
   - A `Chart` description holding a `Fitted` image on a stretched line still refuses `Corrupt`. Can real input reach that, and is the refusal right?
4. **`SharedRow` was the only other arm that kept an image on the old parameter.** Falsify with any structural or description arm that carries a line's parameter and is not stretched or dropped.
5. **The refusal that moves is listed whole.** Every matcher of `TransformError::Corrupt` and `MoveError::Map` is in the PR body, and none reads the moved case as anything but "a broken body". Find one missing, or one whose behaviour now changes wrongly (a test that asserted the refusal, a Python tag, a viewer message).
6. **The rounding.**
   - The knot scale's rounding is uncharged, filed P2 as `a-stretched-lines-restated-image-rounds-uncharged`. Is it the same class as `a-lifted-rows-shift-rounding-is-charged-by-no-reader` (a duplicate to merge), or another?
   - Is a certificate carried verbatim across a knot scale still true of the restated image, as `PcurveCache::stretched`'s doc says ("its certificate states distances, which the map keeps")?
7. **The rows pin the contract.** Each mutant the body lists turns its row red. Say what a plausible wrong fix would still pass, for example:
   - completing on every motion;
   - dropping every row on a stretched line, `IsoLine` included;
   - scaling the knots by `1/k`.
   The step-import row is about 41 s and is in the slow set: check it is listed there.
8. **The sweep is complete.** Find a rescale of a line's parameter, or a map of a 2-D image, that the body's sweep missed.

Report per `briefs/reviewer-common.md`:
- the verdict on the ladder;
- findings MAJOR / MINOR / NOTE, each marked DEMONSTRATED or BY-INSPECTION;
- claims, then style;
- executed and not executed;
- deviations.

Push useful rows on `scalar/review-stretched-line-r1` (no trailers). Send the report to the orchestrator by `send_message` to `@parent`, as its text, not a file path.
