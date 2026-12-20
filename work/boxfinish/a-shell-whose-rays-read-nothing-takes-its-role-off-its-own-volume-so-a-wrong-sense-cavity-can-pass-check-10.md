---
id: a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10
kind: issue
title: A shell whose aimed rays read nothing takes its role off its own signed volume, which a wrong-sense shell signs as its sense says, so a wrong-sense cavity can pass check 10
status: closed
closed: 2026-12-20
opened: 2026-12-06
priority: P1
cost: M
<<<<<<< HEAD
design: true
=======
parent: a-spline-faces-material-side-is-read-by-no-sense-gate
>>>>>>> origin/main
---



Found by the reader door's unit
(`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`,
2026-12-06), under a first cut of the door that dropped every aimed
ray's answer whose frame held an escalation.

## What happened (measured, under that first cut)

`sweep` `spline_subtract_intersect_census::a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate`,
at ε 1e-6, the witness ε and 1e-12 (CI run 47609524581, `test
(kernel)`): a brick less a prism leaves a cavity bounded by four NURBS
walls and two caps; the four walls' senses are flipped, so the cavity's
shell is wound the wrong way. On main the side reader's aimed rays
across the flipped walls read the shell's side as `Out`, check 10
counts two outer shells, and `topo::finish` refuses
(`SolidOuterShells`). Under the first cut every ray's answer was
dropped (each had caught an in-band reading of its own), the reader
fell back on the shell's volume, the volume's sign read the role
`Void`, and the at-rest gate ACCEPTED the wrong-sense cavity.

## The site

`topo::props::shell_role` → `shell_role_reading`, whose fallback
(`shell_volume_role`) is the last attempt of the side reader
(`side_reader::side_at_infinity`): it reads a shell's role off the sign
of the shell's own volume, and a shell wound the wrong way signs its
volume as its winding says, so the fallback reads the role the winding
claims rather than the side the geometry has. Check 10
(`validate::shell_winding_errors`) then counts roles and finds nothing
wrong. The fallback is an answer, not an unanswered reader going on:
the side reader answered by its volume.

## On main

Reachable in principle without the door: a wrong-sense shell every one
of whose aimed rays is set aside (a graze, a corner or wedge, a face
the ray test cannot read, a crossing in band) takes its role off its
volume the same way. Not exhibited on main through the public doors: the
fixture above has rays that read on main, and no fixture whose every
ray is set aside on a wrong-sense shell was built.

## What a unit owes

Whether the volume may answer a role at all for a shell whose winding
is not yet checked (the volume reads orientation, the rays read
geometry), or check 10 / check 7 must read the shell's winding against
the role some other way; a row that builds a wrong-sense shell whose
rays all set aside and pins the gate's refusal. (BOXFINISH reader-door
lane)

## 2026-12-20: re-taken after the two doors

**STANDS.** The reader door (PR 8457) rebuilt the side reader's
attempts. The rays, then the volume, are tried in turn through
`read_in_turn`, and the volume is still the last attempt.
`props::shell_role_reading` (props.rs:7413) still falls back on
`shell_volume_role` (props.rs:7467), the sign of the shell's own
volume, which a wrong-sense shell signs as its winding says. The door
as shipped does not drop a ray's answer whose frame caught an
escalation, which was the first cut that exposed this.

Measured on main `3cee88e99a`: `sweep`
`spline_subtract_intersect_census::a_cavity_with_its_spline_walls_unreversed_is_refused_at_the_gate`
passes at ε 1e-9, 1e-6 and 1e-12: its rays read, and check 10 refuses
the wrong-sense cavity (`SolidOuterShells`). As before, no fixture with
every ray set aside on a wrong-sense shell exists, so the hole is shown
by the code, not by a body.

