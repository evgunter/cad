---
id: a-blends-shrunk-cap-and-end-faces-are-unnamed-so-a-touch-there-refuses-stale
kind: issue
title: A blend's shrunk cap and end faces are unnamed, so a touch on the part it cut off refuses stale
status: closed
opened: 2026-10-12
priority: P3
cost: M
refs: [the-shells-retired-seams-slits-and-apexes-map-to-every-outer-rim-face]
closed: 2026-12-26
branch: bypiece/blend-rest-within-fill
---

## What

`BlendNaming::lineage` (`crates/sweep/src/blend/naming.rs`) states a fate
for the cells `BlendNaming` names: the band's edges and corners
removed, a carved source edge divided into its remnants, a support face
divided into itself and its trimlines and feet. At a cut-off the blend
also shrinks the cap and end faces it trims, and `BlendNaming` names
none of them, so their fate is `Kept` under their key. A record whose
touch lies on the part of such a face the blend cut away lands on no
pair, and with nothing stated removed the carry refuses it
`CarryRefusal::Stale` where D1 consumes it.

The refusal is loud, never a drop, so this is a missing statement, not
a wrong answer.

## Fix

Have `BlendNaming` name each face the blend trims (the cut-off's cap and
end faces), and state each in `BlendNaming::lineage` as divided into itself
and the trimline, its remainder removed. Row: a rest on the cut-off part
of a cap face is consumed, and the result passes at rest.

Reachable in the document since PR 6277: `wire_blend` carries the
operand's records through `BlendNaming::carry_contacts`, so a document
fillet or chamfer whose cut-off trims a recorded cap or end face now
meets this refusal as `NodeErrorKind::ContactCarry`.

Moved from `work/contacthold/` to `work/band/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

## Built (BYPIECE, 2026-12-26)

Every carve names what a band's end does to the face it ends in, by which way
that face's corner points there. Where it points out, the band cuts the corner
off or covers it, as a fill does to a wall or a floor, and that part is named as
removed, with the edge that cuts it off. Where it points in, the face gains, as
the top that a fill ends in does, and it is named as grown, whatever another
band takes of it
(`crates/sweep/src/blend/cut_parts.rs`, pushed by `cut_off` in
`crates/sweep/src/blend/open/end_face.rs`, the one cut-off of the plane–plane
and the ruled bands).

What refused `Stale` before was a touch by an edge or a corner on the part cut
off, or up to the cut. A rest of two faces there did not: a cap whose outline
changed counts as moved whole, and its record was used up unread, a false one
too. Both are read now: `a_piece_on_the_corner_cut_off_an_end_rests_there_no_longer`,
`a_top_that_one_band_cuts_and_another_fills_is_read_where_it_grew`,
`a_piece_on_the_wall_or_floor_a_fill_ends_at`,
`a_piece_on_the_wall_a_cut_ends_at_rests_as_it_did` and, for the
ruled band, `a_piece_beside_a_band_on_a_round_wall_is_read_as_beside_a_flat_one`
(`crates/editor-core/tests/a_blend_over_an_assembly_is_each_pieces_blend.rs`), and
`a_false_record_on_a_cap_refuses_stale`
(`crates/sweep/tests/blend_carries_records.rs`).
