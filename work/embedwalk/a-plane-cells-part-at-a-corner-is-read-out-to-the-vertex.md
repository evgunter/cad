---
id: a-plane-cells-part-at-a-corner-is-read-out-to-the-vertex
kind: issue
title: parted_on_faces reads a plane cell's part at a two-line corner as the presentation's pieces, which run out to the vertex far past the cell, so two such cells across crossing carriers are never parted
status: closed
opened: 2026-12-10
closed: 2026-12-10
pr: 8910
branch: embedwalk/corner-clip
priority: P1
cost: M
---


## Finding

From the trace of
`plane-faces-meeting-at-a-corner-across-crossing-carriers-are-not-parted-on-their-faces-beside-the-shared-cell`
(2026-12-10): the gate's ask logged and passed on main `1d2cc6898b` plus
that row's fix, each distance-path pair split at depth 24 or at the
floor logged with both cells, their `Local` and what
`LocalMemo::part` read (`embedwalk/plane-corner-probe-trace`,
MEASUREMENT ONLY; probe run 48553583303).

`topo` `a_vertex_read_by_two_sector_passes::a_partner_tipped_off_the_face_builds_sound_or_refuses_typed_at_every_pose`
refuses `Budget(Pairs)` on `7v3`/`9v3` in five asks. Every pair the
trace caught (40 of 40, `1v1`/`5v5`) is two cells each holding two
line edges of its face that meet at a vertex outside the cell's ball
(`Local { edges: [0, 2], vertices: [] }`). Each cell is about
`8e-4 × 1.2e-3` in its chart; its enclosure, e.g. `1v1`'s, is
`x ∈ [1.6123, 1.6131]`, `y ∈ [1.1949, 1.1960]`. The part
`injective::plane_part_corners` returns is eight corners spanning
`x ∈ [1.5, 1.726]`, `y ∈ [1.0, 1.392]`: the two pieces of
`present_plane`'s two-line corner, each "the image of `[0, x̄] × [0, ȳ]`
with the vertex at the origin", run from the vertex at `(1.5, 1, 1)`
out past the cell. That is a superset of the face's part, so it is
sound, but it is some 200 times the cell's size, and
`parted_on_faces` (`crates/topo/src/clearance.rs`) reads that hull in
place of the cell's: two such cells whose cells' hulls are apart are
not parted on their parts.

## What a fix needs

The face's part lies in the cell as well as in the pieces, so its
support along `n` is at most the lesser of the two hulls' supports,
and its least value at least the greater: `apart_by_support` may read
each plane side's support as that intersection of the part's and the
cell's (`Hull::of`) intervals. Or `plane_part_corners` clips each
piece to the cell in the chart. Whether the pair then parts at the
gate's budgets is not measured.

## Tried (2026-12-10, the support intersection)

The suggested fix — each plane side's support read as the meet of its part's corners' support and its cell's — is built on `embedwalk/corner-part` (head `464dd1b05e`, no PR) with a pin, `clearance::part_within_cell_rows::a_plane_cells_part_read_past_the_cell_is_parted_by_the_cell`, which a mutant dropping the meet turns red (run 48579373049). It is sound (an empty meet is NaI, which `support_separation` drops) but moves nothing on the witness: run 48575838525 (main) and 48579360131 (fix) both read 5 `Budget(Pairs)` on `7v3`/`9v3`, 5 `Uncertified{Departure}` on `9v1`/`13v3`, 575 embedded. The pieces run from the vertex (1.5, 1, 1) past the cell on both sides, so along every direction the corners' support contains the cell's and the meet is the cell's own reading, which `separated_by_support` has already failed (inferred from the trace's numbers, not traced per pair).

What the fix needs is the row's other option: clip each piece to the cell in the chart. Pieces read in the chart intersect the cell's u,v rectangle; a two-line corner's pieces (own frame, vertex at the origin) need the cell's corners carried into that frame, boxed and intersected there, then carried back — in `injective.rs` (`plane_part_corners`/`face_side_of`), and badly conditioned where the two edges are near parallel at the cell. Re-priced M. The support intersection may ride with that change or be dropped.

## Closed (2026-12-10, PR 8910)

Each piece of a plane cell's part is clipped to the cell (`injective::clip_to_cell`). It is read twice: in its own frame, and in its edge's orthonormal frame, which is the one that clips the witness's sliver corners (edge and ray about `5e-6` rad apart). `Hull::support` meets the two readings piece by piece. On the witness the five `Budget(Pairs)` asks now refuse `Budget(Depth)` (575 embedded, as on main; runs 48600815388, 48607361821 and, after main's PR 8643 merged in, 48629550612). They reach the depth floor on two plane faces converging on the lying pyramid's corner, whose parts overlap in every coordinate: `two-plane-faces-converging-on-the-lying-pyramids-corner-reach-the-depth-floor`. The support intersection on `embedwalk/corner-part` moves nothing on top of the clip and is left out.
