---
id: carrier-on-surface-answers-unread-where-a-carrier-cannot-lie-on-the-surface
kind: issue
title: The parting reads a line on a spindle, and a closed marched loop on an analytic surface, as Unread(SplineFace), so valid unions refuse
status: open
opened: 2026-11-01
priority: P2
cost: E
refs: [the-parting-reads-no-edge-lying-in-a-face-no-record-names]
---

Found by the PR 6220 review (2026-11-01), unsure whether it bites:
`slit::carrier_on_surface` documents `None` as "nothing here reads",
yet it also answers `None` for a line on a sphere or a torus, which is
decidably not on. CLEAVE's PR 6177 has the same shape. A caller that
treats `None` as "refuse, unread" would refuse where the answer is a
plain `false`. Goes away if the parting reads edge-face records only
(`the-parting-reads-no-edge-lying-in-a-face-no-record-names`); until
then, split the two answers or say at the site which callers rely on
the conflation.

## 2026-12-11: where it stands (SECTARMS `sectarms/join-spline-edge-in-face`)

Swept `slit::conic_or_line_on`'s arms against the curve × face table
(`geom_brep::curve_face::route`). A line on a sphere or a torus now
reads `Off` by degree. That lane's PR reads two more pairs: a NURBS span
against a plane by the composite door (where its net does not clear
the plane), and any carrier against a spline face by the spline-face
arm (`slit::chart_crosses`).

One pair the sweep leaves: a `Curve3::Periodic` carrier (a marched
closed section loop) falls to the last arm against every surface. It
reads `Unread(EdgeInFaceGap::SplineFace)` even against an analytic
surface, which mislabels the gap, and the table routes it unbuilt
everywhere (`PERIODIC_READS_ITS_VIEW`). Its clamped view
(`PeriodicNurbs3::clamped_view`) would read as a NURBS span does
(`slit::marched_rider` reads one that way). `sectors::closed_reach` is
the caller that hands this reading a closed carrier.

## 2026-12-23: a line against a spindle takes the same arm (BOXES, PR 10081)

`conic_or_line_on` reads a line on a sphere or a torus off by degree and
has no arm for a `Surface::Spindle`, a sheet of the same quartic. The
pair falls to the last arm and reads
`Unread(EdgeInFaceGap::SplineFace)`, though neither is a spline. A union
of a partial revolve's lemon or apple meets it: the wedge's straight
edge runs along the axis, apex to apex, so both its ends lie on the
wedge's own spindle face. (Read off a debug print in the arm, on two
such unions.) In 600 random poses of sphere and spindle bodies, 24
unions refuse so, five of them before that PR and 19 where an earlier
door had refused. No sampled point lies in both bodies of any of the
24, so each is a union the parting stops, not a wrong answer. Adding
`Spindle` to the degree arm would read it; untried.

Re-banded P4 → P2 (2026-12-24, tracker clean-up): valid unions refuse on it (24 of 600 random sphere and spindle poses). What remains is two carriers that fall to `slit::conic_or_line_on`'s last arm: a line on a `Surface::Spindle`, and a `Curve3::Periodic` carrier on an analytic surface. A line on a sphere or a torus already reads off.
