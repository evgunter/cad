---
id: a-short-shared-arc-between-a-tangent-arc-and-its-own-conic-is-read-by-no-corner
kind: issue
title: A plane cell holding a shared arc 64 ε long, a fillet's arc tangent at one end and its own circle running on at the other, is read by no corner
status: open
opened: 2026-12-23
priority: P1
cost: M
---


## Finding

`sweep` `a_line_contact_between_pieces_of_unequal_length_builds::a_seam_in_a_running_walls_strip_refuses_typed_and_one_past_the_foot_builds`
is refused by the gate for this once a horn of two arcs is read
(`a-horn-of-two-arcs-on-a-plane-is-read-from-neither-arc`). Of its bodies,
only tube `B` over `[0, 0.6]` with `A`'s seam at `φ + 64ε` is left, in both
union orders: `Uncertified { arm: Departure }` across the shared arc.
Traced at the default ε, `f64`, on `85793e605a` with that reading on.

**The place.** At `z = 0` the two tubes' caps and the band's are one plane
face. `A`'s wall is split at its seam `S`, `64ε` past the foot `T`. So the
face's boundary there is the fillet's arc up to `T`, `A`'s rim from `T` to
`S`, `6.4e-8` long and shared with the wall, then `A`'s circle on from `S`.
The fillet's arc and the rim are tangent at `T` and bend opposite ways: a
straight angle whose other arc leaves off the face's side. Not a horn.

**The exit.** The cells at the walk's floor are about `2e-6` wide, so each
one beside `T` holds all three walls. It is `Local`, unread, at every depth
the walk reaches. A corner reading takes two walls, and `far_through` reads
a curve from both ends only where each other edge leaves onto the face's
side. Here one is the conic's own continuation and the other needs one run.

**The body is valid there.** The face is square to the wall and meets it in
the shared arc alone. `T` and `S` stand `64ε` apart, past the band.

## What is missing

The shared arc read as one graph over all three: the fillet's arc up to
`T`, the rim, and its circle on from `S`. Each half is argued already
(`present_corner`, "one run through the vertex" and "two arcs of one
conic"); the two at once are not. The zero would run past the shared arc at
both ends, which `past_read` admits at one. Not built and not measured.
