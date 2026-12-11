---
id: carrier-on-surface-answers-unread-where-a-carrier-cannot-lie-on-the-surface
kind: issue
title: carrier_on_surface answers None (unread) for a pair that is decidably not on, such as a line on a sphere or torus, conflating cannot-lie with unread
status: open
opened: 2026-11-01
priority: P4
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
