# A span on the surface from end to end: the unit's measurements

Register for the counts that the unit's PR and
`work/splice/a-span-on-the-surface-near-the-least-eps-is-certified-by-one-reading-and-not-the-other.md`
state. Not built by the workspace. The batteries themselves are
`analysis/splice/joined-run-battery`'s, whose README says how they are run.

`two_certificates.rs` asks the within-band reader and the end rule's run
reading of one span. Append it to
`crates/geom-brep/src/curve_face/line_run_rows.rs`, with the probe that its
head gives, and run `cargo test -p geom-brep --lib two_certificates --
--nocapture` at each `CAD_TOLERANCE_EPS`.

## The batteries, against main

"Refused, now right" and "right, now refused" count operations. No operation
has a wrong volume on either side.

| | main | ε | operations | refused, now right | right, now refused |
|---|---|---|---|---|---|
| a block's edge over a wall's rim | `419a623821` | 1e-9 | 1,280 | 6 | 0 |
| | | 1e-6 | 1,280 | 1 | 0 |
| | | 1.37e-12 | 1,280 | 3 | 0 |
| the same over the wall's own seam | `419a623821` | 1e-9 | 1,536 | 116 | 0 |
| | | 1e-6 | 1,536 | 49 | 0 |
| | | 1.37e-12 | 1,536 | 95 | 0 |
| a bar's ridge by a wedge's corner, two sets and one of cubics | `e1ade67762` | each | 15,000 | 6 | 0 |

One more operation over the seam at 1e-6 builds a body whose volume does not
come out to the resolution asked (`Unmet { Floor }`), as one does on main.

The five families of ridges (`review2/rv3_bars.rs`, on
`splice/review2-10816-confirm-rows`) move in no operation, at any of the three
ε: 20,000 operations at 1e-9 and at 1.37e-12, and 8,000 at 1e-6.

## Chains

`chain.rs`: a wall `W`, a block `B`, and one and two more solids, united in
every order of the members and taken from `W` in every order and every mix of
`∪` and `∖`. The third solid is a near miss or an ordinary body: an edge that
crosses the wall at 1, 3, 7, 15 and 84 degrees, one that ends on the corner of
the wall's face at 5 and 40, one flush with the wall's bottom, one across the
wall, one upright on its top, one at 2 degrees that ends half a band off. Every
result is held to a volume from chords of the half-spaces, and the orders of one
union to each other: they agree to the last figure printed.

| `B` | ε | results | refused, now right | right, now refused |
|---|---|---|---|---|
| its edge beside the wall's seam, built on main | 1e-9 | 16,236 | 0 | 0 |
| | 1e-6 | 16,236 | 0 | 0 |
| | 1.37e-12 | 16,236 | 0 | 0 |
| its edge in the wall over a stretch, or on a ruling (`HELD`) | 1e-9 | 14,883 | 3,749 | 0 |
| | 1e-6 | 14,883 | 1,924 | 0 |
| | 1.37e-12 | 14,883 | 3,579 | 0 |

"Refused, now right" counts a result that main never reached, since an operand
of it refused. No refusal of the second set is of a record or its carry.
