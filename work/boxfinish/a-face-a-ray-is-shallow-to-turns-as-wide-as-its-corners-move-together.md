---
id: a-face-a-ray-is-shallow-to-turns-as-wide-as-its-corners-move-together
kind: issue
title: A face a fixed ray is shallow to turns as wide as its corners move together, and stops the ray though every member is crossed alike
status: open
opened: 2026-11-29
priority: P2
cost: M
refs: [the-side-readers-ray-rides-the-body-it-reads-over-a-box]
---


Found by the fixed-ray unit
(`the-side-readers-ray-rides-the-body-it-reads-over-a-box`, branch
`boxfinish/fixed-ray`), on its own shipped form.

**What is there.** Whether a fixed ray crosses a planar face is the
turn of the face's loops seen along the ray, about the ray's own point
(`solid_contain::turn_along`). Each vertex's enclosure enters once,
against the line. But a face that moves along its normal moves all its
corners as one, and seen along a ray shallow to the face that one
motion is magnified: a cap that moves `w` along `z`, seen along a ray
`7°` off its plane, is carried `w / tan 7° ≈ 8 w` across the line. Each
corner's enclosure is that wide by itself, the enclosures do not record
that the four are one motion, and the turn about the line decides
nothing.

**Measured** (`Sym<Interval>`, eps 1e-9; the lined brick and the
extrude door's unit slab, top `1 ± w`). A wall's ray runs `10°` off the
wall's normal and so `7°` off the top cap's plane. It reads `Out` to
`± 0.2`. At `± 0.25` and `± 0.45` it is set aside on the top cap's turn
(`side_at_infinity_winding`, `[−4.23, 0.24]` at `± 0.25`), though its
line crosses every one of 41 `f64` members cast across the box alike:
through the wall, with the cap's plane met outside the cap, before the
wall. The cap's mark lies before the wall's crossing along the ray, so
the count reaches it first.

The turn about the ray's crossing point across the face's normal (what
main reads) holds that shared motion out for a cap level with its
normal, and is narrow there; it is the form that is wide on a tilted
cap and that reads the walls only to `± 0.1`. Neither form is narrow on
both.

**Who it holds.** No finish: the slab and the lined brick read by
their caps' rays at every width to `± 0.45`. It bounds a body all of
whose faces move and are met shallowly.

**Rows.** `topo`'s
`side_reader::boxed_brick_rows::each_ray_of_a_lined_boxed_brick_reads_its_members_side_over_a_wide_box`
and `sweep`'s
`an_aimed_ray_over_boxed_door_bodies::each_ray_of_a_door_slab_reads_its_members_side_over_a_wide_box`
hold the stop to this reading and print how many ways each line crosses
its members.

**What would lift it.** A face's corners read as one moving figure (the
face's own chart, in which a cap's corners are constants, carried by
one stored origin against the line), or a face whose plane the ray
meets definitely outside the face's reach read as not crossed without a
turn.