**The smallest unit that would close it** is the row's own. First, a
row that builds a wrong-sense shell whose every aimed ray is set aside,
and pins the gate's refusal; it is red today if the reasoning holds.
Then the role read so the volume cannot answer it for an unchecked
winding. It needs a design fork, which the row names: may the volume
answer a shell's role at all before the shell's winding is checked
(the volume reads orientation, the rays read geometry), or must check
10 or check 7 read the winding against the role another way?

## 2026-12-20: exhibited through the public doors

Built and pinned red by `sweep`
`spline_subtract_intersect_census::a_wrong_sense_cavity_whose_rays_are_all_set_aside_is_refused_at_the_gate`
(`#[ignore]`d, its run command in the attribute). `brick ∖ needle`:
the loft prism's sections scaled to a needle `60ε` across, cut from the
brick `[−1, 1]² × [−1, 3]`, builds a cavity whose four NURBS walls carry
`sense = false`; flipping each back with
`Body::flipped_face_sense_for_tests` (as the sibling row does) winds the
cavity's shell the wrong way. On main `69edb32daf`, at ε 1e-6, 1e-9 and
1e-12 alike:

- `topo::test_support::shell_aims` reads the cavity's shell
  `Unread { aimed: 6, .. }`: every aimed ray at its six faces is set
  aside (the first is `Crossing(Escalated ..)`, a crossing in band of a
  face's boundary).
- The shell's volume reads `Void`: `topo::test_support::volume_role_reading`
  of the whole body is bit-identical before and after the flip (read at
  ε 1e-9), because a
  spline face's flux is winding-derived and reads no `sense`.
- `topo::finish` ACCEPTS the body.

The window is the width alone: needles `20ε` to `200ε` across are accepted
at each ε, and from `600ε` across the rays read the flipped walls and the
gate refuses `SolidOuterShells`, as the thick sibling is refused.

Two things the reasoning above did not say, measured on the same probe:

- **Check 6 is no backstop on a spline face.** Flipping one wall of a
  cylinder, a cone or a torus cavity refuses `CurvedSenseInverted`, and a
  flipped planar face refuses `LoopRoleInverted`, whatever the rays read;
  check 6 skips spline charts (RESTFRONT's
  `a-spline-faces-material-side-is-read-by-no-sense-gate`), so on a NURBS
  wall check 10's role count is the gate's only reading.
- **A spindle shell is not this hole.** A lemon cavity casts no ray (its
  spindle face is a limit), but its volume reads the spindle's `sense`, so
  flipping it reads the role `Outer` and the gate refuses. A spindle face
  cannot share a shell with a NURBS face through the boolean doors: the
  operand gate refuses spindle × plane and spindle × NURBS
  (`CurvedPairUnsupported`).

**Over a box** the needle is not admitted yet: at `Sym<Interval>` the
needle and the brick finish but the subtract runs past 10 GB
(`a-box-scalar-subtract-of-a-needle-loft-out-of-a-brick-runs-past-ten-gigabytes`).
At a point `Interval` (the needle `200ε` across, ε 1e-9) it builds
and the gate accepts the wrong-sense cavity as at `f64`. A 0.6-wide prism at `Sym<Interval>` builds and its
wrong-sense twin is refused (its rays read).

## Closed

Closed 2026-12-20 into
`a-spline-faces-material-side-is-read-by-no-sense-gate`, by the
designers' ruling recorded on `analysis/design-fork/shell-role-before-its-winding`:
the role reader stays as it is, and a wrong-sense shell is refused
face by face at check 6, before check 10 counts roles. Every face kind
now has an arm of check 6 that reads its sense against its traversal,
spline walls included, and each arm has a residue it exempts: the
planar arm's is RESTFRONT's `check-6-planar-arm-skips-ellipse-and-nurbs-loops`,
the spline reading's is RESTFRONT's
`a-wrong-sense-spline-wall-whose-loops-wind-a-closed-channel-passes-check-6`
and, for every wall with a collapsed side, BOXFINISH's
`a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it`.
A shell wound the wrong way reaches check 10 only through such a face. The needle
row above is on, its every ray still set aside, and refused at check 6
by each flipped wall.
