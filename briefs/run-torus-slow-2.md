# A run, and no change: `sweep`'s slow torus rows on PR 10152

Read `CLAUDE.md` and section 2 of `docs/prompts/implementer-discipline.md`. You change nothing and push nothing. GitHub is not needed.

**Tree**: `git fetch origin embed/leg-by-the-crest` and check out `0459185084` detached. The PR changes how a torus's parallel leg is read, so the rows that build on a torus are the ones that can go red. Its author ran 58 of 111, all green, and did not reach the rest.

**Rows**: crate `sweep`, those of these modules whose name or module matches `torus|spindle|donut|lemon|apple`, or which are named here: `torus_touch_off_faces`, `torus_doors_join`, `self_intersection_proves_injectivity`, `germ_plane_torus_frame`, `germ_torus_components`, `germ_torus_doors`, `section_end_poses`, `germ_sphere_torus_placements`, `torus_region_probe`, `pierce_tangent_off_face`, `session_box_reach`, `germ_torus_rods`, `m7_skin_integral`, `one_region_rows`, `operand_gate_support_plates`, `pair_doors_read_apart`, `review_r1_roots_split`, `review_s12_adv`, `snowman`, `spline_spiric_operands`, `torax_interval`, `verbs_cylsph_opening`. Slow ones only: those that `cargo nextest list -p sweep` has and `--profile ci` has not. Expect 60 to 80.
**Your share**: half 2 of two of that list, by `--partition count:2/2`.

**How**: `CARGO_PROFILE_TEST_OPT_LEVEL=1 CARGO_PROFILE_DEV_OPT_LEVEL=1 CARGO_PROFILE_TEST_LTO=off CARGO_PROFILE_DEV_LTO=off CARGO_INCREMENTAL=0`, one target directory outside the checkout. Build first (about 15 minutes), then run detached with `setsid`, output to a file that you poll, three rows at once, 30 minutes a row at most, `--no-fail-fast`. The three `germ_plane_torus_frame` poses named `a_rod_crossing_a_cones_side_at_a_tangency` or `a_general_pose_builds_to_its_volume` take over 30 minutes on main too: give those 60.

**A red row**: run it alone once more. If it is still red, run it on `origin/main` too, in a second worktree with its own target directory, and give both messages verbatim. A row at the cap: say so, with its time, and do not run it on main unless I ask.

**Report** to the orchestrator, `send_message` to `session_018u3gVFQSECnnYvnvggrF2a`, first line `TORUS SLOW ROWS 2/2`: how many ran, passed, failed, met the cap; each red and each capped row by its full name; the five slowest with their times. Send what you have after two hours, whatever is left. Then end your turn.
