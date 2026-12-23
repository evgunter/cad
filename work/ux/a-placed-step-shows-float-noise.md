---
id: a-placed-step-shows-float-noise
kind: issue
title: a step placed where it stands shows its number with float noise (0.006000000000000001 m)
status: closed
opened: 2026-12-13
priority: P2
cost: E
branch: ux/number-fields
closed: 2026-12-23
pr: 9997
---

Found driving `ux/profile-rows` at 1400 × 900: a path loop `start at`,
`arc` (bulge 0.5 to `(0.01, 0)`), then `line to` picked on a row
inserted after it. The `line to` is placed off the arc's end
(`viewer::sketch::placed_step`, `sketch::replaced`), and its y field
reads `y = 0.006000000000000001 m`: the placement's own arithmetic
(a chord-length offset off the arc's end tangent), shown at the
field's full precision.

A default a person did not type should read as a number they would
have typed (the ruling `creation-defaults-the-author-would-not-keep`
records: "sensible and minimal"). The placement could round its
numbers to the notation's tick (`props::drag_tick`) or to a few
significant digits of the drawn extent it already sizes against
(`within`), as the revolve default once rounded outward to a round
number. Whether the field's formatter should also stop showing
sixteen digits of an authored number is a separate question for the
value field (`widgets::value_field_ops`).

## Closed (2026-12-23)

PR 9997. A placed step's numbers are round in the working unit wherever the
rounded step still builds. It is the leg from the pen that is round, so a leg
off an odd start stays square.
