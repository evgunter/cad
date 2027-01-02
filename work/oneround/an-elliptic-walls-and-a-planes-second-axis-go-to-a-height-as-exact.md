---
id: an-elliptic-walls-and-a-planes-second-axis-go-to-a-height-as-exact
kind: issue
title: An elliptic wall's and a plane chart's second axis go to a conic's height as exact
status: open
opened: 2027-01-02
priority: P3
cost: E
---

**`geom::Position::height` is handed a surface's second axis as its exact direction, and that axis is a rounded `axis × û`.** Three places: `curve_face/conic_elliptic.rs:74` and `elliptic_wall.rs:383` (an elliptic wall's `v_ref`), and `pcurve_cache.rs`'s plane arm (`normal.cross(u_ref)`). So the height's bound holds for the stored axis and not for the exact product.

Found in the review of PR 12446, which mended the same thing for a conic's own second direction. There, 1,000 of 1,000 drawn heights along an elliptic wall's `v_ref` were off the exact product's by more than their bound. By the review's reckoning the gap is the cross product's rounding times the distance, about 1e-15 m at 10 m. No answer is known to move, and none was looked for.

**Done when** each of the three reads its height within a bound of the surface as stated, or the stored axis is said to be the surface's, with the reason.
