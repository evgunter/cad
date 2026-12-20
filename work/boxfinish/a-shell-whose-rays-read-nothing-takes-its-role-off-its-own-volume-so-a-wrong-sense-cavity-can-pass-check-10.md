---
id: a-shell-whose-rays-read-nothing-takes-its-role-off-its-own-volume-so-a-wrong-sense-cavity-can-pass-check-10
kind: issue
title: A shell whose aimed rays read nothing takes its role off its own signed volume, which a wrong-sense shell signs as its sense says, so a wrong-sense cavity can pass check 10
status: open
opened: 2026-12-06
priority: P1
cost: M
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
