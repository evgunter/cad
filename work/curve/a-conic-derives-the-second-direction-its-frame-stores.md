---
id: a-conic-derives-the-second-direction-its-frame-stores
kind: issue
title: A conic reads its second direction as axis × u_ref where its frame stores one, so an ellipse and its exact quarter turn state two curves
status: open
opened: 2026-12-24
priority: P2
cost: M
design: true
---

Found by `oneround/motion-step` (2026-12-24), which left the reading as
it is.

## Finding

A frame stores three axes, and a stored frame means the rotation nearest
them (`crates/geom-core/README.md`, "A stored frame"). `geom::Frame`
answers its second axis from two of them: `Frame::v_ref`
(`crates/geom/src/frame.rs`) is `axis × u_ref`, formed and rounded at the
read, and a conic's point, its locus and `one_stated_conic`
(`crates/topo/src/injective.rs`) all go through it. The stored `v` is
read only by `frame().motion().v()`.

So one ellipse has two second directions a rounding apart, and a
restatement that rounds nothing is still another curve.
`Ellipse::quarter_turned_where` (`crates/geom/src/curves/conic.rs`)
permutes and signs the stored axes exactly, and in a generic frame the
turned ellipse's `v_ref` is no negation of the old `u_ref`, so the two
are read as two conics.

## Evidence

- `geom` `curves::tests::a_quarter_turned_seam_is_the_stored_second_axis`:
  over 4,608 moved poses the stored axes permute bit for bit, and for some
  the stored `v` is not `axis × u_ref`.
- `topo` `injective::presentation_rows::a_quarter_turned_seam_and_a_derived_centre_state_other_ellipses`:
  a generic ellipse and its quarter turn are two, as stated and by the
  lifts, and one on the grid's axes.

## The question

Whether a conic's second direction is the frame's stored `v` or the
product. Reading the stored one makes the exact quarter turn one conic
and moves every conic point by a rounding. The size of the gap between a
stored frame's readings is measured in
`work/onehome/a-stored-frame-reads-as-two-curves-a-rounding-of-the-size-apart.md`.

No body is known to refuse for this. The arcs of one section are all
seamed at an end of one axis (`Ellipse::seamed_across`), so a split no
longer states two of them a quarter turn apart. **Not checked:** whether
another construction does.
