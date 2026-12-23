---
id: a-spline-lofts-mirror-row-takes-half-an-hour-at-1e-12
kind: issue
title: sweep's a_spline_loft_mirrors_to_its_image takes about half an hour at ε 1e-12, against 40 s at the default
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Filed by PCERT (2026-12-23), measured by the lane of PR 10073.

`crates/sweep/tests/a_mirrored_body_is_its_image.rs`, `a_spline_loft_mirrors_to_its_image`
(slow set), passes at `CAD_TOLERANCE_EPS=1e-12` in 1,989 s on main `7f0c81b154`, and in
1,947 s on PR 10073. At the default ε it takes about 40 s. Neither machine was idle. The
nightly runs the 1e-12 row in five parts, and the part that draws this test carries it whole.

Not traced: whether the time is in the mirror, in minting its rows, or in the at-rest checks.

## Fix

Profile it at 1e-12, and fix the cause if one stage takes nearly all of it. Otherwise make
the row's loft smaller.
