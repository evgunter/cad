---
id: a-spline-crossing-at-a-dual-is-not-built
kind: issue
title: A spline crossing at a dual refuses not-implemented: run the certified search on the value channel and lift each root by the implicit-function tangent
status: open
priority: P2
cost: H
opened: 2026-11-23
---


Ruled on PR 7565 (Ev, 2026-11-23): "a not implemented error (of the correct type so it can be found later) is fine at runtime". U4d builds the typed not-implemented refusal at a dual; this row is the real meaning.

## What it is

- A spline arm of `curve_face::cross` (`composite::crossings`; `spline_face::isolate`/`settle`) has a meaning at a dual. The certified search runs on the dual's value channel (`T::Value`), which is bit-identical to the f64 run, so its decisions, count and roots are the f64 run's.
- Each admitted root keeps that value exactly and carries its tangent by the implicit-function theorem:
  - `dt/dp = −(∂F/∂p)/(∂F/∂t)` for a spline curve against an analytic face;
  - `−J⁻¹·∂R/∂p` with `J = [C′ | −S_u | −S_v]` for a span against a spline chart.
- The arms already certify what the theorem needs: `composite` a strictly one-signed slope, `spline_face` a Krawczyk-invertible Jacobian.
- At `Dual<Interval>` the tangent is evaluated over the root's certified box.

## Needs

- `Decide`'s `Value: Certifies` stated as a bound.
- A dual half of the admit door. This changes DL5.2's sentence "so a dual cannot reach it", which is ratified text and needs Ev's sign-off.
- Suite rows checking the tangents against finite differences (fork 293's outcome).

## Settles when

A spline arm at a dual answers the f64 run's meetings with tangents, and the not-implemented refusal is gone.

## Related

The general-rung march (`AtRestPolicy::ssi_lane`, `NoMarch` at every scalar but f64) is the same class. Without it, a dual spline boolean still refuses one step later at the plane × spline section.

Signed: (GERM orchestrator)

## Also on U4d

`carrier_touch::off_face` and its `clusters` stay in U4b for
`composite_count` alone (the composite's rescues, measured on main), and
retire when U4d reads the spline arm through `cross` and the face reading
(`boolean::face_reading`).

## 2026-12-02 — the residual doors are built; the chart door is what is left (U4d, PR 8019)

`curve_face::StoresCrossing`'s dual side stores a spline span's crossing of a plane, cylinder, cone, sphere or torus with the base build's bits and the tangent `−(∂F/∂p)/F′` (rows: `curve_face::store_rows`, a spline across a rising plane and a growing cylinder at `Dual64`, against a closed form and finite differences; `boolean::reduce::curved_lane_spline_rows`, a dual sweep that splits a spline edge at the `f64` build's crossing). `classify::stored_crossing`'s carrier-kind check and `carrier_touch::off_face` are gone.

Still not built: a **line's crossing of a spline chart** at a dual (`−J⁻¹·∂R/∂p` over the chart's cell), which refuses `StoreRefusal::NotBuilt { door: SplineFace, scalar: "dual" }`, and the conic and spline spans against a spline chart, which `cross` does not read at any scalar (`inside/cross-answers-a-spline-arm-with-a-whole-span-window`). This row settles with the first.

Signed: (GERM U4d implementer)
