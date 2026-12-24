---
id: a-walls-side-beside-an-edge-in-a-face-has-two-rules
kind: issue
title: A wall's side beside a line edge in a face is read by two rules: the chord reading against a plane, the lean, the bend and the second meeting against a cylinder
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found by the review of PR 10042 (`reachhold/line-in-a-curved-wall`).

## What

`census::edge_in_face_finding` reads which side of a face a wall of a
line edge lying in it stands on, by one of two rules:

- **Against a plane**, where a wall is curved, the touch analysis's chord
  reading (`census::touch_reading`; `crates/topo/src/link/README.md`): the
  arc's side at the face's own lever, a bound on what lies short of it.
- **Against a cylinder or a cone**, `census::wall_beside`: the lean at the
  line, the farthest the two part before the bend turns the wall back,
  and, on a cylinder, whether the wall is through it again
  (`census::wall_comes_back`).

They answer one pose differently. A round wall leaning a thousandth off a
plate and back through it reads undecided; a flat wall leaning a hundredth
off a bore and back through it reads as an interference
(`sweep a_recorded_line_in_a_face_is_confirmed_with_its_sides`:
`a_round_wall_back_through_a_plate_is_not_clear`,
`a_wall_back_through_the_bore_it_left_refuses`). Neither reads clear.

## Owed

One rule for both. Square to the line every one of these sections is a
line or a circle, so the second meeting `wall_comes_back` reads has the
same closed form on a plane (the chord's mirror image across the wall
circle's centre), and a plane's side is the lean and the wall's own bend.
A cone's section is a conic, its second meeting not parallel to the line,
and needs its own reading.
`work/honeone/the-census-reads-a-wall-tangent-to-a-curved-face-as-undecided-where-the-parting-reads-its-bend.md`
asks for the same reading to be shared with the parting's `walls_inside`.
