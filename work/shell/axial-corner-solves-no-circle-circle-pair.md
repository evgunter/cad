---
id: axial-corner-solves-no-circle-circle-pair
kind: issue
title: the axial corner solve has no crossing of two circles, so a turned outline with a corner between two arcs does not shell
status: closed
opened: 2026-10-08
closed: 2026-12-29
priority: P1
cost: M
refs: [shell-of-a-tangent-dome-refuses-at-the-axial-corner]
branch: shell/axial-corner-pairs
---


`topo::offset_axial`'s profile solve has no circle–circle pair:
`transversality` answers `None` for one ("a form the corpus has no
fixture for, so it is not written"), `roots` gives none, and the pair
is skipped. A corner where only two circle profiles meet — a sphere and
a torus, or two tori — has no pair
to solve, and refuses with the no-resolvable-pair text.

Its TANGENT case has no arm either. The line–circle tangency fallback
(the pair's foot, and `branch`'s side of it on a tie) was written
for line–circle pairs only, so a sphere tangent to a torus at a rim, or
a torus tangent to a sphere, has neither the transversal solve nor the
tangent one. That is the blind spot of the sweep that closed
`shell-of-a-tangent-dome-refuses-at-the-axial-corner`.

The item: a door-built body with a circle–circle corner (the C5 table
or the teapot corpus may hold one), measured; then the pair's
transversal solve (the radical line against either circle) and its
tangency arm (the contact point on the line of centres — compare
`work/tang/decided-tangent-point-is-the-radical-foot.md` for where
that point should sit when the tangency is decided inside the band).

- 2026-11-02 — moved from SHELF to SHELL by `git mv` when SHELF merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SHELF had fallen far under it).

**Narrowed 2026-12-28 to two circles that cross.** Two that meet smoothly
have their corner carried, and shell. What
is left is an outline with a corner between two arcs, which is ordinary to
draw: `shell` of the turned body refuses at every angle past the band, with a
text that says the surfaces are nearly tangent, parallel or miss, and none of
the three is so. The solve is the radical line against either circle, which is the
line and circle pair that the door has.

**Closed 2026-12-29** by `shell/axial-corner-pairs`, and not by the radical
line. One function answers every pair of profiles (`offset_axial::meet`): the
old corner is followed as its curves move, in closed form, and keeps the
sense they cross in. A line is a circle of no curvature there, so two circles
have no arm of their own. Rows: `shell_smooth_joints`
(`pieces_that_meet_at_an_angle_shell`, `a_lens_shells`,
`a_wedge_whose_arcs_meet_at_an_angle_shells`,
`pieces_that_meet_at_an_angle_move_by_their_own_amounts`), and read back from
STEP `two_arcs_that_meet_at_an_angle_shell_when_read_back`.
