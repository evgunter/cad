---
id: main-red-a-tool-face-grazing-the-holding-face-refuses-on-the-straddle
kind: issue
title: Main red (slow set): a tool face grazing the holding face refuses on CarrierRead::Straddle where the union is pinned to build
status: open
opened: 2026-12-24
---

`crates/sweep/tests/a_pierce_held_in_a_curved_face.rs:1166`, the row
`a_tool_face_grazing_the_holding_face_decides_or_refuses_and_never_ships_a_wrong_body`,
fails at the default ε and at ε 1e-12:

> β = 79.9°, φ = 89.9°: union, held first: true: want Some(Built(..)), got
> Err(Escalated { decision: Coincidence(Section, Moot), .. })

on `geom::CarrierRead::Straddle`, whose enclosure runs from 4.3e-14 to
2.46e-8 at the default ε (band 1e-9 to 1e-8), and to 2.4e-11 at 1e-12.

Read in the nightly of 2026-12-24 (run 51517239357, at `b5f71c32d3`), and
with the same text on PR 10520's gate, whose diff changes only how tests
read a refusal. The nightly before it (run 51255719130, at `d35fffba5`)
fails the row at the same two ε. The cause is not traced.

Done when the pose builds again, or the row pins the refusal and says why it
is right.

## 2026-12-24: PR 9203's merge brought it

At the default ε, the merge `7e6ff5b634` (PR 9203,
`scalar/one-foot-on-a-carrier`) fails with this refusal, and its first
parent `78165e5065` passes. That is SCALAR's ground. The nightly has read
the row red since 2026-12-15 (`659e1a5898`), and not on 2026-12-14
(`df8b29aa7b`).

Not traced further. That PR made `On` rest on the foot's gap lengthened by
the foot's reach along the carrier (`Foot::gap_reading`,
`crates/geom/src/curves/on_carrier.rs`), so a reach longer than the band
would read as this straddle where the gap alone read zero. That is a place
to look first, and not a finding.

The row passes at 1e-6. At the least ε, 1.37e-12, measured on
`d69508dfdc`, the poses at 79.9°, 79.98° and 79.995° all refuse on this
reading, in each of the three operations and in either order, and the pose
at 60° builds in all six. At the other ε the row stops at its first
refusal, so its later cells are not measured there.

Another test, at 1e-12 and from an earlier merge, refuses on the same
predicate:
`work/sectarms/a-glued-rod-escalates-a-section-straddle-at-1e-12-since-the-cylinder-node-listing.md`.

## What a user meets: a shallow cut that touches a cylinder's rim (2026-12-25, BORDERS)

A cylinder of radius 1 and height 1, less a block whose face goes through the
bottom rim's point at azimuth 0.4 and leans psi off the wall's tangent plane
there. On `61e3382bf6`, `f64`, the default ε, through a document: at psi 1e-4,
1e-3 and 1.5e-3 it refuses on this straddle, on an extruded disc and on a full
revolve. At 2e-3 and up it builds. The same face as a `Split` divides at 1e-3.

| psi | Margin on the disc |
|---|---|
| 1e-4 | 5.8e-13 to 2.98e-8 |
| 1e-3 | 8.3e-14 to 2.98e-8 |
| 1.5e-3 | 1.8e-13 to 2.98e-8 |

The lower end is the point's gap, zero for any purpose. The upper end is the gap
lengthened by the foot's reach along the section ellipse (`Foot::gap_reading`),
as the section above suspected, and that reach is wider than the band. It does
not shrink with psi. The refusal says to move the parts, and the parts meet
plainly. The reading is shared, so other poses will meet it.

## 2027-01-02, at the least ε (IMPORTGATE)

On main `00023a7daf5` and alike on `f4e1aa9ab2c`, the main before PR 12424, the first refusal, at β = 79.9°, is on `geom::CarrierRead::Gap`
(`[0, 4.8e-11]`), and no longer on the straddle.
