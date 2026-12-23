---
id: a-whole-ellipse-held-on-its-arc-loses-its-supports-lower-bound-over-a-box
kind: issue
title: A whole ellipse held on its arc loses its support's lower bound over a box, where one held at its centre keeps it
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [9982]
---

Found by PR 9982's review (rows on `review/whole-conic-cover-1`,
`a_whole_conics_support_over_a_box_by_where_it_is_held`).

**Measured.** An ellipse of semi-axes 2 and 1, read along a box of tilts
`|δ| ≤ a` toward its seam. The truth is `[0, 2a]`. Held at its centre,
`CoverSpan::Whole` reads that. Held on its arc (`Ellipse::anchored`), it
reads `[−2a, 6a]`, the same as the window `[0, τ]`.

**Cause.** `HeldArc::support` (`crates/geom/src/cover.rs`) is the
ellipse's extent about its anchor: the anchor's height along the
direction plus the crest's offset from the anchor (`offset_extent`,
`crates/geom/src/curves/conic.rs`). Both carry the tilt, and over a box
their sum treats them as unrelated.

**Who meets it.** `plane_cylinder_classified` mints every tilted section
ellipse held on its arc, so a closed oblique rim over a box loses the
bound that PR 9982 keeps for a circle. No document is measured to be
left undecided by it.

**What a fix has to keep.** The arc-held form is read from its anchor so
that a short arc far from its centre reads at its own scale. A whole
ellipse is at its centre's scale, so its support may be stated from the
derived centre, if that centre's rounding is shown to be small against
the ellipse.

**Done when** the whole of an arc-held ellipse reads its centre's height
or more over a box of tilts, with a row beside
`a_whole_conics_support_is_never_below_its_centres`, and the *Not yet* on
`geom::cover::CoverSpan` is gone.
