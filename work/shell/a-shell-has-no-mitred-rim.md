---
id: a-shell-has-no-mitred-rim
kind: unit
title: An opened shell has no mitred rim, so the shells of a part's pieces do not fit together
status: parked
opened: 2026-12-26
priority: P1
cost: H
blocked_on: [a-wall-does-not-end-square-at-an-opening]
---

## What is owed

The mitred end of `crates/geom-brep/README.md` (O4, *Opened*): beside an
opened face, a wall ends on the strip from their edge to that edge's place
in the closed hollow. It is the one mode in which the walls of two separate
sets of faces fit together, as the panels of a box do, and in which neither
a smooth edge nor a corner of unequal walls is a special case.

## What the build has to do

- **Move every face by `t`, opened ones included**, as the closed shell
  does. Take away each opened face with its moved twin, and join their
  outlines by one strip for each edge and one edge for each corner. An edge
  between two opened faces goes, with no strip.
- **The strip is** a plane between two parallel straight edges, and a cone,
  a cylinder or a plane between two coaxial circles. Beside a cylinder that
  lies along a flat face it is the chord of the surface at equal distances,
  which is a parabolic cylinder, and the two strips of a joint are still one
  surface.
- **Refuse, typed**, and name square or flat: where there is no closed
  hollow, as in a tray no deeper than `2t`, and along an edge whose strip is
  of no kind that the kernel has, as on an oblique section of a cylinder.

On 1,902 random openings (2026-12-26, `log.md`) the closed shell exists for
1,880, so that is the most that this mode could open there.
