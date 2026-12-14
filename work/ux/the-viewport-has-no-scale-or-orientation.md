---
id: the-viewport-has-no-scale-or-orientation
kind: issue
title: the viewport has no grid, axes or scale, so a 2.5 mm square and an 80 mm plate look the same size
status: review
opened: 2026-12-10
priority: P2
cost: M
pr: 8981
branch: ux/viewport
---

## Finding

The viewport draws bodies and profiles on a plain background. Zoom
to fit after every change means a 2.5 mm square default
(`Add rectangle loop`) and an 80 mm plate both fill the window, and
nothing says which plane a new profile is on or which way +x points.
Some edges are drawn green (the plate's bottom edges, the revolve's
seam) with nothing saying what green means.

## Fix

An orientation triad in a corner, a ground grid with its spacing
labelled in the working unit, the sketch plane drawn while a profile
is being edited, and a legend (or hover) for the edge colours.

## Landed (`ux/viewport`)

An orientation triad in the viewport's lower-left corner (each world
axis as it points on screen, labelled, the ones pointing away dimmed)
and a scale bar in its lower-right (the longest 1-2-5 length under
120 pt at the orbit target's depth, said in the working unit)
(`pane::viewport::paint_bearings`). Neither uses red.

The green edges are profile outlines (`Theme::profile`) lying on body
edges: the plate's section at its bottom face, the revolve's profile at
its seam.

Still open: a ground grid, the sketch plane drawn while a profile is
edited, and a legend (or hover) for the line colours.
