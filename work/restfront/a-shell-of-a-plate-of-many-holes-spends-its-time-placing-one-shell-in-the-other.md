---
id: a-shell-of-a-plate-of-many-holes-spends-its-time-placing-one-shell-in-the-other
kind: issue
title: Shelling a plate of 196 square holes takes 20 s, most of it spent placing one shell inside the other
status: open
opened: 2026-12-24
---


`topo::shell` of a plate `[0, n]² × [0, 0.5]` with `n²` square holes of
side 0.4, by 0.02, at `f64` in release on a machine of 4 cores
(2026-12-24, the median of 5):

| holes | time |
|---|---|
| 25 | 0.24 s |
| 196 | 22 s |

So eight times the faces takes ninety times as long. Seven stacks taken
over the shell of 196 holes: six are in the at-rest gate's reading of
which shell encloses which
(`insides_at`, `crates/topo/src/stands.rs`, through
`point_in_solid_faces`), and one in the shell's own `moved_walls_cross`.
`insides_at` casts a ray for one witness after another, and each reads
every face of the other shell: `selection_ball` alone walks each face's
loops again (`cover::outer_bounds`). What stays the same from one witness
to the next is a candidate to be read once for the shell.

Seven stacks say where to look, and are no profile.
