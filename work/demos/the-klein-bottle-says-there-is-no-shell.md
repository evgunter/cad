---
id: the-klein-bottle-says-there-is-no-shell
kind: unit
title: klein.rs doubles every offset by hand because 'there is no shell'; there is one
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11611
priority: P2
cost: M
---


Found by the DEMOS audits of 2026-12-26 (read-only: from the code and the tests' names, nothing was run). `demos/tour/src/klein.rs` says there is no `shell` verb to call. `pncad::topo::shell` and `shell_open` exist, and `teapot`, `fivewall` and `torusvessel` use them. Try the bulb as a shelled solid. Its joints are tangent, which may still refuse: if so, the refusal is pinned live and its row cited, in place of the stale text.

**Closed 2026-12-26.** `shell` refuses the solid bulb twice, at a smooth
joint and at the tube's end, and `tests/klein.rs` pins both:
[a-smooth-joints-corner-refuses-on-a-gap-of-one-rounding](../shell/a-smooth-joints-corner-refuses-on-a-gap-of-one-rounding.md),
[a-wall-does-not-end-square-at-an-opening](../shell/a-wall-does-not-end-square-at-an-opening.md).
So the scene draws the wall's own section and turns it once, with a gap
comment that cites the two rows.
