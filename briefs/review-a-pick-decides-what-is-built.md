# Review brief: a pick decides what is built; a certificate only checks it (PR 9170)

- **PR** 9170, branch `scalar/a-pick-decides-what-is-built`, base `3220734c95f080fd2d22d32fe344ef4b3e82ad6c`. The FROZEN HEAD is named in your prompt.
- **Row** `work/scalar/a-certificates-verdict-selects-what-is-built-at-three-sites.md`.
- **Implementer brief** `briefs/a-pick-decides-what-is-built.md` on branch `scalar/briefs`.
- **Ratified text** `crates/geom-core/README.md` DL5.3: "A certificate's verdict never selects a construction: its refusal is a finding, or the gap of its lane." Also read the rest of DL5.3: a dual holds no certificate, and what a certificate measured is read only by certification.
- **Tier** a single full review. Read the whole unit.

## Claims to falsify

1. **The measurement is complete, and so the brief's stop condition really is not met.** The implementer brief said to stop if the count was not small or if the refusals landed on everyday bodies. The PR counts 12 / 5 / 3 events across `topo`, `sweep` and `geom-brep`, none on an everyday body. The tour and wild counts come in a later PR comment; read it, and say if it never came.
   - Check that the throwaway counter covered every arm that turned a refusal into another lane: site 1's five kinds, `row_certifies`' `is_ok()`, `side_image_of`'s `false`, `exact_arc_rim`'s fall.
   - Check also the 36 local failures the PR calls unrelated. Show that none of them hid a hit.
   - Where you can, count on bodies the PR did not run: the python suite's spline and blend bodies, and the demos.
2. **Site 1 (`mint.rs` `nurbs_iso_derive`'s `arc_rim`).** The choice is `pick_arc_rim`'s alone, and a refusal from the picked row's certificate ends the mint as `PcurveMintError::Certify`.
   - Say whether "an undecided pick takes the general lane" is the pick's own decision, or a certificate's reading passed through the pick.
   - Check that the moved row (`a_circle_no_row_holds_ends_alike_in_every_form`, a ring bent in band now refused) is right under DL5.3 and is not a regression on a body a user would build. Could an in-band bend arise from an ordinary fillet or loft?
3. **Site 2: no shared row is written without a certificate.**
   - The PR deletes the pre-check and relies on the description's own certificate: `run_checks`' `Resolved::SharedRow` arm, `row_image_refusal`, at the describing door.
   - For each reader of `shared_row` / `analytic_shared_row` / `pair_rows` (the seam describer through `seam_intersection`, `swept::rest_shared_row`, `blend/surgery.rs`'s junction sections), trace the path to that door. Find any path where the row is written or used before or without that certificate: an at-rest store, a dual, a cached description, a path that reads the row's geometry before describing it.
   - Before, a refusal chose the witness selector. Now it is `EulerOpError::DescriptionUncertified`. Say how many bodies across the suites now refuse where they built before.
4. **The boolean's spline pair.** `spline_known::shared` now returns `Result` and refuses with the new `BooleanError::KnownRowUncertified`, classed a limit.
   - Check that every caller propagates the refusal and none swallows it.
   - Check the variant's kind, standing, `Display`, site arm and `pncad-py` tag, and any recourse roster or census that enumerates `BooleanError` variants. Is "limit" the right class under the boolean's taxonomy, rather than a finding?
   - `is_side_row` and the probe over four sides is the pick. Is any part of it a certificate's reading?
5. **Site 3 needs no change.** The PR argues that `FittedLane::chart_foot`'s feet are evidence that the probe judges, and that the picked row is certified downstream. Check it against the stored-solved-values row (`work/scalar/stored-solved-values-whose-check-differs-in-kind-are-not-behind-the-door.md`) and against DL5.3.
6. **Duals.** At a dual, does any changed path reach a certificate (DL5.3: a dual holds no certificate), or answer differently from its base build? Cover `certify_side_row`, site 1's `certify(..)`, and the description's `SharedRow` arm. Test a dual where the changed paths reach.
7. **The sweep.** Check the pattern and the dispositions.
   - Is `exact_arc_rim`'s fall to the fitted image really "inside certification", or does it pick which image is built, and so belong in this unit? Is P2 or P3 right for its filed row and for `site_rows`' `Clear`? Check the priorities the two filed rows carry.
   - Find a hit the two passes missed: a refusal read through a helper, a field, a closure's return, or `?` into an `Option`.
8. **Gates and prose.**
   - No doc or comment still names `side_row_certifies`, `pair_row_certifies` or `row_certifies`, or describes the old fallbacks.
   - Check each of these against the code: the `offer_rows` census, the `boolean/site.rs` arm, `lib.rs`'s exports, and `pncad-py` `tags.rs` and its test.
   - Run the PR's moved rows and the `topo`, `sweep` and `geom-brep` fast sets at the head.

## Context the PR does not carry

These open PRs touch the same files. The textual conflict is not a finding; a place where this PR's design cannot carry what one of them adds is.
- SECTARMS 7537 (`sectarms/one-image-function`): `mint.rs`, `ops.rs`, `certify.rs`.
- BOXFINISH 9108, 9104 and 9127: `certify.rs`, `surgery.rs`, `swept.rs`, `tags.rs`.
- SCALAR's own 9142, 9147 and 9148: `certify.rs`, `boolean/mod.rs`, `offer_rows.rs`.

SCALAR's `scalar/pcurve-door-carries` has stopped and has not landed. The PR says where it would bridge.
