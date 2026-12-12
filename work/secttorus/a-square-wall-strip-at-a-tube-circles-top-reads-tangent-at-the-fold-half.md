---
id: a-square-wall-strip-at-a-tube-circles-top-reads-tangent-at-the-fold-half
kind: issue
title: section_cert's square-wall arm reads a strip crossing at a tube circle's top Tangent at fold_half, at the default ε, on some fuzz seeds
status: open
opened: 2026-12-11
---


## Finding

`topo` `boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
(`crates/topo/src/boolean/section_cert/square_search.rs:672`) draws a
fresh fuzz seed each run, and on some seeds it fails at the default ε. It is
red in four `topo` slow-set probe runs and green in a fifth, on code
whose `section_cert` and torus arms are main's:

- main `9007f10902`: 48717013067;
- main `d43464bdf1`: 48731820483;
- PR 8948's heads, which do not touch either: 48725288514, 48732947730;
- green on 48749790288.

The seed from 48731820483 replays the failure on main `d43464bdf1`
(probe 48830706449, the seed exported in the probe's workflow). So the
red follows the seed, not the code under test:

```
CAD_FUZZ_SEED=0x59c7de31ed1f24d7 CAD_FUZZ_EFFORT=1 cargo nextest run -p topo --profile ci --ignore-default-filter \
  -E 'test(=boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section)'
```

The seed's two mismatches are both "a strip crossing at a tube circle's
top", read `Tangent` at `section_torus_square_wall_fold_half`
(`crates/geom-brep/src/pair_section/torus_arms.rs:916`) where the traced
section disagrees:

- `R 30.39665015246339`, `r 15.610331941005796`,
  `(e, z0, rc) (34.06865067363044, 17.506553110741763, 4.132704028253432)`,
  tilt `1.3e-16`: `Degeneracy { tangent: 1.8555266499975573, top: 4.009033993668254e-9 }`;
- `R 0.6207235174467199`, `r 0.388654005233031`,
  `(e, z0, rc) (-0.5736305120863376, 0.27501922490039976, 0.12300656427616075)`,
  tilt `1.42e-12`: `Degeneracy { tangent: 0.00937178394308713, top: 1.625142451167072e-9 }`.

The other seeds this test has failed on
(`the-torus-gaps-rounding-charge-is-first-order-and-reads-the-world-origin`)
read `Tangent("ct_critical_gap_straddle")` on a pipe along the core's
tangent, at ε 1e-6 or 1e-12. This one is a different arm and a different
pose, at the default ε. It has not been traced. Filed by EMBEDWALK's
PR 8948 fix pass, which does not touch the test or the arm.
