---
id: a-built-spline-edge-run-against-its-printed-one-refuses-as-an-internal-error
kind: issue
title: step-import: an edge whose built carrier is a spline running opposite to the printed one refuses as "internal: a built carrier that does not reverse"
status: closed
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-23
pr: 10227
branch: importgate/spline-runs-back
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

One valid file reaches an `internal:` message:

- `AlexanderKoch-Koch/low_cost_robot` @ `0602b0c1e6a6`, `hardware/leader/step/gripper_trigger.step` (Autodesk Translation Framework v12.20.1.177; MIT; sha256 `097122448c39`)

Its edge `#345` refuses "internal: a built carrier that does not
reverse". Open CASCADE reads the file as one solid of 36 faces and
14054.53 mm³.

`running_with` (`crates/step-import/src/build.rs`) reads the built
carrier's sense against the printed one's and, on `Sign::Negative`, calls
`Curve3::reversed()`, which answers `None` for a NURBS carrier. So any
built spline section that runs opposite to the printed edge should reach
it; that is read from the code, and only this file was seen to.

## Done when

The file imports, or refuses for a reason of its own, and no message
starting `internal:` is reachable by a valid file on this path.

## Closed

`geom::Curve3::reversed` is total: a spline runs back exactly, on its
negated knots (`geom::NurbsCurve3::reversed`), so `running_with` has no
refusal left on that arm and the `internal:` message is gone.

The file gets past `#345` and does not import yet. It refuses at `#351`,
for a cause traced on
`an-edge-refusal-reports-a-distance-that-follows-the-band`, and behind that
at `#393` (`an-imported-tangency-with-no-closed-form-locus-refuses`).
Neither message starts `internal:`.
