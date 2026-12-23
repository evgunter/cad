---
id: two-planes-corners-whose-rims-run-straight-through-a-vertex-shared-alone-are-parted-by-no-separator
kind: issue
title: Two planes' faces that share one vertex, each rim running straight through it, are parted by no separator
status: closed
closed: 2026-12-23
pr: @@PR@@
branch: embedgate/smooth-corners
opened: 2026-12-23
priority: P1
cost: H
---

This row states a problem for designers. It proposes no answer.

## The pair

Two plane faces of a valid body share one vertex `V` and nothing else near
it. Each face's rim runs smoothly through `V`, so to first order each face
fills a half plane there. The two planes cross along one line through `V`,
and that line is square to both rims.

Put `V` at the origin and that common line along `x`. Face `F` lies toward
`+x`, face `G` toward `-x`. With `s` the distance along the rim's tangent, to
second order:

- `F` is `{ s·f + x·x̂ : x ≥ a·s²/2 }`, with `a = a₊` for `s > 0` and `a₋` for `s < 0`;
- `G` is `{ s·g + x·x̂ : x ≤ b·s²/2 }`, with `b₊` and `b₋` likewise.

Here `f` and `g` are unit vectors in the plane `x = 0`. Curvatures are per
metre. A positive `b` means that `G`'s rim bends across `x = 0` onto `F`'s
side, and a negative `a` that `F`'s bends onto `G`'s.

| | pose 1 | pose 2 | pose 3 | pose 4 |
|---|---|---|---|---|
| angle between the planes (and between `f` and `g`) | 7.77° | 36.87° | 90° | 26.57° |
| `f` | (0, 0.92848, 0.37139) | (0, 0.89443, 0.44721) | (0, 1, 0) | (0, 1, 0) |
| `a₊`, `a₋` | 0.862, 0.138 | 0.2, 0.8 | 0, −1 | 0, −1 |
| `g` | (0, 0.97014, 0.24254) | (0, 0.44721, 0.89443) | (0, 0, 1) | (0, 0.89443, 0.44721) |
| `b₊`, `b₋` | 0.059, 0.941 | 0.2, 0.2 | −1, −1 | −0.2, −0.2 |
| which rim crosses `x = 0` | `G`'s, both arms | `G`'s, both arms | `F`'s, its `s < 0` arm | `F`'s, its `s < 0` arm |
| the rims | two arcs each, all ellipses | same | `F`: a line, then a unit circle; `G`: a unit circle | `F`: as pose 3; `G`: an ellipse |

Where a rim is two edges they meet at `V` with one tangent.

The faces meet at `V` alone. A common point must lie on the common line, and
there `F` holds `x ≥ 0` and `G` holds `x ≤ 0`.

**The bodies**, if wanted, are in `crates/sweep/tests/rim_star_nodes.rs`:

- pose 1 in `a_trace_between_two_edges_in_one_sector_answers_as_seams_off`
  (`mouth_at` with `rod_y_cut`): six pairs, three as built and three turned;
- pose 2 in `the_steep_foot_off_the_node_answers_by_operand_order`
  (`steep_foot` with `oblique_rod`): one pair;
- pose 3 is `subtract(foot(), across(rod(0, 4)))` in `a_rods_foot_on_a_plate…`
  and `union(square_mouth(), across(rod(0, 4)))` in `a_bores_square_mouth…`,
  one pair each, at the vertex (1, 0, 0);
- pose 4 is `union(square_mouth(), oblique_rod())` in
  `the_square_mouth_and_the_foot…`: one pair, at the same vertex.

Poses 1 and 2 were printed from a run. Poses 3 and 4 are read off the bodies'
definitions; that they refuse is measured.

## Why each separator fails

First order:

- **Either face's own plane.** The other face crosses it, along the rims'
  directions.
- **A plane through `V`** (`wedges_apart`). Each corner is straight, so the
  plane must hold both `f` and `g`. Only `x = 0` does, and it signs each
  corner only weakly, with zero along both rims.

