---
id: a-chord-run-back-along-a-shared-row-keeps-the-rows-forward-images
kind: issue
title: A chord run back along a shared row keeps the row's forward images
status: open
opened: 2026-12-24
---


A boolean's chord along an edge may run that edge from its other end.
`run_back` (`crates/topo/src/chord_join.rs`) then reverses the carrier and
negates its interval, and `chord_description` hands an `Intersection`'s
selector on as it stands. A shared row (`geom_brep::SharedRow`) holds its
two images on the edge's own parameter, so over the reversed carrier both
name points of the row's mirror in the parameter and not the edge's.

Found by reading, and not reproduced. The certificate compares the images
with the carrier, so what is expected is a refusal of a valid boolean and
not a wrong body. `along_edge_spec` replaces a line's or circle's copy
beside a spline wall by a scaffold, so the case needs another carrier
there, or a shared row between two analytic faces (a blend's section
edge).

A band's row (`BandRow`) has the same need and is turned by `turned`,
beside `run_back`. The cure is the same arm for a shared row, each image
restated at `−t`.
