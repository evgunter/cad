---
id: the-cone-convention-ladder-is-spelled-five-times
kind: issue
title: The cone's half-angle convention ladder (sin α, cos α levered, ConeAtTheBand / DegenerateOperand) is spelled at six sites under six prefixes
status: closed
opened: 2026-11-22
closed: 2026-12-24
cost: M
priority: P1
branch: coneslope/one-ladder
---


Found in PR 7357's review. Each of these sites decides a cone's half-angle against its convention `0 < α < π/2`, the same way: `sin α`, then `cos α`, each levered across an extent; `Zero` gives `SectionError::ConeAtTheBand` and negative gives `DegenerateOperand`. Each site spells the ladder itself under its own prefix:
- `intersect.rs` `plane_cone_section` (~2374, `pn_aperture_sin` / `pn_aperture_cos`);
- `intersect.rs` `coaxial_cone_sphere` (~3195, `kos_aperture_*`);
- `intersect.rs` `coaxial_cone_torus` (~3346, `kot_aperture_*`);
- `intersect.rs` `cone_cylinder_section` (~3596, `coc_aperture_*`, beside `coc_seam_off_axis`);
- `pair_section/cones.rs` `carrier` (`kc_cone_aperture_*`, `ConeDecision::{ApertureSin, ApertureCos}`);
- `pair_section/cone_torus.rs` `aperture` (`kt_aperture_*`, `ConeTorusRefusal::Aperture`), added by PR 7395.

The prefixes are K-funnel names per site, so one home must either take the names as an argument or the sites must agree on one name pair. That choice touches k-lint baselines, which is why PR 7357 left the fifth copy beside the four, and PR 7395 the sixth beside the five, rather than moving them. What the class could not match by this grep: a cone convention ladder that is not written with the `aperture` word, for example one reading `tan α`.

- 2026-12-24 — P1, unbanded until now: one decision written at six sites, and each new cone pair adds one. Cost M. The names are typed enums now (`SectionPoseRead::PlaneConeSin` and its kin, `ConeDecision::ApertureSin`, `ConeTorusRead::ApertureSin`), so the string prefixes above no longer grep. `the-cone-stores-its-slope` changes what the ladder decides (`k > 0` and `1/k > 0`), so one home is cheapest before it or with it. (Tracker clean-up)

## Spec (2026-12-24)

One home for the ladder, read at all six sites and any other found since. **Tier: single, style.** It lands before the slope unit, as its own PR, so that the slope changes one ladder. Each site keeps the decision names that its refusal and its K statistics report, handed to the home, unless one name pair is shown to serve every site.

## Closed

2026-12-24, PR 10791. `geom_brep::aperture::decided_open` is the one home, read at all six sites, each with its own names and lever. The section refusal for a decided negative is gone: no half-angle that the mint holds decides negative, which a row pins at every scalar. What it leaves is filed: `work/ssiedge/a-cone-decided-at-its-edge-ends-the-march-with-no-tolerance.md`, and the producers' unreached refusals in GERM's row on the decided-negative arms.