Second order:

- **That plane, with the rims read against it.** One face's rim crosses to the
  other's side of it, so it does not part the faces.
- **The tied-vertex reading** (`tied_apart`). It needs a ray that an edge of
  each face leaves along. The rims' tangents differ, so there is none.
- **A reading in one chart.** The faces lie on two planes, not on one surface.

## What tier 3 knows at `V`

The two rims' tangents cross at `V` at a decided angle, and no edge of one face
is tangent to the other face. Tier 3 therefore keeps no tie for the pair, and
rightly: there is no tangency to state. It holds each edge's tangent and each
face's plane.

The walk presents both corners, finds that no separator parts them, and stops
the cell at once, because a smaller cell at `V` holds the same pair
(`injective::stuck`). The refusal is `Uncertified { arm: Departure }`.

## Neighbours that must keep refusing

Take any pose, move `G` along `+x` by `h`, and keep the vertex listed as
shared.

- **`h` greater than ε:** the faces overlap along the common line over a
  length `h`. They really cross. No reading may certify them.
- **`h` within ε:** the overlap is smaller than the tolerance decides. What is
  conceded at the listed vertex, and why, must be stated. The verdict must not
  rest on a sign that was not decided.

## Limits a design has to answer for

- **The angle between the planes goes to zero.** The common line is then
  worse and worse determined, and points of the two faces off that line come
  within ε of each other farther and farther from `V`. At zero the faces lie
  in one plane, where they really overlap wherever `b > a` on one arm (pose
  1's `s < 0` arm has `b₋ = 0.941` and `a₋ = 0.138`).
- **A rim's bend grows.** The parabolas hold only near `V`. Once the bend is
  large enough, the rim comes back to the common line inside the cell. The
  face then holds a second stretch of that line, or lets go of the first.

## How many tests stop here

Five of the gate's tests, by ten refused pairs: six in `a_trace_between…`, one
in each of the other four. `a_trace_between…` and `the_steep_foot…` do not turn
green on this alone. Both also refuse on plane and cylinder pairs at a vertex,
and `a_trace_between…` on six more plane pairs whose rims are tangent to one
line and whose ties tier 3 keeps. What else the other three refuse on is with
the cylinder-node lane (PR 9903).

**On main** no finish asks this question, so these bodies build there. The same
separators answer a caller who asks whether a body meets itself
(`topo::clearance::embedded`, and `editor-core`'s
`clearance::self_intersection`), so such a caller should get the same refusal on
main. That is read from the code and was not run.

Measured at default ε, `f64`: poses 1 and 2 on `embedgate/merge-main` with the
arc horns' readings of `embedgate/arc-return` added, so that no cap corner goes
unread; poses 3 and 4 by the cylinder-node lane.

## What closed it

The premise "a plane through `V` must hold both `f` and `g`" is of a corner read whole. Cut by a ray into the face, each corner is two pieces, each under a straight angle, and each of the four piece pairs has its own plane through `V`, at first order (`injective::present_cut_corner`, `cut_apart`). No bend is read, and no new separator or threshold is added.

What is conceded at `V` is a corner's part across the separator within ε, as before, and now its slide along its own face off `V` within ε too (`sign_on`): by tier 3's end pin where the corner carries one, else by its enclosure. Read by the first alone, pose 1 with `G` moved 1.2ε along `x` was certified by the reader. Tier 3's end pin stops such a body before it is asked. The two are held apart because tier 3 decides them apart: on a finished body a corner may be about 1.41ε from `V`, and `near_tangent_pierce_poses` has bodies past ε that Ev's ruling on PR 9439 embeds.

The run through the vertex (`alone_run`) stays, for the body's tangency: a pair tied along a rim's own ray is parted by no plane, and `tied_apart` reads the rim itself there. No finished body in topo's fast set needs it on a plane.
