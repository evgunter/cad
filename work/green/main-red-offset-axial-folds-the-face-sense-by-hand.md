---
id: main-red-offset-axial-folds-the-face-sense-by-hand
kind: issue
title: Main red (slow set): topo offset_axial.rs folds a face's sense bit by hand, so face_normal::no_source_file_folds_the_bit_by_hand names it
status: closed
opened: 2026-12-09
closed: 2026-12-10
---


Found by both reviews of PR 8550 (TOPO class-read lane), and re-run by that lane on its branch at the fix pass (2026-12-09).

**What fails.** `topo`'s slow-set row `face_normal::tests::no_source_file_folds_the_bit_by_hand` (`crates/topo/src/face_normal.rs:1578`) lists three files that fold a face's sense bit by hand outside a `face_normal` door or its sanctioned list: `crates/sweep/src/blend/battery.rs`, `crates/topo/src/injective.rs` and `crates/topo/src/offset_axial.rs`. Review R2 ran it on PR 8550's base tree and it failed the same way, so it is main's, not the PR's.

**Tracked elsewhere:** the first two, in `work/scalar/main-red-two-hand-folds-of-the-sense-bit-in-battery-and-injective.md` and `work/green/main-red-three-source-census-rows-trail-main-at-5f7f0ff4c.md`. No row names `offset_axial.rs`; this one does.

**The site.** `crates/topo/src/offset_axial.rs:1060`, in the planar caps' material side:

```rust
let out = if body.proven_face(face).record().sense {
    T::one()
} else {
    -T::one()
};
```

It arrived with `75ebfca0fb` (2026-12-06, "topo: read the meeting line's region against each wall, and cut it away only past a plane proven to support the operand"). The fix is either a `face_normal` door that hands back the material side's sign, or a sanctioned-list entry with its reason, as the census's doc asks.

## Closed 2026-12-10

On main merged with PR 8550, `face_normal::tests::no_source_file_folds_the_bit_by_hand` no longer names `offset_axial.rs`; it names only the two files tracked in `work/scalar/main-red-two-hand-folds-of-the-sense-bit-in-battery-and-injective.md`. The fold at `offset_axial.rs:~1060` is still there, but the census does not count it, so this row tracks no red.
