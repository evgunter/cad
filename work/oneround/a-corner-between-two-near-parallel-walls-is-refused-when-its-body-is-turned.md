---
id: a-corner-between-two-near-parallel-walls-is-refused-when-its-body-is-turned
kind: issue
title: A shell of a solid with a slightly bent side is refused when it is turned, in words that are not true of it
status: open
opened: 2026-12-27
priority: P1
cost: M
---


A prism whose one side is bent by `m·ε` over its length `L`, shelled at `0.1 L`,
square to the axes and turned. `L` is 1 and 100 m, and `m` is 40 to 1e8, bent
outward and inward, on main at `a5d7e28391`:

| ε | square | turned |
|---|---|---|
| 1e-9 | 20 of 20 build | 12 of 20 build |
| 1e-6 | 14 of 14 | 14 of 14 |
| 1.37e-12 | 20 of 20 | **2 of 20** |

All that build are right (tier 3, and the volume). A bend of 2 or 12 `ε/L`
makes no prism at all, here or square.

**The refusals, by site:**

- `solve_planar_corner` (`crates/topo/src/offset_together.rs`): "the planes
  meeting here do not concur after the offset". The corner has three planes, and
  three such planes always concur. The corner was a quotient by the bend's sine,
  and what was read against the planes was that quotient's rounding. 16 of the
  18 at the least ε.
- The same door's edges: `TogetherEdgeDisagreement`, or in the band. Each corner
  is placed by the planes' normals, and the edge between two must keep its stored
  direction. The normals' own rounding turns the line of the two walls by a
  roundoff over their sine.
- `walls_cross` (`crates/topo/src/shell.rs`): `MovedWallSide` in the band. The
  line that the two walls share is read beside the corners that they share.

**A second fault, at the same sites.** A body holds its corners on their planes
only to ε. The corner was moved onto the planes from where it stands, so what it
stood off them was divided by the sine too. With the bend's second wall stored
0.45ε off its corners at `m = 40`, on a 1 m prism at each of the three ε:

- **A draft of the bend's two walls from the floor builds a wrong body**: the
  bend's corner on the floor, which the draft should not move, is 22 mm along
  the wall. Half of that is the pivot line, which was run through a corner of
  the wall and not on its plane (`crates/topo/src/draft.rs`, `turned`).
- A shell refuses, at `EdgeAgreement`. Without that read a shell 1 mm thick has
  its inner ridge 11 mm along the wall from the outer one.

**The same shape elsewhere**, by a search of `crates/*/src` for a quotient by a
determinant of directions, and not measured:

- `geom-brep/src/intersect.rs`, `plane_plane_section`: its own row,
  `a-line-taken-as-the-cross-of-two-near-parallel-directions-tilts-by-a-roundoff-over-their-sine`.
- `sweep/src/blend/arms.rs`, `corner_ball`: a ball's centre between three planes.
- `topo/src/offset_axial.rs`, the crossing of two profile lines: two walls of
  near one slope.
- `topo/src/offset_together.rs` and the draft door both take the first triple
  that resolves, so a fourth plane is asked against a corner that near-parallel
  planes placed.
