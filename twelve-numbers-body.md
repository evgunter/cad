# oneround: no door takes twelve numbers as a rigid motion

Items: `work/oneround/no-door-takes-twelve-numbers-as-a-rigid-motion.md` and `work/oneround/a-reference-along-its-axis-is-admitted-at-the-least-band-by-its-own-rounding.md`, both closed here. This is the second of two PRs; the first is PR 10790, merged. The rule is ratified (Ev, PR 9007; geom-core README, "A stored frame").

## What changes

- **`RigidMotion::check_rigid` is gone**, with its rounding charge, `NotRigid`, `Undecided`, `RigidCheck` and the words that explained them. `RigidMotionError` is `NonFinite` alone. A mirror, a scale and a shear cannot be spelled.
- **STEP's import reports no move of a placement that it squares.** `PlacementReMinted` is gone: a STEP `direction` is a ratio vector, so building the frame is what the file means. Reading an assembly's placement as the identity keeps its report, now `PlacementSnappedToIdentity` with the size of the move. The frames themselves are main's, bit for bit.
- **A reference that is a multiple of its axis refuses** (next section).
- **A decided mint asks its origin finite.** The five mints that can refuse now refuse an origin that is not a finite number (`OrthoAxis::Origin`), as the type's own doc promised. A saved layout frame at no place is skipped by name.
- **The solver hands out motions.** `SolvedPoses`, `Seat` and `turn_onto` carry a `RigidMotion`. `editor_core::Frame` is gone, and `rotate_then_translate` and `rotate_by_turns_then_translate` write a pose as an author does.
- **The viewer's display frames are motions**, so `display::rigid_of` and `NonRigidFrame` are gone.
- **A saved layout holds `origin`, `axis` and `reference`**, the frame's own numbers, and is read by `RigidMotion::from_stated_directions`, as STEP's import is. So saving and loading over and over moves nothing after the first load, and that load moves an axis by rounding alone.
- **Python's `Frame` wraps a `RigidMotion`** and reads its columns out.

## A new refusal

A cylinder 2.5 m in radius and 1 m tall, placed in a STEP file with axis `(0.1, 0.2, 0.3)` and reference `(0.3, 0.6, 0.9)`. The reference is three times the axis, so the two state no frame (ISO 10303-42 says that they are not parallel). It used to import, with a seam direction that is in no file, reported as re-minted. It now refuses as a malformed `AXIS2_PLACEMENT_3D`, as `(0, 0, 1)` with `(0, 0, 3)` already did.

`RigidMotion::residual`, which every decided mint goes through, first asks whether two parallel vectors round to the stored pair. Each of the six numbers is opened to the floats either side of it, as an `Interval`, and the pair lies along one line where every component of the enclosed cross product holds zero. The part square to the axis is then zero, and the decision that was there already refuses it. There is no new door and no new decision, and nothing at `f64` holds a bound.

Admitted before and after, of 20,000 drawn axes each:

| pair | before | after |
| --- | --- | --- |
| unit axis, times 1 | 3,512 | 0 |
| unit axis, times 2 | 3,475 | 0 |
| unit axis, times 3 | 14,741 | 0 |
| unit axis, times 0.1 | 14,399 | 0 |
| unit axis, times π | 14,498 | 0 |

A pair that is truly off parallel is admitted as before from 2⁻⁵⁰ rad (9e-16) up; below that some refuse.

**A file that prints few digits is still placed as stated, with no report.** Where the two printed directions are no multiple of each other, they stand about a unit of the last digit apart, and their frame is the one that the file states. (Six digits, times 3: 19,935 of 20,000 are placed, against 19,990.)

**The kernel's own callers.** At the run's band a pair this near parallel already had no decided part square to its axis inside the session box: 1e-15 rad over 1,000 m is 1e-12 m, inside the tightest band. The callers at the least band are a conic's frame, which already decides the reference's tilt at its rounding just after; a spiric's, whose seam is decided square just before; and a circle on a surface, whose reference runs from its centre to a point on it. By reading, none makes such a pair at a realistic size.

