---
id: a-deflated-root-and-a-lines-cone-root-are-still-refused-for-their-place-along-the-curve
kind: issue
title: A deflated root of a conic and a line's root on a cone are still refused for their place along the curve
status: open
opened: 2027-01-02
priority: P3
cost: M
---

Two readers of a cone still refuse a root because nothing shows how near it lies to the true one **along the curve**:

- a conic through the apex, whose other two roots are read from the deflated harmonic (`conic_quadric.rs`, `deflated_roots`, `ConicQuadricRead::ConeRootSlack`);
- a line (`line_quadric.rs`, `cone_roots`, `LineQuadricRead::ConeRootSlack`).

The conic's own ladder asked the same and no longer does. Its argument holds for both: no reader of a crossing needs that distance (`crates/geom-core/README.md`, "Re-posing, never charging"), a root is asked its distance off the cone, and over the stretch that its rounding leaves it the curve is within that rounding of the cone. A plane's, a sphere's, a wall's and a torus's readers ask nothing of it.

**What each needs first.** The deflated root's bracket, a definite change of the cone's residual on both sides, stands without the slack, so what is left is to ask its distance off the cone. The line's two roots come in closed form with no bracket, and its slack is handed on with each root, so its callers are read first.

**Done when** neither row is left, with each reader's draws judged by the exact oracle as `curve_face::cone_root_rows` judges the ladder's.
