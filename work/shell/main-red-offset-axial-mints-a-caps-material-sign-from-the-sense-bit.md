---
id: main-red-offset-axial-mints-a-caps-material-sign-from-the-sense-bit
kind: issue
title: Main red (slow set): offset_axial mints a cap's material side as ±T::one() from the sense bit, the one fold face_normal's no_source_file_folds_the_bit_by_hand still names
status: closed
opened: 2026-12-14
priority: P1
cost: M
refs: [main-red-two-topo-source-gates-name-files-again-after-their-rows-closed]
closed: 2026-12-17
pr: 9469
---


Filed by PICKUP (Ev, in chat, 2026-12-14) while closing GREEN's
`main-red-two-topo-source-gates-name-files-again-after-their-rows-closed`,
whose other four sites are fixed in the same PR. This one is left for
its owner, because the fix is a choice about how the caps are carried.

## The site

`crates/topo/src/offset_axial.rs`, in the loop that gathers the planes
parallel to the axis (`caps`):

```rust
let out = if body.proven_face(face).record().sense {
    T::one()
} else {
    -T::one()
};
caps.push((face, c, (m0, c0), (m, cn), moves, out));
```

`out` then orients each cap's plane equation, `(m0 * out, c0 * out)`
into `supports_scope`, and the signed distance in `cutters`
(`(m.dot(p) − c) * out`).

`topo`'s `face_normal::tests::no_source_file_folds_the_bit_by_hand`
(slow set) names it: `(("crates/topo/src/offset_axial.rs",
"T::one()"), 1)`. On main after PR 9305 it is the gate's only hit.

## Why it is not simply sanctioned or routed

- It is not a genuinely signed scalar negated at its use, which is what
  the gate's sanctioned list admits. It mints a sign from the bit,
  which is the move `geom_brep::OutwardNormal::from_chart`'s doc says
  the bit parameter exists to prevent ("a `T` parameter would admit
  `1.0` on a reversed face").
- Routing `m0` through `OutwardNormal::from_chart` orients the normal
  but not the offset `c0`. Re-deriving `c` from the oriented normal
  (`c0 · (m_out · m0)`) changes bits wherever `|m0|² ≠ 1` exactly.

## Owed

A carrier for an oriented cap that its consumers read without a ±1:
for instance, the caps carry the sense bit and the plane is oriented
once through a door that folds `(m̂, c)` together. Or a ruling that this
pair is a signed scalar the list admits, with its reason. Either way,
the gate goes green.

Earlier holder: `work/green/main-red-offset-axial-folds-the-face-sense-by-hand.md`
(closed 2026-12-10, when the census did not count this site).

**2026-12-17, closed by PR 9469.** `offset_axial` takes the cap's material side as `sense.signed(T::one())`, and the census that named it is deleted with the bit.
