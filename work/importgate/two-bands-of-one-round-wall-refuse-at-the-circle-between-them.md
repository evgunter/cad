---
id: two-bands-of-one-round-wall-refuse-at-the-circle-between-them
kind: issue
title: A round wall of ours that stands as two bands on one cylinder refuses to re-import at the circle between them
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11733
branch: importgate/two-bands
priority: P0
cost: M
---

Found by the STEP round-trip survey (2026-12-26), on the corpus documents
`revolves_on_one_axis` and `axis_projection`.

## What

Two rings of one bore on one axis, one stacked on the other, unite. The bore's
wall stands as **two faces on one cylinder**, with the circle where the rings
met between them (`a-wall-on-a-carrier-that-is-not-simply-connected-keeps-the-period-skip`
is why it does not become one). The body is valid and exports. Import refuses
it at every ε:

    NotYetSupported: edge #13: a curve inside one cylinder that no generator of
    it through its ends holds at the file's band

`deferred_carrier` in `crates/step-import/src/build.rs` builds an edge between
two faces of one surface from that surface's straight generators and nothing
else (on a cylinder, a ruling). A circle about the axis is as much a curve of
the chart (an iso of v). A sphere's parallel and a torus's two circles are
among the generators it tries already.

It names `an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses`, whose
subject is a section of two surfaces. Here there is one surface and no section.

Nothing is missing past the build. The kernel certifies such an edge: a curve
of one surface's chart, splits on one surface among them, is
`Chart(ChartCurve)` (`docs/DESIGN.md`, the table of descriptions), which is how
the native body holds this one.

Two corpus documents of 35 stop here. No body of the survey's random families
did, since none stacks two rings of one radius.

## Done when

A cylinder's and a cone's parallel are among the curves an edge inside one
surface may be, and the two documents come back. If the merge above lands
first, the kernel no longer writes such a wall, but other tools still do.
