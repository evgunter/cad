# EMBEDCORNER: a strip's middle is read by no presentation (P1, M)

**Row:** `work/embedcorner/a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget.md`. Read it in full, then read the closed row it cites: `work/embed/a-plane-cell-holding-both-sides-of-a-thin-face-is-read-only-below-its-width.md`, especially "The strip arm was built, measured at zero, and removed", and PR 7334's history on `embed/strip`.

Read `docs/prompts/implementer-discipline.md` in full before you start. It governs this lane.

**Branch:** `embedcorner/strip-middle`, from `origin/main`. Open the PR against main, with a title starting `embedcorner/strip-middle:`.

## The work

The closed row named the body that would bring the strip arm back. EMBEDWALK has now measured such bodies. Rebuild a planar presentation of a strip's middle, with these bodies as its pins:
- `present_plane`'s `[e1, e2]` arm, for two line edges with no common end;
- the cell clipped to the face between the two lines.

Then retire `injective`'s `a_strip_middle_is_not_read`.

1. **Measure first.** Use the row's instrument: the gate's ask carried onto main as a log-and-pass hook, as on `embedwalk/residue-trace-probe`. Find out how each witness is pinned on main today (built, ignored, refusal expected), and reproduce the refusal at the `[e1, e2]` exit before changing anything. The traced witnesses:
   - topo `a_corner_reads_only_its_own_sectors::generic_corner_six_runs`;
   - topo `boolean::refusal_routes::offer_rows::tool_on_a_block_corner_tilted_at_its_arm`;
   - sweep `review_fillet_h6_r1_probes::worst_admitted_obliquity_on_a_tight_rim_is_the_faces_corner`.

   The family-assigned rows (`fillet_h6_cap_rim::print_the_arm_at_a_small_k` and `review_blend_k_rk_probes::print_rk_probe`) are measured too, as a table.
2. **Rebuild the arm.** PR 7334's review found a `Vacuous` hole: a reading must decide the face's convexity before it may answer `Vacuous` (`a_face_laid_over_a_slots_far_side_is_not_certified`). The rebuilt arm keeps that rule, and the earlier review's probes of that hole stay green.
3. **Measure after.** Re-run every witness and report each one's verdict before and after: built, or the refusal it now reaches, with its arm and depth.
   - **The conic-tip strips** (the row's 2026-12-11 section, the `sweep` `a_closed_conic_in_the_partners_face` tests) are measured, not promised. A strip tangent to a cylinder may still not part once presented. If so, say what it reaches, and file a row for the remainder (`work.py new … --program embedcorner`), citing `embedsmooth/no-first-order-separator-parts-a-tangent-seam-ruling-at-any-depth`.
   - **Stop and report** before going on if a fix needs more than a planar strip presentation, or if a verdict moves outside these families.
4. **Mutant table:** the arm off (the witnesses go red); the `Vacuous` ordering broken (the hole's probes go red); and any other branch you add.
5. **The row:** close it if every traced witness builds. Otherwise add a dated section saying what is left, and leave it open.

## Checks and operations

- `injective.rs` changes, so **run `geom-core`'s `certified_endpoint_census`** (`every_production_endpoint_read_is_counted_and_dispositioned`) before you report. CI runs it only on PRs that edit its file. Disposition any new endpoint read at its site, as PRs 8827 and 8843 did, and re-pin the `injective.rs` row. The `clearance.rs` row is EMBEDWALK's: say so if it is still red.
- Run topo `injective::`, the witnesses, the lever gates (`scripts/gates/lever-sources.sh`, `lever-doors.sh`; set `scripts/gates/lever-fixtures.counts` from the gate's reading), `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`, fmt, clippy and `python3 scripts/work.py lint`.
- **Builds:** run builds and tests in the foreground. Never arm waiters or background chains for them. Launch any job that outlives a 600 s foreground call `setsid`-detached, record its PID, and poll its output in the foreground.
- **Commits:** use the session's default identity, with plain messages and no trailers. Push after every coherent step.
- **Report** to the orchestrator:
  - the PR number and the frozen head;
  - the before/after verdict table;
  - the mutant table;
  - the endpoint census result;
  - any row filed.

**Review tier:** single, FULL. Claims to falsify: the strip presentation is sound (the cell clipped between the lines holds the face's whole part there); no reading answers `Vacuous` before deciding convexity; and no verdict moves outside the witnesses' families. Reason: it rebuilds an arm whose first version had a soundness hole.
