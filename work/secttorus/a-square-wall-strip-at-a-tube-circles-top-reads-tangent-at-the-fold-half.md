---
id: a-square-wall-strip-at-a-tube-circles-top-reads-tangent-at-the-fold-half
kind: issue
title: section_cert's square-wall arm reads a strip crossing at a tube circle's top Tangent at fold_half, at the default ε, on some fuzz seeds
status: closed
opened: 2026-12-11
closed: 2026-12-23
pr: 9872
branch: sectarms/graze-row-reference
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

## Recurrences

The same mismatch, a strip crossing at a tube circle's top read
`Tangent("section_torus_square_wall_fold_half")` at the default ε, on
two more seeds, both on diffs that do not touch the arm or the test:

- **Nightly 49471364971 (main `659e1a5898`), seed `0xfb7a88051f13c5f3`**, with two mismatches:
  - `R 0.011130872135798824`, `r 0.004092776590105972`,
    `(e, z0, rc) (0.004016301571041349, 0.008272880269913099, 0.00825169296983176)`,
    tilt `5.9e-11`: `Degeneracy { tangent: 0.0014331148185553286, top: 3.3791819984557714e-9 }`;
  - `R 0.10465408496738982`, `r 0.09581801912692393`,
    `(e, z0, rc) (0.291271536826287, -0.19713533249237353, 0.21234704592269796)`,
    tilt `0`: `Degeneracy { tangent: 0.03670896794516104, top: 8.038265941756606e-9 }`.
- **PR 9343's slow-set run 49636602861, seed `0x6c7be15cf83f0327`**, with one mismatch:
  `R 0.24180174687767958`, `r 0.12395967086955369`,
  `(e, z0, rc) (0.3443400171963731, -0.006911657701144616, 0.16625703762364918)`,
  tilt `0`: `Degeneracy { tangent: 0.06047358192366696, top: 3.120416314228436e-9 }`.

Every recorded pose has `top` between 1.6e-9 and 8.1e-9, so the
reading sits a few nanometres from the degeneracy at every scale drawn.
That band is the place to look.

## Closed as a copy (2026-12-23)

The same red as `work/germ/the-square-wall-fuzzer-finds-a-strip-crossing-at-a-tubes-top-read-tangent.md`, which holds the cause and the fix: an undecided side at the tube circle's top was read as a tangency. The seeds above were replayed on the fix. All pass at ε 1e-9 and 1e-6; at 1e-12 none shows this red, and those that still fail do so on `work/germ/the-square-wall-arm-reads-a-tangent-past-the-reach-its-row-allows-at-1e-12.md`.
