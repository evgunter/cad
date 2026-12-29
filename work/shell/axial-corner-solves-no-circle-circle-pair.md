---
id: axial-corner-solves-no-circle-circle-pair
kind: issue
title: the axial corner solve has no crossing of two circles, so a turned outline with a corner between two arcs does not shell
status: dispatched
opened: 2026-10-08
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
(`tangent_foot`, and `branch`'s side of the foot on a tie) was written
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
have their corner carried (`offset_axial::carried_corner`), and shell. What
is left is an outline with a corner between two arcs, which is ordinary to
draw: `shell` of the turned body refuses at every angle past the band, with a
text that says the surfaces are nearly tangent, parallel or miss, and none of
the three is so (`shell_smooth_joints::two_arcs_that_meet_at_an_angle_refuse`
pins it). The solve is the radical line against either circle, which is the
line and circle pair that the door has.
