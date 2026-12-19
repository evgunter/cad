# Merge addendum 4, PR 8408 (near-run): merge 3 `c3e36d6d14`

**The same text goes to both reviewers.** It is a delta round, so there is no blind coding.

## What to read
- **Merge 3 `c3e36d6d14`.** Its parents are `4321b9f37a` (merge 2, which you both approved) and main `6629bfb3b6`. Main is 155 commits past `289bf39827`, which is the base for this merge. The commit is on `embed/near-run-pins` and the lane is gating it. It goes to `embed/near-run` as the same sha once the gates pass. If a fix commit lands on top of it, you will be told.
- **The only true conflict is `.config/nextest.toml`.** `git merge-tree --merge-base=289bf39827 4321b9f37a 6629bfb3b6` shows it. If your clone is shallow, fetch to a depth at which `289bf39827` is an ancestor of both parents. Without the right base, the merge tree reports false conflicts. `crates/geom/src/curves/conic.rs` and `crates/topo/src/injective.rs` auto-merge.
  - Read the resolution against both parents.
  - The lane says it kept every slow-set line from both sides.
  - The lane says the lines main carried under the narrow-faces row's old name became the unit's renamed row.
  - Confirm that nothing of main's slow set was dropped. The lines main added since `289bf39827` include the lens-at-one-vertex sliver, the bar tangent to a pipe, and the rest-nested strut.
- **What main changed under the unit's reads, `289bf39827..6629bfb3b6`.** Of the unit's read paths, only `crates/topo/src/injective.rs` moved: +2337 / −240. That is EMBEDCORNER's corner and horn readings in the walk's presentation: `present_plane`, `join_smooth`, `corner_of`, `Facts`, `End`, among others.
  - The unit adds only `pub(crate) mod near_run;` at `injective.rs:788`.
  - Say whether any of main's change reaches what the asks read, or the verdict the unit's rows assert. Those rows assert what the walk returns after the asks run, so a walk change can move them.
  - Also confirm that `clearance.rs`'s hold sites are unchanged on the merged tree: `held.get_or_insert`, and `held.or(lower_refusal)`.
- **The file set.** `git diff --name-only 6629bfb3b6 c3e36d6d14` should equal the unit's files, which are `git diff --name-only bf4bee2c0d 517f9b717a`. The orchestrator found them equal; check it.

## What to run on `c3e36d6d14`, ε 1e-9, gate profile
- The near-run rows you ran last round:
  - `near_run_bodies` at both scalars;
  - `cap_rows`;
  - `part_distance::rows`;
  - `injective::near_run::rows`;
  - the two hold rows at both scalars;
  - `share_nothing_rows`;
  - `narrow_faces_rows`;
  - geom-brep `extent::near_run::rows`.
- Also run main's new `injective.rs` rows that sit beside the unit's, i.e. the EMBEDCORNER rows main added in that file, so that we know the merge leaves them green.
- Leave out the slow rows of more than 60 s if time presses, and say which you left out.
- The lane runs the gates and the census: `scripts/gates/` whole including `payload-rung-sweep.py --check`, rustfmt, `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`, the doc gate, the endpoint census, `scripts/check-fast-set-times.py`, and `check-slow-set-names`. Don't repeat them unless something you read calls for it.
- `enclosure_mints::every_variant_of_held_is_a_named_mint` is main's known red. It is not the unit's, so leave it.

## Report
At most 40 lines, sent to the orchestrator:
- a verdict (APPROVE / APPROVE-WITH-FIXES / REQUEST-CHANGES);
- the hunks you read;
- what main's `injective.rs` change does under the unit's reads;
- the rows you ran, with their counts;
- what you did not do.
