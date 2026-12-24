---
id: the-contact-depth-is-blind-to-the-rates-sign
kind: issue
title: The contact depth rate² / (2·κ) is blind to the rate's sign, so a valid near-tangent body that parts is refused like its crossing twin
status: open
opened: 2026-12-14
priority: P3
cost: M
---


Found by the second review of contact-depth (PR 8634), measured on its
head `39f4dd1b99`.

## Finding

`crates/topo/README.md` ("The embedding question") reads the depth beside a tangent
contact as (the first-order rate)² ÷ (2 × the least relative
curvature), and `crate::order_two::depth_within` reads it so: the rate
enters squared, at its enclosure's larger magnitude. Its sign is never
read.

So a face leaving the separator at `+α` toward the side it curves to,
which never dips under the separator, is refused exactly as its twin at
`−α`, which crosses by `R·sin²α / (2·cos α)`. Measured on the
cylinder of radius `R` against the plane `y = 0`
(`injective::contact_depth_rows::a_contact_leaving_at_an_angle_refuses_at_its_point`):
at the `α` whose depth is twice the band's zero, both `+α` and `−α`
refuse at the contact's point with the same radius `R / cos α`, at
`R = 0.25`, 1 and 4, as built and turned. The tie
(`tied_rows::a_tie_leaving_at_an_angle_is_read_by_the_depth_it_concedes`)
and the crease (`crease_rows::a_creases_curve_is_read_by_its_bend_and_its_depth`)
read the same way; each row now pins both twins.

It narrows only: no body crossing deeper than ε is certified by it.
Valid near-tangent bodies whose rate points the way their curvature
does are refused where a sign-aware reading would part them.

## Open

A sign-aware depth (zero where the rate and the relative curvature
point the same way across the contact) is a revision of the ruled
clause, which reads the depth as a distance whatever its sign, so it
is Ev's question before it is built.
