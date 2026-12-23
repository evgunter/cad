---
id: an-admitted-fit-is-a-pcurve-arm-of-its-own
kind: unit
title: An admitted fit is a pcurve arm of its own: Pcurve::Fitted holds T::Admits of the fit, General holds only what the description states
status: closed
opened: 2026-12-13
closed: 2026-12-23
priority: P1
cost: H
refs: [9208, 9223, 9209, a-trim-side-is-read-clear-of-the-fitted-image-not-of-the-boundary-it-stands-for]
branch: scalar/an-admitted-fit-is-a-pcurve-arm-of-its-own
pr: 9245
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
- `T::Admits` has no map. `PcurveCache::stretched` and `mirror_v`, and `Pcurve::map_points` and `Pcurve::walk`, derive new values from a row at `T`. A `Fitted` row needs either a door that carries an exact map of an admitted value or re-admission: a design point, possibly ratified text.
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

## Census (the unit's PR, first commit; `origin/main` at 539921cee)

Every maker and reader of `Pcurve::Fitted` and `Pcurve::General` in `crates/*/src` and `demos/*/src`, by what it does with the net. "Held" is the fit as its door admitted it (`T::Admits`); "read" is a reading at its own scalar.

**Today every production `General` row is a fit**: `certify_general` is the one production maker of a net row, and it enters a fit. No production code states a `General` row; a description can, through `EdgeDescriptionSpec::chart_image`. So the re-sort below moves every fit to `Fitted`, and a reader that refuses `Fitted` today would refuse every fitted face after it.

### Makers (5)

- `pcurve_cache.rs` `PcurveCache::certify_general`: enters a fit as `General`. **Moves to `Fitted`**, held from `admit_net`'s held form. The lane's one maker (`FittedLane::general_image`).
- `pcurve_cache.rs` `PcurveCache::certify_fitted`, and `FittedLaneOf::certify_fitted` (`fitted_lane.rs`, three impls): an at-`T` door. **Goes.**
- `pcurve_cache.rs` `fitted_defects`: builds `Pcurve::Fitted(clone)` as the checks' own scratch. **Reads the held net**; builds no row.
- `pcurve_cache.rs` `Pcurve::map_chart` (behind `map_affine`, `translate`, `mirror_v`): maps both arms. **`Fitted`: no map** (per operation, below). `General`: stated data, mapped.
- `rate.rs` `Pcurve::walk` and `MapScalar for Pcurve`: crosses both arms. **`Fitted`: no map** (per operation, below). `General`: crossed.

Stated `General` makers: none in production; `EdgeDescriptionSpec::chart_image` (public) states one.

### Operations deriving a row from a row (12)

| Site | Today | `Fitted` | `General` (stated) |
|---|---|---|---|
| `topo::transform` `map_isometry`, `OrientationClass::Net`/`Plane` | clone | clone, as admitted (rigid motion) | clone |
| `topo::transform` `map_isometry`, `Analytic` (`map_affine`) | maps | unreachable (no fit on an analytic chart) | maps |
| `topo::transform` stretched line (`PcurveCache::stretched`, PR 9225) | 9225 drops both | dropped, fitted again at the door | **restated** (`knots_scaled`), as the description's `General` image is (rule on the row type) |
| `topo::revert` `mirrored_v`, `EdgeCurve::with_chart_v_mirrored` | maps | no map: plane charts only, no fit there; refuses if reached | maps |
| `topo::replace_face` `shift_chart_v` | `None` for both | fitted again (the wall moved) | `None` (no net on an analytic chart) |
| `topo::pcurves::site` split (`certify_stated_image` per child) | re-certifies a clone | clone as admitted, **checked over each child's sub-span** | same |
| `topo::pcurves::mint` `carry_rows` (`restated`) | re-certifies | clone as admitted, checked | same |
| `topo::pcurves::mint` `fitted_door` / `decision::certify_walked` on a stored row (`ChartImage::Stated`) | re-certifies | the held row re-checked; refusal relabelled as the lane's gap (`minted_refusal` keys on `Fitted`) | keeps its own term |
| `topo::joint` `JointElement::apply` (shift, sphere twin): the loop lift | maps | **a reading** beside its deck element (C4); see representation | maps |
| `topo::pcurves::decision` spline joint lift (`shift_branch`, `shift_v_branch`) | maps | a reading | maps |
| `topo::copy_out` (`MapScalar::crossed_to`, `RowImage::earned`; `stated_pair_image` crossed) | crosses, re-certifies | target **fits its own** through its lane | crossed, re-certified |
| `topo::clearance` `row_of` (`Pcurve::walk` at the lift, then `chart_box`) | crosses to `Interval` | **a reading** at `Interval`, held in no `Admits`, band as allowance plus rounding | crossed |

