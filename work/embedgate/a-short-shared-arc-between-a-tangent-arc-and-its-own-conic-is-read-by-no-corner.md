---
id: a-short-shared-arc-between-a-tangent-arc-and-its-own-conic-is-read-by-no-corner
kind: issue
title: A plane cell holding a shared arc 64 ε long, a fillet's arc tangent at one end and its own circle running on at the other, is read by no corner
status: open
opened: 2026-12-23
priority: P3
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

## 2026-12-24: pinned, and a deeper floor is not the way

The test pins its two refusals at 1e-9 and 1e-12, and builds at 1e-6, where
the arc is longer than a cell. Left at P3: a seam `64ε` from a foot is a pose
the test makes on purpose, and the gate loses it against main, which asks no
embedding question.

Traced again on `embedgate/edge-ends-outside-the-corner` `5296bcd1ff` (1e-9):
the refused pair is the cap `2v1` against the wall `4v1` across the arc
`19v1`, the last cell `2.7e-6` by `2.3e-6`, and the cap's cell is `Local`.
In the other order it is `2v1` against `8v1`, across `17v1`.

**The floor raised from 40 to 80** (`DEFAULT_MAX_CELL_DEPTH`, a measurement,
not kept): at 1e-9 the test passes, both orders. At 1e-12 the same two pairs
spend all 65,536 cell pairs, and the test takes 535 s. So a deeper floor moves
where such an edge stops and does not read it. The way in is the one above:
the three arcs as one graph, in a cell that holds them all. Whether the wall's
side can be read that way, its zero run on past the arc at both ends, is not
checked.
