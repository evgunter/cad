---
id: a-products-a-quotients-and-a-roots-bounds-are-not-isotone
kind: issue
title: A root's bounds step at every inexact root, so one box's can miss a member's; a product's and a quotient's where they underflow
status: open
opened: 2026-12-28
priority: P2
cost: M
refs: [main-red-a-curved-union-reads-refused-at-its-departure-arm-in-one-order]
---

`interval-transcendentals/src/round.rs` takes a product's, a quotient's and a root's end as it was rounded where a
witness shows it exact, and steps outward everywhere else, whichever way it was rounded. Each encloses. None is
isotone: a box's end can be exact where its member's is not, and the member's then stands outside the box's. A sum
had the same fault, and it cost a certificate (`main-red-a-curved-union-reads-refused-at-its-departure-arm-in-one-order`).

By run (2026-12-28), a box and a member of it:

- **root**: of `[1, 2]` it is `[1, 1.4142135623730954]`, and of `1.0000000000000002` it is
  `[0.9999999999999999, 1.0000000000000002]`. At every size drawn: 110,000 of 8,000,000 pairs a few
  ulps apart whose first end has few bits, half of them negative and so unread.
- **product**: `[0, 1] * 1e-170` is `[0, 1e-170]`, and `1e-170 * 1e-170` is `[-5e-324, 5e-324]`.
- **quotient**: `[0, 1] / 1e170` is `[0, 1.0000000000000002e-170]`, and `1e-170 / 1e170` is `[-5e-324, 5e-324]`. A
  quotient under the least normal number parts beside zero too.

Products and quotients above the least normal number: no pair in 24,000,000 draws. By hand, that is no
chance: where an end is exact, the next number's product or quotient stands more than half a place past it, and so
rounds away from it.

**Where a lost ulp of a root can matter** (read, 2027-01-02, over every comparison of one enclosure's end with
another's in `topo`, `geom-brep` and `geom`; not run). Nearly every root is read against a band, where an ulp moves the
answer only for a margin within an ulp of the band's edge. What lost the sum's certificate was a comparison of two ends
to the float, and those are few:

- `topo/src/injective/joint.rs`, `JointEnd::gives_up` and `spans`, and the lines' sides beside them: on chart places,
  stored or a period on, and so sums. No root enters one.
- `topo/src/injective.rs`, `PastVertex` (`short_of`, `within`, `meets`): a column read off a chart curve against the
  vertex's own. On an ellipse's or a spline's image that column is a composed form. Whether a root is in it was not
  traced: this is the one to draw first.
- `topo/src/injective.rs`, `past_the_ball`: a reach against `√(2ε/κ)`, both of them roots. An ulp lost splits a pair
  once more, and refuses nothing.

So no door is known to lose an answer to a root, and the row is P2 for the one that was not traced.

*Cure*: `fma(a, b, -r)`, `fma(q, b, -a)` and `fma(s, s, -a)` have the sign of the rounding, as the TwoSum error has
for a sum, so an end steps only where it was rounded inward. **The witness is valid only above `2^-960`**
(`TWO_PROD_VALID_MIN`); under it the residual can round to zero, and its sign says nothing. There a root and a
quotient can scale the operand by a power of two first, which is exact. A product that is itself subnormal cannot: its
place is fixed, so the residual is to be read off the scaled product, and compared with the subnormal's own place. An
underflow to zero needs the factors' signs alone.

*Done when* the three are asserted equal to the oracle's ends as `certify_arith` asserts a sum's, and
`docs/derivations.md` says so in place of its sentence that they only enclose.
