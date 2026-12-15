---
id: a-rigid-motion-that-stretches-a-line-refuses-its-general-image-as-corrupt
kind: issue
title: A rigid motion that stretches a line's parameter refuses the line's general-lane image on a spline wall as Corrupt
status: closed
opened: 2026-12-14
closed: 2026-12-14
priority: P0
cost: M
refs: [an-admitted-fit-is-a-pcurve-arm-of-its-own, the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t]
pr: 9225
branch: scalar/a-stretched-line-keeps-its-general-image
---
Found by both designers of the admitted-fit map fork (2026-12-14, `analysis/design-fork/scalar-an-admitted-fits-map`), off their question. Read only; nothing was run.

**The defect.**
- `topo::transform` `map_isometry` stretches a line carrier's parameter where the motion squared its direction (`map_carrier_stretched`; `stretch.structure_bracket() != Some((1.0, 1.0))`).
- It then reads each half-edge's pcurve row, and a `Chart` description's image, through `geom_brep::Pcurve::stretched`. That answers `None` for every image but an unperiodic `Harmonic` channel and an `IsoLine`.
- The motion therefore refuses as `TransformError::Corrupt { found: "a line's chart image is not affine in its parameter" }` (`UNSTRETCHED`).
- `stretched`'s doc and the comment at the site say no line carries any other image. But the mint's general lane (`topo/src/pcurves/mint.rs`, `nurbs_iso_derive`) fits a straight edge that lies on no iso line of a spline wall as a 2-D NURBS image (`Pcurve::General` today). So a body that holds one, moved by a rotation that squares the line's direction, refuses as corrupt. That is not a corrupt body.

**Not established.** How often a rigid motion at `f64` squares a unit direction (`UnitVec3::kept_or_squared`). If an ordinary rotation does, this is a normal verb refusing on normal geometry, and the row is P0.

**What the fix has to decide.**
- A stated net can be reparametrised exactly: scale the knots by `k`.
- An admitted fit is a proposal. The admitted-fit map fork leans toward one of two answers for it: the row is dropped and derived again, or the fit is fitted again on the moved carrier. It should not be mapped.
- Measure first, then fix at the layer the fork rules.

**Re-banded P0 (2026-12-14).** Measured on `scalar/a-stretched-line-keeps-its-general-image` @ `50113f732`:
- A single rotation never squares a line direction: 0 of 7,754,400.
- A chain of one rotation does: 3,190 of 3,456 chains, the first at step 12 and the median at step 78.

Jogging or animating a body is an ordinary verb. The fix is dispatched on that branch. The red rows are an imported off-iso diagonal jogged 7° (step 26) and a stated `Chart(General)` lamina (step 21).

*2026-12-14, closed by PR 9225:*
- A squared line's closed-form rows are restated on the stretched parameter, with their certificates carried (`PcurveCache::stretched` answers `RowStretch::Carried`).
- Its net rows (`General`, `Fitted`) are not carried (`NotCarried`): the map drops them, and the door derives them again over the dropped faces alone (`moved_body` returns `Owed::Faces`).
- An image no line can restate refuses typed:
  - `Unstretched::NotAffine` stays `Corrupt`, which is true of it;
  - `Fit` and `KnotsCollapse` give `TransformError::Unrestated`.
- A plain motion that drops nothing runs no completion, by type.
- Filed:
  - P2 `a-stretched-lines-restated-image-rounds-uncharged`, linked with `a-lifted-rows-shift-rounding-is-charged-by-no-reader`;
  - P3 `a-stretched-lines-dropped-row-keeps-no-joint-and-no-row-pins-it`;
  - P3 `a-chart-description-may-state-a-fitted-image-no-door-mints`.
