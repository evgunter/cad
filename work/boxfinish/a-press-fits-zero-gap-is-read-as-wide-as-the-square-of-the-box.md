---
id: a-press-fits-zero-gap-is-read-as-wide-as-the-square-of-the-box
kind: issue
title: A press fit's gap, one constant at every member, is read as wide as the square of the box, so a wide radius takes many leaves
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-27
---

The corpus's `pin_in_bore`, its bore's radius boxed at a fraction of itself. The pin's shank reads the same radius, so every
member is the same fit. Where the assembly's finish is taken, its census leaves ten `topo::DepthGapRead::Gap` open and nothing
else, each on an enclosure whose width goes as the square of the box. The press fit alone in its document, its assembly's
finish at its own node (the sweep-leaf switch deleted), ε 1e-9:

| radius boxed at | certified in up to 16 leaves |
|---|---|
| ± 1e-3 of itself | nothing |
| ± 1e-4 | whole in 2 |
| ± 1e-5 | whole in 1 |

At ε 1.37e-12 the whole document takes 8 leaves at ± 1e-5 and certifies nothing in 16 at ± 1e-4. On main the drive certifies
each in one leaf, because nothing in the document takes the assembly: the same ten questions are open where it is taken.

**The expression.** Each gap is between the shank's wall and a flat ring round the bore, in depth about their axis, x the
radius's offset: `-2·pad − |r| + max(max(A, 0), |r|)`, r = 1/4 + x. The two |r| are one spelling. So the gap is the constant
`-2·pad` at every member, a definite Negative. Two things kept that from being read:

1. **A**, the ring's cover's own bound (its bounding ball's centre to the axis less its radius). `topo::face_nearest` took the
   greater of it and the boundary's nearest, where the boundary's is proved to be the face's least. *Cured*: the boundary's
   alone. The tier's order read (`sym::signed::order`) does not pick |r| there though A is negative: A holds the root of
   `(|1 + 4x| − 4·max(…))²` written out term by term, whose enclosure straddles zero (inferred from the printed form).
2. **The form is not read.** With 1 cured, the early form of each gap is the constant, and the decision still leaves it
   open: the read door's methods were the first-order enclosure and the plain form's (`crates/geom-core/src/sym/read.rs`), in which
   the two |r| are other expressions, and the identity test asks only for zero. *Cured*: the door's third method encloses the
   early form, built there where the point reading refuted the margin and no identity test ran. Measured on the deletion's
   tree with both cures: one leaf at ± 1e-3, at ε 1e-9, 1e-6 and 1.37e-12.

The wider ring of PR 11227 reaches neither (measured on its branch, 2026-12-25: the same table).

A bore that is extruded, and not revolved as this one is, stays open by a cause of its own, a ray from the pin's own
seam along the bore's, which a PR of its own takes.

**Done when** the corpus row that takes the assembly at its own node is in, and `pin_in_bore`'s bore certifies in it in one leaf at ± 1e-3 of its radius, at ε 1e-9, 1e-6 and 1.37e-12.

## Closed 2026-12-27

`a_leaf_is_refused_where_its_parts_come_apart::a_press_fits_bore_certifies_over_its_radius` drives it at ± 1e-3 of the
radius: one leaf, at the three ε.
