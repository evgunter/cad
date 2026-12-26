---
id: a-blends-shrunk-cap-and-end-faces-are-unnamed-so-a-touch-there-refuses-stale
kind: issue
title: A blend's shrunk cap and end faces are unnamed, so a touch on the part it cut off refuses stale
status: open
opened: 2026-10-12
priority: P3
cost: M
refs: [the-shells-retired-seams-slits-and-apexes-map-to-every-outer-rim-face]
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

- 2026-12-26 (BYPIECE) — **The refusal above is not what an unnamed cap gives
  today.** A cap whose outline the blend changed counts as a cell held whole that
  moved, and the carry lets such a cell take its record with it unread. So a real
  touch on the part cut off was used up, and so was a record that holds no touch,
  in silence. On the branch, with the naming taken out, the two real rests below
  still pass; a false record on a cap that a fill made larger was used up.
  Done for the plane–plane band, and every cap where the bands that end there
  are all convex or all concave (`crates/sweep/src/blend/strips.rs`,
  `Strips::hold`): the corner cut off is named removed, a cap made larger is named
  as grown, and a false record on either refuses `Stale`
  (`a_false_record_on_a_cap_refuses_stale` in
  `crates/sweep/tests/blend_carries_records.rs`,
  `a_piece_resting_on_what_a_blend_takes_off_rests_there_no_longer` in
  `crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`).
  Left: a cap where a convex and a concave band both end, of which nothing is
  said, and a row at the ruled band's cut-off, which runs the same code.
