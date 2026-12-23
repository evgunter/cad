---
id: the-bound-sides-slack-of-exactly-zero-is-read-at-f64-and-not-over-a-box
kind: issue
title: bound_side reads a tie's slack as absent only where it is the point zero, so a side f64 reads can be unresolved over a box
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found by BOXFINISH's corner-gap unit's sweep. Read from the code, not
driven to a document.

`topo::bound_side`'s descent (`crates/topo/src/bound_side.rs`,
`over_slack`) takes a tie's slack as nothing only where `point_value()` is
exactly `0.0`. The slack is twice a cone's `tie`, the greatest distance
from the cone's point to its sectors' apexes (`Cone::of`,
`metric::Reading::tied`). Two apexes computed two ways can be one double
at `f64`, a tie of zero, and two enclosures over a box, a tie with width.
There a conic bound's bend on a plane that `f64` reads as
`Descent::Leaves(side)` reads as unresolved. It is one-sided: the box
refuses a side, and never reads another one.

**What done is.** The bend read against the slack at every scalar, with no
branch on the slack being the point zero; or a row showing that the two
lanes read one side.