**What it costs.** One check takes about 0.2 µs (a mint goes from about 0.14 to 0.34 µs, release build). A union of a slab and a cone-shaped rod through it asks it 34 times in 12 to 15 ms, about 0.05%, and the difference is lost in the run-to-run noise. A union of two bricks asks it no time at all.

## What someone using it will notice

- **An old layout file loses its moved positions.** Each of its frames is skipped and reported by name, and those bodies are drawn where the document puts them.
- **Written poses and the solver's turns differ from main's in the last place**, since each is a stepped motion now. Of 60,000 drawn, 51,056 written poses and 29,664 turns differ, by at most 7.8e-16 and 6.7e-16 an entry, and so do the columns that Python's `Frame.columns` reads.
- Where a copy is seated by a half turn, the orientation written can be the inverse of main's (43 of 60,000 drawn seats). Both seat it rightly; filed as `work/msolve/seated-picks-an-orientation-by-its-last-place-where-a-half-turn-ties.md`.
- A STEP reference that leans off square is built with no report.
- A free move typed with an infinite number refuses `FrameNotFinite`.
- In Python, `Frame.translation` can raise `FrameError` with the variant `non_finite`. The tag `not_rigid` is gone.

## Choices to check

- **The suites' door**, `geom_core::test_support::try_rigid`, **reads its margins a metre from the origin.** The item says that it asks at the band alone. Levered by the session box, an honest rotation is past the zero at ε 1e-12. It steps what it admits until a step brings it no nearer square. Test builds only.
- **A second test-only door keeps a frame's bits** (`geom_core::test_support::stated`, under `geom::Frame::admitted`), where the frame stands within the 4 u that every mint keeps. Rows that pin an oracle to a stored frame's last places need it.

## Rows restated

- `a_seam_split_at_a_node_stands_on_the_sections_node_point` compared the vertices with a section read over another region than the boolean's. The node's last place turns on that region, so the row matched by luck. It now asks that both operands hold one point, bit for bit, within 4 ε of the node.
- `a_heights_bound_holds_on_an_admitted_skewed_frame` holds the bound for leans of up to 6 u, where it was 28 u: the frames further off are not stored.
- Rows on the removed door are gone. The scale and mirror rows of a free move became a row on a number that is not finite.
- The lily's wall 4 (a lantern stretched into a bud) has nothing left to refuse, so the tour says it as an absence.

- `profile/tests/sketch_plane.rs`: the `Interval` round trip compares as numbers where it asked for every bit, and the `Dual64` one compares with the suites' door's `f64` answer. The door that kept what it was given is gone.
- `step-import`'s `a_step_placement_is_built_by_its_axes` and `the_interpretation_layer_reads_the_file_at_its_band` ask for no report where a placement is squared, and the first now also refuses a multiple of a tilted axis.
- `bool3_torus_doors` takes its pose through the stepped door.
- Two `geom-core` rows admitted a pair that was parallel to rounding as their nearest-parallel case. They now use pairs a few roundings off.
- The Python binding census drops `FrameFault` and says how Python spells the two doors that write a pose.

## Checked

On `2cc805c817f`, which holds main as of `4e3bb727fd0`:

- Clean: every gate; `check-gate-features.py --members`; `work.py lint`. Clippy on the workspace (every target and feature), the tour, the wild demo and the benches was clean on `405484eb986`, which differs from it by one restored test constant.
- `geom-core` and `step-import`'s fast sets on `405484eb986`: 2,295 of 2,295.
- With the suites' door taking one step, `the_suites_door_settles_at_a_coarse_band` fails; with the origin not asked, `a_decided_mint_refuses_an_origin_that_is_not_finite` fails.
- With the saved layout's read put back to `from_axis_and_reference`, `a_layout_saved_and_loaded_three_times_is_the_first_loads` fails on its second load.
- Running: the workspace's fast sets, this PR's rows at the other two ε, the slow rows, the doc gate, the tour's tests and the Python tests.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01EdpJs8owQU8YZBKYaCn9eB