At a dual every `Fitted` arm is unreachable (`Unadmitted`).

### Readers that tell the arms apart (re-sorted, 9)

| Site | Today | After |
|---|---|---|
| `Pcurve::speed_bound` (`NoSpeedBound::Fitted`) | `General` bounded, `Fitted` refused | both read `general_speeds` on the net; `NoSpeedBound::Fitted` retires. The held net's speed is a fact about the stored value, not a decision about the model |
| `fitted_record` / `refused_without_the_fitted_door` (`FittedOnly`) | `General` runs checks 1–3 then refuses check 4; `Fitted` refuses unwitnessed | `General` unchanged; `Fitted` has no values where the lane is absent, so its arm reads the held value at a certifying scalar or is unreachable |
| `minted_refusal` (`LaneImage::General`) | relabels `General` | relabels `Fitted`; a stated `General` keeps its own term |
| `mesh` `chords.rs` `reads_the_span` | `General` only | `Fitted` too (reads its speed bound) |
| `mesh` `chords.rs` `chart_image`, NURBS-face arm | both | unchanged |
| `mesh` `trimmed.rs` boundary arm | `General` on a spline chart walks with `δ + ε`; `Fitted` refused | `Fitted` takes the `General` arm (the corner's `δ + ε` already charges the envelope) |
| `topo::props::quad_lane` `rectangle_patch`, trimmed piece | `General` integrated with `Σ L·e`; `Fitted` refused | `Fitted` integrated the same way, envelope charged. README's sentence on volume and area names both arms |
| `topo::spline_trim` `image_pieces` → `Trim::place` | both | the trim side; carries the envelope (below) |
| `topo::chart_region` straight-segment read; `topo::replace_face` | refuse both | unchanged |

### Readers that read the net and do not tell the arms apart (16)

Read the held value at its own scalar; no decision about the model is reached at the site, or the decision charges the row's envelope:
`Pcurve::is_non_iso_form`, `certifying_door`, `needs_fitted_door`, `is_placed`, `eval`, `chart_box`, `PcurveKind::of`, `door_checks`, `closed_form_record`'s refusal (`FittedGradeAtClosedFormDoor`), `closed_bound` `ClosedForm::of`, `patch` `PatchImage::Net`, `rate` `rate_from` and `extends_past_span`, `speed` `finite_input`, `mesh` `memo` key, `topo::injective` `is_enclosed_only` (charges `pcurve_envelope`), `demos/tour` `uvdump` `Form`.

### Readers of an admitted fit (3)

- `topo::pcurves::decision` `spline_gap_closes` answering `Discontinuity`: the gap between two fits read as a definite defect. Carries the two rows' envelopes through the chart's sup stretch, or refuses as the lane's frontier.
- `topo::spline_trim` / `spline_region` `Trim::place`: the side read clear by the band. Carries the envelope. This unit closes `a-trim-side-is-read-clear-of-the-fitted-image-not-of-the-boundary-it-stands-for` if it charges it there.
- `geom-brep` `dihedral::classify_seam`, `SeamFace::Spline { uv }` read off the row: carries the envelope into the normal read, or refuses.

### Test fixtures (~40 sites, in `*_rows.rs`, `rows.rs` and `#[cfg(test)]` modules)

A fixture that builds `Pcurve::Fitted` from a hand net no longer compiles: only the lane makes one. One that stands for a stated net becomes `General`; one that stands for a fit gets it from `FittedLane::general_image`. No test-only maker.

### Not this census (same names, other enums)

`ClassCarrier::Fitted` / `General` (`pair_section`, `offset_derive`), `Decision::Fitted` (`recourse`, `edge_nurbs`), `KefSplice::General` (`euler_kill`), `CertCheck`'s `Self::Fitted` (`certify.rs`), `PcurveKind::Fitted`/`General`.

### The sweep and its blind spot

Pattern: `Pcurve::(Fitted|General)`, `Self::(Fitted|General)` in `pcurve_cache`, `\bFitted\(|\bGeneral\(` in `crates/*/src`, `demos/*/src`; then the callers of `map_affine`, `translate`, `mirror_v`, `mirrored_v`, `shift_branch(_v)`, `stretched`, `Pcurve::walk`/`projected`, `restated`, `certify_stated_image`, `earned`, `stated_pair_image`. It cannot match a reader that reaches a net through a wildcard arm (`_ =>`) or through an accessor that does not name the variant. The second pass is the build: the payload's type changes (`T::Admits<…>`), so every site that binds it fails to compile until it is sorted. A wildcard arm that binds nothing gives one verdict to both arms, and the "tell apart" rows are written per reader to catch one that should not.

### The lift's representation (the designers left it to this unit)

The stored `Fitted` row beside its deck element, behind accessors (`eval`, `chart_box`), at the lift's rows; closed forms and stated `General` images are moved as data, as today. Nothing produces a moved `Fitted`, so "nothing maps an admitted value" holds by type rather than by a reading type every reader has to learn.

### Missed by the census, found in review (fix pass, 2026-12-14)

The sweep's blind spot held these. Each is now sorted, with its row:
- **The slow rows that asserted a `General` row as the lane's.** Each now asserts the fit, and the PR body lists them (`spline_pair_any_carrier`, the lofted cylinder's `rational_fitted_faces`, `pcurve_general`'s relabel, the `r2_p2_consumer` example).
- **`ChartImage::Stated`**: a stored fit comes back with this label. The relabel now keys on the arm (`ChartImage::refused`), not the label.
- **`Trim::ring_shift`, `ring_decks` and `place_in_cover`**: the ring door built a trim with no fit's charge. A loop's `Chain` now carries the allowance into every trim door.
- **`MapScalar for Pcurve`'s `unreachable!`**: reachable through `EdgeDescriptionSpec::chart_image` crossed. The impl is gone, and a description stating a fit crosses as `CertifyError::FitStated`.
- **`Body::stated_pair_image`**: hands a stored fit to the incidence limb, which meters it as a witness. The reader says so.

`PcurveCache::certify_general` is renamed `admit_fit`.

**What holds "a `General` holds only a stated net".** The type holds half of it: a moved net cannot be held as `Fitted`. It does not stop a fit's net, read through `Pcurve::net`, from being held as a `General`. The rest is held outside the type:
- `admit_fit` is the one maker of a fit and the one caller of `admit_net`. `scripts/gates/from-computed-sites.sh` holds that census.
- The rows (`fitted_arm_rows` in geom-brep and topo) pin each reader's arm.
- The one reader that builds a `General` from a fit's net, clearance's certificate chart curve (`row_at_interval`), says at its site why that is a reading no body stores.

## Closed by PR 9245 (2026-12-23)

`Pcurve::Fitted` holds `T::Admits` of the fit, and its one maker is `PcurveCache::admit_fit`. `General` holds a stated net alone. Nothing maps a fit: a motion keeps it, a split checks it again over its own span, a stretch and a crossing to another scalar drop it and fit again, and a lifted loop reads it beside its deck element. Every reader that decides from one charges `FitAllowance`, the band's whole zero threshold, and a decision two fits can move charges both (`FitAllowance::together`).

What it leaves:
- `a-joint-gap-at-a-fit-is-padded-as-if-the-chart-were-isometric` (P2): the pad at a joint is right on an isometric chart alone.
- `every-smooth-seam-at-a-fit-refuses` (P2): the pad is the whole threshold, so no smooth seam reads at a fit.
- `a-lifted-rows-shift-rounding-is-charged-by-no-reader` (P2): open still, as that row now says.
- `mint::computed_foot`'s marker is owed to `from-computed-claims-a-zero-tangent-at-a-dual`: it builds a candidate iso line, which is no fit.
- `work/ciw/stable-rustdoc-does-not-check-a-compile-fail-doctests-error-code.md` (P3), found beside it.
