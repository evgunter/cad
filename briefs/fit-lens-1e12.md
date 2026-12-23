# EMBEDCORNER: lens-1e12, fit to main (implementer brief, 2026-12-23)

Common terms: `briefs/duet-common.md` with the change `briefs/lens-1e12.md` makes (NO Co-Authored-By trailer in
lane commits; name no model). Lane name `lens-1e12-fit`. Branch `embedcorner/lens-1e12` (PR 9811), head
`5fb1e2e05a` (its last commit is the reviewer-comparison row, `docs/reviewer-compare-log/rows/PR-9811.md`; leave
that file alone).

PR 9811 now conflicts with main. While it was in review, another program moved the lens fixture out of the test
file into `crates/topo/src/lens_fixture.rs` (`topo::test_support::lens::{every_pose, sliver, Pose, Posed}`, commits
20a6d1d3d8 and 7f389498ca): `sliver` now takes an `above` closure that returns the split's refusal as its `Debug`
string, poses carry `p.pose` (`turns_the_axis()`), and `splitting::lens_rest_rows` shares the fixture at `f64`
only.

Merge `origin/main` into the branch (merge only) and resolve the conflict so the reviewed behaviour of PR 9811's
head holds on main's structure. Keep the pin in the test file
`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs` and do not edit `lens_fixture.rs` (another
program's source) unless there is no other way, which you then say: e.g. in `reads_it_in_every_pose`, at
`Interval`, for a pose that turns the axis, at ε exactly 1e-12, read the split's refusal through `above`, require
`the_sections_interval_width` (with its enclosure and `terminal_sliver` checks, unchanged) and skip the pose; at
every other ε call the fixture's `sliver` as main does. Use `p.pose` where the PR matched pose names, and check it
selects exactly the turned and mirrored poses. Keep the docs (pin doc, `CONIC`, removal condition) accurate to the
new layout.

Check: the row green at ε unset, 1e-6, 1e-12; M1 (the pin returns false) red at 1e-12; the review's
`LENS_KM=off` and `LENS_KM=narrow` variants red (your earlier mutants patch is at
`~/.local/share/cad-work/lens-1e12-fix-scratch/mutants.patch`; the review's at
`review/lens-1e12-measurement.patch` on `origin/embedcorner/review-lens-1e12`); `splitting::lens_rest_rows` still
green. Update the PR body's description of the change and its territory line to the new layout. Push, poll until
`gate ok` concludes, and report: head, `gate ok`, runs, files changed, and the resolution in a few lines. Do not
merge or comment on GitHub.
