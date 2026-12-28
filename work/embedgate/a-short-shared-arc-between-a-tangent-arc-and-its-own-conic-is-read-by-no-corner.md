---
id: a-short-shared-arc-between-a-tangent-arc-and-its-own-conic-is-read-by-no-corner
kind: issue
title: A plane cell holding a shared arc 64 ε long, a fillet's arc tangent at one end and its own circle running on at the other, is read by no corner
status: closed
opened: 2026-12-23
closed: 2026-12-24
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

## 2026-12-24: it builds with main merged

Closed without a change of its own. On the gate at `139efb1dead`, which holds
main to `9275293ec2`, the test passes as written at 1e-9, 1e-6 and 1e-12: both
seams at `φ + 64ε`, in either order, build one solid, and no body in the test
is refused. Which of the merged changes frees it was not traced. PR 10274,
which cuts a cell past the depth floor, is the likely one: the refused pair
stopped at a cell `2.7e-6` by `2.3e-6`.

**The floor raised from 40 to 80** (`DEFAULT_MAX_CELL_DEPTH`, a measurement on
`5296bcd1ff`, not kept) passed at 1e-9; at 1e-12 the two pairs spent all
65,536 cell pairs, and the test took 535 s. How long the test takes at
`139efb1dead` was not measured.
