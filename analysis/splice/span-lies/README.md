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
| a block's edge over a wall's rim | `d0bc007e21` | 1e-9 | 1,280 | 13 | 0 |
| | | 1e-6 | 1,280 | 6 | 0 |
| | | 1.37e-12 | 1,280 | 4 | 0 |
| the same over the wall's own seam | `d0bc007e21` | 1e-9 | 1,536 | 142 | 0 |
| | | 1e-6 | 1,536 | 63 | 0 |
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
| its edge beside the wall's seam | 1e-9 | 16,236 | 867 | 0 |
| | 1e-6 | 16,236 | 867 | 0 |
| | 1.37e-12 | 16,236 | 0 | 0 |
| its edge in the wall over a stretch, or on a ruling (`HELD`) | 1e-9 | 14,883 | 6,217 | 0 |
| | 1e-6 | 14,883 | 3,901 | 0 |
| | 1.37e-12 | 14,883 | 4,281 | 0 |

"Refused, now right" counts a result that main never reached, since an operand
of it refused. No refusal of the second set is of a record or its carry.

## Near a wall, and at a corner on a rim

`near.rs`: 500 random poses a run, each with a third solid, in 23 orders of `∪`
and `∖`. It is appended as `chain.rs` is, with a `main` that calls
`near_battery("near")` or `near_battery("corner")`; `NEAR_SEED`, `NEAR_N` and
`NEAR_ONLY` choose the poses. Every result is held to a volume from chords of the
half-spaces and the wall, on a grid whose lines hold the wall's and the slab's
flat sides.

- `near`: a block's edge from a point of a cylinder, a cone or a bore to another,
  each within 0.95 of the zero band of it, 20 bands to 0.3 m long.
- `corner`: a block with a corner on the bottom rim, an edge of its end face from
  `√ε` to 0.3 rad off the rim's tangent.

Against main `d0bc007e210`, `NEAR_SEED` 7 and 21, 23,000 results of each at each ε:

| | gained at 1e-9 | at 1e-6 | at 1.37e-12 | lost | wrong volume |
|---|---|---|---|---|---|
| `near` | 2,115 | 2,248 | 2,001 | 0 | 0 |
| `corner` | 13 | 17 | 7 | 0 | 0 |

`wall_box.rs` asks the census's run of an edge on a wall
(`run_on_curved::run_in_curved_face`) over boxes of the heights of the edge's two
ends, against their members: 5,376 boxes about an edge well inside the wall, from
its rim, from beside its rim, over its rim, along a short chord, and 30 bands
long. No box parts its members without a reading on the record, and none stops as
a sliver where a member answers with a clean record. It is appended to
`crates/topo/src/census.rs` as a `#[cfg(test)]` module.

## Every result

`results.tsv.xz` holds a line for each result of the batteries above, 300,000 in all:
the pose and its operation, what main `d0bc007e210` answers, and what the branch does,
`=` where the two are alike. The branch is `d7362df95e`, and for the ridges
`b2f45fb858`. A refusal is given by its kind and the decision that it was on.
`ball` and `torus` are a block's random edge near a sphere and a torus, each pose in a
process of its own with 25 s, which `ball.rs` draws. A pose of the ridges whose operands
do not build has no line.
