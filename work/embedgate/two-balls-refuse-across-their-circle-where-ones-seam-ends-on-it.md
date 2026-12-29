---
id: two-balls-refuse-across-their-circle-where-ones-seam-ends-on-it
kind: issue
title: Two ball faces refuse Departure across the circle they share, where one ball's seam ends at the circle's vertex
status: open
opened: 2026-12-29
priority: P1
cost: M
refs: [the-at-rest-gate-certifies-embedding, an-edge-read-by-a-closed-form-hands-on-no-distance-so-its-shared-row-keeps-no-fact]
---

## Finding

A unit ball's face and a small ball's face that share an arc of the circle
they cross in are refused at that arc, `Uncertified`, `Departure`, `spent`
40. Main's own question says so on main `549f255621d` (PR 10438 in it), at
f64, ε 1e-9, of three bodies of one `sweep::all` test,
`a_crossings_path_cut_in_is_made_only_where_its_closing_is_total::a_trimmed_ball_crossing_the_cut_face_is_read_by_its_radical_plane`,
which passes, main's finish not asking. The gate's merge
(`a0016677372`) refuses the first of them too. The other 20 questions of the
test are embedded.

| body | the pair (unit ball / small ball) | shared edge | splits |
|---|---|---|---|
| 9 faces | `5v1` / `11v1` | `16v1` | 687 |
| 9 faces | `9v3` / `7v1` | `26v1` | 687 |
| 4 faces | `5v1` / `7v3` | `16v1` | 434 |

## The body

The unit ball about the origin, against a tool of two pieces: a box above
`z = 0.6`, and the upper half, `z ≥ 0`, of a ball of radius 0.3 about
`(0.9, 0, 0)`. The two balls cross in the circle `x = 0.955556` of radius 0.294811; its half above `z = 0` is the shared
edge, from `(0.955556, -0.294811, 0)` to `(0.955556, 0.294811, 0)`. In the
4-face body it is two arcs, and the shared edge named is one of them.

## The corner

At each end of the shared arc, in the first body `12v1` and `11v1`:

- **The unit ball's face turns 270°.** It passes the vertex twice, because its
  seam ends there: its edge along `z = 0` (`9v5`) runs straight on into the
  seam (`5v1`, `1v1`), 180°, and from the seam it turns 90° onto the shared
  arc.
- **The small ball's face turns 90°**, the shared arc against its own circle at
  `z = 0` (`23v1`).

The angles are worked out from the edges' tangents and the faces' normals in
the bodies written out on main `c8dd1fbfa51`, where the same three pairs are
refused. The landing census's trace of 24 December, on the gate's tip
`be8ea023f5`, had one ball's cell beside the arc unread down to 2e-5
(`present_posed`, `present_chart_in`); it was not taken again.

## Traced (29 December)

On main `549f255621d`, `f64`, ε 1e-9, every cell of the three pairs logged.

**The 270° corner is read by the separator meant for it, and one fact is
missing.** The cells split to the depth limit at both ends of the arc
(`12v1`, `11v1`; in the second body `20v1`, `19v1`), on both sides of the unit
ball's seam. There:

- The unit ball's cell is not presented, at the vertex, down to 2.3e-8 across:
  the reflex corner, as `sides_are_the_faces` says of one. That is expected, and
  no loss: the corner is for the unit ball's **own surface** to read, against the
  small ball's cell.
- The small ball's cell is presented, its zero the curve along the shared arc.
- The unit ball's surface leaves that cell to one side: the rate across it is
  0.265 in every deep cell, and the corner's gaps are under 1.5e-15 m.
- It is still not used, in any of these cells. The arc's image on the small
  ball is a row read by its enclosures (`Form::Row`), so it counts as zero under
  the unit ball's surface only by tier 3's fact that it lies there
  (`edges_on_its_surface`, `Facts::on_surface`), and tier 3 kept none for this
  edge.

**Why none was kept:** the arc is a circle on a sphere, which
`within_band::stages` answers by a closed form, handing on `OffBy::Pass` and no
distance. No sum that holds a `Pass` is within ε. This is
`work/embedchart/an-edge-read-by-a-closed-form-hands-on-no-distance-so-its-shared-row-keeps-no-fact.md`.

**Tried, in a scratch tree only:** the closed form's answer handing on limb 2's
bound as well (`limb2_offset_sup`; the sums came to 1.3e-11 m or less). All three
bodies are `Embedded`, and the test's other 20 questions stay so:

| body | splits before | splits after |
|---|---|---|
| 9 faces, `5v1` / `11v1` | 687, refused | 206 |
| 9 faces, `9v3` / `7v1` | 687, refused | 206 |
| 4 faces, `5v1` / `7v3` | 434, refused | 192 |

PR 12089's branch (`6e9bab4ab7c`), which reads two spheres at a corner on a
seam, refuses all three still.

## What to do

A bound where the closed form reads a circle on a sphere, as the row above asks
for. The scratch change runs limb 2's enclosure for every edge a closed form
answers; its cost on other bodies was not measured, nor any other test run with
it.
