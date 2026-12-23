---
id: a-line-on-a-cone-is-read-as-a-ruling-unchecked
kind: issue
title: The contact reader takes a line on a cone to be a ruling without checking it, and its held normal misses an apex the line passes beside
status: open
opened: 2026-12-21
priority: P3
cost: E
---


## What

`along` in `crates/geom-brep/src/contact.rs` takes any `Curve3::Line` on
a cone to be one of its rulings. It holds the cone's normal along the
line as the sum of its two end gradients, and it holds the cone's arm as
the exact factor `r(t) = |t − t_apex|·|v⊥|` (`ruling`). It places the
apex end only by the height along the axis (`CONTACT_APEX`,
`"contact_ruling_apex"`). `AlongFaces` skips a cone's arm fold on the
same premise. Nothing checks that the line passes through the apex.

Within the band the premise is harmless. PR 9695's review A probed a
line shifted 0.5ε off the apex: the chord over-reads the true axis
distance by at most the shift, which the factor-ten gap between the
band's `zero` and `escalate` absorbs, and the reader agreed with D1 at
every decided station across 20 cases.

Past the band it is not. A line 3ε off the apex (a carrier about 2.6ε off
the cone) over `(0, 1e-5)` at `θ = 1e-3` reads a **touch**, while D1
escalates at a margin of about `2e-9` near the apex. The cone's normal
swings through its azimuth beside an apex the line misses, and the held
normal does not see the swing. The input is off its face, so D1
escalates there rather than deciding a corner: the reader decides a
class D1 leaves open, rather than contradicting a decided one.

## Owed

A fail-closed check in `along` that the line passes within the band of
the cone's apex: the apex's distance to the line decided within the band
(under a predicate of its own), or the ruling is not held and the cover
is not read. The check sits on every cone-ruling cover, so its decision
count moves the k-stats goldens. That cost is why PR 9695 filed it
rather than adding it.
