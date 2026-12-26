---
id: a-wall-grazing-a-plane-face-leaves-its-volume-uncomputable-at-1e-12
kind: issue
title: A cylinder wall grazing a plane face at 0.14° builds at the default eps but refuses VolumeUncomputable (props_chart_junction_open) at 1e-12
status: closed
opened: 2026-11-26
closed: 2026-12-24
priority: P3
cost: M
---


Found by the `heldrecords/minted-door` lane's stress row,
`crates/sweep/tests/a_pierce_held_in_a_curved_face.rs`
`a_tool_face_grazing_the_holding_face_decides_or_refuses_and_never_ships_a_wrong_body`,
which pins it as a typed limit.

## What

Two prisms joined along an edge-in-face record, against a cylinder
(`Grazing::new(79.9, 89.9)`) whose wall meets the plane face holding
the record at about 0.14° from tangent. At the default ε every op builds
sound. At `CAD_TOLERANCE_EPS=1e-12`, every op, either operand first,
refuses at the result gate:

    ResultInvalid { findings: NotFinished { findings: [VolumeUncomputable { solid: SolidKey(1v1), source: Face { face: FaceKey(16v5), source: Escalated { cause: Indeterminate { margin: MarginDiag(Value(0.0, Some(Rejection { sign: Some(Zero), passes: Positive }), ..)), band: Band { zero: 1e-12, escalate: 1e-11 }, predicate: Some("props_chart_junction_open") }, check: Inventory } } }] } }

It is loud, not a wrong body.

## Way through

Read why a grazing face's chart junction closes to tolerance at 1e-12
where the default ε reads it open, and either pass the face or name the
limit in the refusal. The run above is from before PR 10933. Since then
the junction's one decision is its closure (`loop_windings`,
`crates/geom-brep/src/props/quad/rotational.rs`), and
`props_chart_junction_open` is gone.

## The 0.14° pose builds at 1e-12 (TESSLIE, PR 8835, 2026-12-13)

PR 8835 narrows `geom-brep` `props::trig::trig_at` to under 6e-15 over a
period, from 1.7e-13 at `π`. With it, every op of
`a_pierce_held_in_a_curved_face::a_tool_face_grazing_the_holding_face_decides_or_refuses_and_never_ships_a_wrong_body`'s
β = 79.9°, φ = 89.9° pose builds at ε 1e-12, either operand first. Each
result passes tier 3 and the row's material probes. Its tier 3′ reads
as at the default ε, plus two `CensusEscalated` findings
(`curve_pair_pose_one_curve`, about 4.1e-12) in the unions and in the
subtraction with the tool first. The row now pins that, and its
`Findings` count census escalations. The `VolumeUncomputable` this row
names no longer appears; whether it closes is MEASUREDOOR's call. The
general class (a junction charging its ends' enclosure width as gap) is
`work/nearpoint/a-junction-closure-charges-a-harmonic-ends-width-times-its-amplitude.md`.

## 2026-12-15 — red at the default ε too

The delta review of PR 9386 (HELDRECORDS) ran this test at the default ε on that PR's head and on its merge base: it was red on both. The pose is β 79.9, φ 89.9, the union. It refuses `Escalated Coincidence(Section, Moot)` at `curve_carrier_straddle`. The test is `sweep a_pierce_held_in_a_curved_face::a_tool_face_grazing_the_holding_face_decides_or_refuses_and_never_ships_a_wrong_body`. So "at the default ε every op builds" above no longer holds on main.

## Closed (2026-12-24, tracker clean-up): fixed

PR 8835 narrowed `trig_at`, and `VolumeUncomputable` no longer appears in this pose: `grazed_at` in `crates/sweep/tests/a_pierce_held_in_a_curved_face.rs` pins every op of it as built at ε 1e-12. The general class is `a-junction-closure-charges-a-harmonic-ends-width-times-its-amplitude`.
