---
id: an-admitted-fit-is-a-pcurve-arm-of-its-own
kind: unit
title: "An admitted fit is a pcurve arm of its own: Pcurve::Fitted holds T::Admits of the fit, General holds only what the description states"
status: parked
opened: 2026-12-13
priority: P1
cost: H
design: true
blocked_on: [the-fitted-chart-image-is-c6s-fit-lift-and-a-pcurve-holds-it-at-t]
refs: [9208, a-trim-side-is-read-clear-of-the-fitted-image-not-of-the-boundary-it-stands-for]
---

Asked on `[ev]` PR 9208, which edits PCURVE-UNIFY U2 and the lanes sentence of `crates/geom-brep/README.md`. The two designers of the mint's-fit fork agreed on it at "likely" (`work/scalar/log.md`, 2026-12-13 22:05Z).

**The gap.** One `Pcurve::General` arm holds two things:
- a curve in UV the description states, which is data at the scalar and has values at a dual;
- a fit, which is a proposal (PR 7641).

DL5.3 says a variant holding a proposal holds it in `Real::Admits`, with no values at a dual. `T::Admits` has no user in `geom-brep` or `topo`. No reader can tell an admitted proposal from stated data, so DL5.2's rule for deciding on one (carry what its check bounded, or refuse as the lane's frontier) cannot be applied by kind.

**Ev ruled yes** on PR 9208 (2026-12-14), having asked whether this is what the kernel does for surfaces: it is, `Surface::Approx` beside `Surface::Nurbs` one dimension down, except that a fitted pcurve is a proposal and so is held in `T::Admits`. The unit waits on the fit's admission at derivation (PR 9209), which it builds on. The question still open inside it is the map below. **The unit:**
- `Pcurve::Fitted(T::Admits<Arc<NurbsCurve2<T>>>)`, made only by the fitted lane's fit-and-admit call.
- `General` holds only stated nets, which `certify_stated_image` checks.
- `certify_fitted` as it stands (an at-`T` door) goes.
- A reader that decides about the model from a `Fitted` row carries the envelope, or refuses as the lane's frontier.

**What it owes, from the designers' reports:**
- `T::Admits` has no map. `PcurveCache::stretched` and `mirror_v`, and `Pcurve::map_points` and `map_scalar`, derive new values from a row at `T`. A `Fitted` row needs either a door that carries an exact map of an admitted value or re-admission: a design point, possibly ratified text.
- If the crossing-parameter work gives `Real::Admits` its first user first, follow that shape.
- Readers that tell the arms apart today have to be re-sorted:
  - `speed_bound`'s `NoSpeedBound::Fitted`;
  - the no-lane refusal's `FittedOnly`;
  - `mesh/src/chords.rs`, `props/quad_lane.rs` (and the README's sentence on volume and area through it), `spline_trim`, `replace_face`, `chart_region`.
- Readers of an admitted fit: the spline joint gap between two fits (`spline_gap_closes` answering `Discontinuity` reports "the one drawn did not" as a definite defect), the trim side (`a-trim-side-is-read-clear-of-the-fitted-image-not-of-the-boundary-it-stands-for`), and the seam's sheet pick (`classify_seam`).
