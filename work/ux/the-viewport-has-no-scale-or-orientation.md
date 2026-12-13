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
