---
id: an-ellipses-chord-step-is-finer-than-its-sag-needs
kind: issue
title: An ellipse edge is cut into a/b times the chords its sag needs
status: open
opened: 2026-12-24
priority: P3
cost: E
---

`ellipse_step` (`crates/mesh/src/sizing.rs`) sizes an ellipse's chords by the
second derivative `major·(major/minor)²`. That is the bound for a step in arc
length. The step is in the ellipse's own parameter, whose second derivative
is `(a cos θ, b sin θ)`, at most `major`, so `curvature_step(target, major)`
holds the sag. The excess is `major/minor` times the chords: three times on
an ellipse of ratio 3.

Its doc argues from the arc length and the greatest curvature, multiplied,
which are reached at different points.

An elliptic cylinder's interior is sized by its sag
(`cert_elliptic_cylinder`, `crates/mesh/src/cert.rs`), so its rims are the
finer of the two and set the wall's triangles.

## Done when

An ellipse's chords are sized by `major`, a dense sampling of every chord
stands within the target, and the baselines of the cut cylinder's bodies are
re-pinned.
