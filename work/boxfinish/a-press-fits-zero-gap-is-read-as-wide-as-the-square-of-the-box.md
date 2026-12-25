---
id: a-press-fits-zero-gap-is-read-as-wide-as-the-square-of-the-box
kind: issue
title: A press fit's gap, zero at every member, is read as wide as the square of the box, so a wide radius takes many leaves
status: open
opened: 2026-12-25
priority: P2
cost: M
---

The corpus's `pin_in_bore`, its bore's radius boxed at a fraction of itself. The pin's shank reads the same radius, so every
member is the same fit. The `⊔`'s census leaves ten `topo::DepthGapRead::Gap` open and nothing else, each on an enclosure
about zero whose width goes as the square of the box:

| radius boxed at | width of the gap | ε 1.37e-12 |
|---|---|---|
| ± 1e-3 of itself | 1.0e-5 m | 16 leaves of 16 open |
| ± 1e-4 | 1.0e-7 m | 16 leaves of 16 open |
| ± 1e-5 | 1.0e-9 m | whole in 8 leaves |
| ± 1e-6 | not open | whole in 1 leaf |

So a radius that a user would box takes on the order of a hundred to a thousand leaves (inferred from the square, not
driven). Measured with the sweep-leaf switch deleted. On main (aad70ff3922) the same ten questions are open where the
assembly's finish is taken at the same boxes, and the drive certifies in one leaf because nothing in the document takes it.

**Owed**: which pair of faces the gaps are read between, and the reading that cancels to first order and not whole. The row
`a_leaf_is_refused_where_its_parts_come_apart::a_press_fits_bore_certifies_over_its_radius` pins 8 leaves at the least ε,
and falls to one with a cure.
