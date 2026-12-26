# oneround: no door takes twelve numbers as a rigid motion

Item: `work/oneround/no-door-takes-twelve-numbers-as-a-rigid-motion.md`. This is the second of two PRs; the first is PR 10790, merged. The rule is ratified (Ev, PR 9007; geom-core README, "A stored frame").

## What changes

- **`RigidMotion::check_rigid` is gone**, with its rounding charge, `NotRigid`, `Undecided`, `RigidCheck` and the words that explained them. `RigidMotionError` is `NonFinite` alone. A mirror, a scale and a shear cannot be spelled.
- **STEP's import reports no move of a placement that it squares.** `PlacementReMinted` is gone: a STEP `direction` is a ratio vector, so building the frame is what the file means. Reading an assembly's placement as the identity keeps its report, now `PlacementSnappedToIdentity` with the size of the move. The frames themselves are main's, bit for bit.
- **The solver hands out motions.** `SolvedPoses`, `Seat` and `turn_onto` carry a `RigidMotion`. `editor_core::Frame` is gone, and `rotate_then_translate` and `rotate_by_turns_then_translate` write a pose as an author does.
- **The viewer's display frames are motions**, so `display::rigid_of` and `NonRigidFrame` are gone.
- **A saved layout holds `origin`, `axis` and `reference`**, the frame's own numbers, and is read by `RigidMotion::from_stated_directions`, as STEP's import is. So saving and loading over and over moves nothing after the first load, and that load moves an axis by rounding alone.
- **Python's `Frame` wraps a `RigidMotion`** and reads its columns out.

## What someone using it will notice

- **An old layout file loses its moved positions.** Each of its frames is skipped and reported by name, and those bodies are drawn where the document puts them.
- A STEP reference that leans off square is built with no report.
- A free move typed with an infinite number refuses `FrameNotFinite`.
- In Python, `Frame.translation` can raise `FrameError` with the variant `non_finite`. The tag `not_rigid` is gone.

## Choices to check

- **The suites' door**, `geom_core::test_support::try_rigid`, **reads its margins a metre from the origin.** The item says that it asks at the band alone. Levered by the session box, an honest rotation is past the zero at ε 1e-12. It stores the nearest rotation. Test builds only.
- **A second test-only door keeps a frame's bits** (`geom_core::test_support::stated`, under `geom::Frame::admitted`), where the frame stands within the 4 u that every mint keeps. Rows that pin an oracle to a stored frame's last places need it.

## Rows restated

- `a_seam_split_at_a_node_stands_on_the_sections_node_point` compared the vertices with a section read over another region than the boolean's. The node's last place turns on that region, so the row matched by luck. It now asks that both operands hold one point, bit for bit, within 4 ε of the node.
- `a_heights_bound_holds_on_an_admitted_skewed_frame` holds the bound for leans of up to 6 u, where it was 28 u: the frames further off are not stored.
- One mesh digest is re-pinned, the oblique washer in `route_rows.rs`: its pose now goes through the stepped door.
- Rows on the removed door are gone. The scale and mirror rows of a free move became a row on a number that is not finite.
- The lily's wall 4 (a lantern stretched into a bud) has nothing left to refuse, so the tour says it as an absence.

- The Python binding census drops `FrameFault` and says how Python spells the two doors that write a pose.

## Checked

On `d1e106ee62`, which holds main as of `9c72a6fbaf`:

- The workspace's fast sets at the default ε: 25,423 of 25,424 pass. This PR's own rows and those around them: 3,953 of 3,954 at ε 1e-6, and the same at 1.37e-12. The one failure in each is `viewer placement::side_tests::kind_changes::the_editors_reading_and_words_of_each_entity`, which main has filed as `work/green/main-red-closure-yml-is-red-after-pr-11449-merged.md`. This PR does not touch the file it is in.
- The tour's tests: 104 of 104. The Python tests: 1,176 run, none failed, 2 skipped as slow.
- Clean: clippy on the workspace (every target and feature), the tour, the wild demo, the benches and `pncad-py`; every gate; `check-gate-features.py --members`; `work.py lint`; the doc gate's workspace pass.
- With the saved layout's read put back to `from_axis_and_reference`, `a_layout_saved_and_loaded_three_times_is_the_first_loads` fails on its second load.

The slow sets have not been run on this PR. The full doc gate fails on main's font readers, which this PR does not touch (`work/green/the-doc-gate-rejects-the-font-readers-ambiguous-line-link.md`).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs8owQU8YZBKYaCn9eB
