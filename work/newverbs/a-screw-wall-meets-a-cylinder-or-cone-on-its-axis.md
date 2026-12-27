---
id: a-screw-wall-meets-a-cylinder-or-cone-on-its-axis
kind: unit
title: A thread meets a coaxial cylinder or cone, so a chamfered or countersunk mouth can be threaded
status: open
opened: 2026-12-24
parent: a-thread-cannot-be-authored
priority: P0
cost: H
---

The prototype proves a coaxial cylinder clear and knows no crossing with one
or with a cone, so a chamfered hole and a countersink were never tried.
Where a screw meets either is a curve known in advance.

<<<<<<< HEAD
**The first case is the ordinary bolt**, which is why this is P0 (from
PR 10724, 2026-12-24): a shank of the thread's own major radius, or of any
between root and crest, joined on the thread's end, and a blank of that
radius less a die. Both refuse, typed. The shank's rim runs along the
crest's own arc in the end plane that they share, or crosses the section
there. A shank wider than the crest or thinner than the root joins.
=======
**A cylinder as wide as the thread is one of these, and the common one.**
Joining a bar on a thread's end works where the bar is wider than the crest
or thinner than the root. A shank of the crest's own radius, or of one
between, refuses (`PairRefusalSite::ScrewStand`): in the plane that the two
ends share, its rim runs along the crest's arc or crosses the section. So
does a blank of the crest's radius less a die. The operand gate reads the
stand of the bar's face to the wall (`geom_brep::screw_stand`), and a bar
that touches the wall only in that end plane is refused there with the rest.

Tried at one turn, pitch 1 mm and thread depth 0.54 mm. A shank of radius
3.0 mm joined on the thread's end refuses where the crest is at 3.0 mm and at
3.2 mm (root at 2.66), and joins where the crest is at 2.95 or 2.8 mm, or the
root at 3.06 or 3.96 mm. A blank less an M6 die (crest 3.0 mm) refuses at
2.9 and 3.0 mm and cuts at 3.05 and 3.3 mm.

**What there is to build on**, from
`a-screw-wall-cut-square-keeps-its-screw`:

- `geom_brep::screw_stand::screw_stand` is the one reading of how a wall
  stands to a surface, and the operand gate, the section, the chord and the
  dismissal of an edge all take its answer. A cylinder within the wall's
  radii (`ScrewNet::radii`) answers `Crosses` in `Standing::cylinder`, and a
  cone always does. A new answer goes in there: a column of the wall's chart
  (`u` where the section reaches the radius) for a cylinder about the axis,
  and a curve of the chart for a cone. Each reader's `match` then names it.
- `boolean::reduce::first_unsupported_pair` is the gate that refuses
  `Crosses`. A shank that only touches in the shared end plane may need no
  section at all, only a gate that knows that the two faces meet nowhere but
  there.
- `pair_section::spline_implicit::classified` dispatches the section to
  `square_row::section` by the pose's `row`, and `ssi::square_row::limbs` is
  the certificate read off the control points alone. A column wants the
  same two beside them.
- `chord_join::carried_chord_spec` states a chord as the wall's own row
  (`Pcurve::iso_row`), and `run_back` turns one round. A column is stated the
  same way.
>>>>>>> origin/main

**Review: dual, letter H.**
