---
id: an-admitted-fit-is-a-pcurve-arm-of-its-own
kind: unit
title: An admitted fit is a pcurve arm of its own: Pcurve::Fitted holds T::Admits of the fit, General holds only what the description states
status: dispatched
opened: 2026-12-13
priority: P1
cost: H
refs: [9208, 9223, 9209, a-trim-side-is-read-clear-of-the-fitted-image-not-of-the-boundary-it-stands-for]
branch: scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own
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

## Evidence, 2026-12-14 (SCALAR, PR 9209's delta review): a stored fit reads as `Stated`

After PR 9209 a fit is admitted where it is derived (`ChartImage::Certified`), but a fit the body already stores comes back from `topo::pcurves::mint::derived_pcurve_of` as `ChartImage::Stated { pcurve: cache.pcurve().clone(), .. }`, its stored certificate dropped. `Pcurve::General` cannot tell a fit from a stated net, so the label is all a reader has. Its readers:

- `decision.rs` `Walked::into_certified`: a `Stated` row is not `Certified`, so `certify_walked` certifies it again at the caller's band, through `mint::fitted_door` → `PcurveCache::certify_stated_image` (the stated door at `T`: the net is already at `T`, so nothing is lifted).
- `decision.rs` `certify_walked`'s refusal relabel: a `Stated` refusal keeps its own term, where a derived fit's refusal is relabelled as the lane's gap (`geom_brep::minted_refusal`). So a stored fit's refusal can read as the image's own term, or as a bound, where a fresh fit's would read as the lane's gap ("never a tolerance offer", `FittedLane::general_image`).
- `boolean/spline_known.rs` `images`: keeps only `IsoLine` and `IsoArc` images, so a `General` row, fitted or stated, is dropped before its label is read. A rowless half whose fit now refuses at derivation is dropped too (`.ok()?`), as its `General` image was before. Nothing there reads the label.

Nothing certified rests on the label; the one consequence is a stored fit's refusal wording. A `Fitted` arm holding `T::Admits` would carry the distinction this label cannot.

## The map, ruled (Ev, `[ev]` PR 9223, 2026-12-14)

DL5.3 (`crates/geom-core/README.md`) now says:
- **Nothing maps an admitted value.** A body keeps one as it was admitted, or derives it again through its door.
- **On another sheet of its chart**, it is read beside its deck element (C4).
- **At another scalar**, it is read only where that scalar certifies. What a reader computes from it there is held in no `Admits` and never stored in a body. It takes the stored value's band as its allowance, with that computation's rounding beside it.
- **The door's entry returns the value already held**, so no other code makes one.

What this means for each operation that derives a row from a row:
- **Rigid motion, a split, a row carried to a rebuilt face:** a clone, as admitted. A split checks each child over its own sub-span. Where the curve or the wall moved, the fit is fitted again.
- **A stretched line:** fitted again. PR 9225 drops the row, and the finished door derives it again.
- **The loop lift:** a reading, never stored or checked again.
- **Another scalar:** clearance's `Interval` read is a reading, and copy-out's target fits its own. A dual is owed none.
- **`CertifiedEnclosure::admit`** stops being public, and `admit_net` returns the held form.

The two designers disagreed on how a lifted fit is represented: as a moved image held as a reading, or as the stored row beside its deck element, behind accessors. Both call that this unit's build, and reversible.

The design question is closed. Dispatched 2026-12-14, stacked on PR 9209's head. Tier: in `work/scalar/log.md`.
