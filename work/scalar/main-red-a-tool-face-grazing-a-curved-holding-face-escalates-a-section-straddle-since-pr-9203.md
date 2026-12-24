---
id: main-red-a-tool-face-grazing-a-curved-holding-face-escalates-a-section-straddle-since-pr-9203
kind: issue
title: Main red at every ε but 1e-6: a tool face grazing the curved face that holds the pierce escalates Coincidence(Section, Moot) on CarrierRead::Straddle, since PR 9203
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## What fails

`crates/sweep/tests/a_pierce_held_in_a_curved_face.rs`,
`a_tool_face_grazing_the_holding_face_decides_or_refuses_and_never_ships_a_wrong_body`,
on main `e9cd8c59b6` (2026-12-24), at opt level 1. At the default ε it
stops at the first op of its second pose:

    β = 79.9°, φ = 89.9°: union, held first: true: want Some(Built(..)),
    got Err(Escalated { decision: Coincidence(Section, Moot), margin:
    Enclosure { lo: 4.31e-14, hi: 2.456e-8 }, band: 1e-9 / 1e-8,
    predicate: "geom::CarrierRead::Straddle" })

| ε | the row | upper end of the reading |
|---|---|---|
| 1e-6 | passes | |
| 1e-9 | red | 2.456e-8 |
| 1e-12 | red | 2.403e-11 |

At 1.37e-12, on the admission floor's branch (`d69508dfdc`), the poses at
79.9°, 79.98° and 79.995° all refuse on the same reading, in each of the
three operations and in either order, and the pose at 60° builds in all
six. Main's row passes at 1.37e-12, since it pins nothing at that ε and
admits any of the listed refusals. At the other ε the row stops at its first refusal, so its later cells
are not measured there.

    cargo nextest run -p sweep --test all --ignore-default-filter \
      -E 'test(a_tool_face_grazing_the_holding_face_decides_or_refuses)'

## The merge

The nightly has read it red since 2026-12-15 (`659e1a5898`), and not on
2026-12-14 (`df8b29aa7b`). At the default ε, PR 9203's merge `7e6ff5b634`
(`scalar/one-foot-on-a-carrier`) fails with this refusal, and its first
parent `78165e5065` passes.

Not traced further. That PR made `On` rest on the foot's gap lengthened by
the foot's reach along the carrier (`Foot::gap_reading`,
`crates/geom/src/curves/on_carrier.rs`), so a reach longer than the band
would read as this straddle where the gap alone read zero. That is a place
to look first, and not a finding.

Another test, at 1e-12 alone and from an earlier merge, refuses on the same
predicate:
`work/sectarms/a-glued-rod-escalates-a-section-straddle-at-1e-12-since-the-cylinder-node-listing.md`.

## Done when

The three steep poses decide at 1e-9 and 1e-12 as the row pins them, or a
refusal there is shown to be owed and the row pins it with its reason.
