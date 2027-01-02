---
id: main-red-a-cone-sections-form-leaves-its-bound-at-a-wide-cones-far-level-section
kind: issue
title: main red (fuzz): a_cone_sections_form_stays_within_its_bound finds a wide cone's level section whose form is off the exact one past its bound, seed 0x4ddeaae3f9a79ff0
status: open
opened: 2026-12-15
priority: P2
cost: C
---


Found by PR 9029's gate (run 49493108257, the slow-set job, which ran
the row because the PR edits `crates/geom-brep/src/pcurve_cache.rs`) and
replayed on `origin/main` at `c7aaae1b81` (a local debug build) with
`CAD_FUZZ_SEED=0x4ddeaae3f9a79ff0`: `geom-brep`
`pcurve_cache::circle_lane_rows::a_cone_sections_form_stays_within_its_bound`
(`crates/geom-brep/src/pcurve_cache/circle_lane_rows.rs`, the assertion at
line 874) fails on

```
draw 163: α 1.5699480222189872e0, far 0e0, h 4.9970599876930476e2, τ 2.900788546519815e-9: the form is off the exact one past its bound (widest 1.0592896063850084e-8)
```

a cone of half-angle `π/2 − 8.3e-4` with its apex at `(0.3, −0.7, 0.2)`,
cut at height about 500 m, tilted `2.9e-9`. On other seeds the row
passes on main. The fuzz is a counterexample search, so this draw is a
genuine counterexample to `cone_form_within` on main; PR 9029's change
(limb 2's stop) does not touch the cone section's form. Not read
further: whether the form or the bound is wrong.

**A likely cause, not proven** (the review of PR 12332, 2026-12-30): the row's exact form takes the frame's third axis as the exact product `n × u`, and the form takes the stored, rounded one. A wide cone multiplies that rounding by `2·h²·tan α`. With the row reading the stored axis (`frame.v_ref()` in `cone_form_within`), seeds `0x4ddeaae3f9a79ff0` and `0xa07f68fa97e0aeea` pass, and so do 568 other draws from the apex. If that holds for the other seeds, the row is wrong and not the form's bound.

## Done when

The draw is pinned as a deterministic row beside the fix, and the fuzz
passes on its seed.



- 2026-12-18 (`sectcone/plane-cone-on-the-value`, a local `test-fast.sh -p geom-brep` run): a second seed, `CAD_FUZZ_SEED=0x07ee7c200dbf83e0`, fails the same assertion on a level section: `draw 338: α 1.563020534071616e0, far 2.3067859049481433e2, h 4.155163883744107e-1, τ 0e0` (widest `1.96e-15`). The branch does not touch `pcurve_cache` or the cone section's form.
- 2026-12-23 (PR 9707's local slow-set run; replayed red on `origin/main` at `35139514a2`): a fourth seed, `CAD_FUZZ_SEED=0xae8a0080352f7352`, on a tilted section close to the apex: `draw 409: α 1.5652121891950554e0, far 0e0, h -5.323168959544489e-3, τ 1.1619451221780759e-4` (widest `5.23e-19`).
- 2026-12-23 (PR 9843, a local whole `geom-brep` run, replayed on main's `52340b662`): a third seed, `CAD_FUZZ_SEED=0x2b613f4593848af9`, fails it on a level section: `draw 144: α 1.5594166844022888e0, far 8.559672545145965e0, h 4.422839722719448e0, τ 0e0` (widest `1.63e-13`). The branch does not touch the cone section's form.
- 2026-12-24 (PR 10281, a local whole `geom-brep` run at ε 1e-9, optimised; not replayed on main): a further seed, `CAD_FUZZ_SEED=0xc276acc6baeed685`, on a section tilted `1.4e-8`: `draw 35: α 1.563148576254008e0, far 3.860910017211375e3, h -3.3232908300022217e0, τ 1.3955329621290485e-8` (widest `8.70e-14`). The branch does not touch the cone section's form.
- 2026-12-24 (PR 10303's hosted slow set; replayed red on `origin/main` at `454f7290914`): a fifth seed, `CAD_FUZZ_SEED=0xb6e9018168e12391`, on a tilted section: `draw 586: α 1.5601122422995835e0, far 1.8380102621428072e1, h 6.857743585890292e0, τ 2.3723760794785404e-4` (widest `7.76e-13`). The branch does not touch the cone section's form.
- 2026-12-26 (the review of `oneround/world-differences`; replayed red on that branch's base): a sixth seed, `CAD_FUZZ_SEED=0x211f3c164ca617fe`. The branch does not touch the cone section's form.
- 2026-12-26 (PR 9980's hosted slow set; replayed red on `origin/main` at `687c592232`, with the same figures): a seventh seed, `CAD_FUZZ_SEED=0xe9218056bdc1fee9`, on a level section: `draw 155: α 1.5637719582286795e0, far 0e0, h -5.22956488592075e1, τ 0e0` (widest `1.87e-11`). The branch does not touch the cone section's form.
- 2026-12-26 (PR 9980's hosted slow set; replayed red on `origin/main` at `3b4d395872`, with the same figures): an eighth seed, `CAD_FUZZ_SEED=0xdc446676b90d3e81`, on a level section close to the apex: `draw 506: α 1.5665762465747401e0, far 0e0, h 2.5447961746177753e-3, τ 0e0` (widest `1.39e-19`).
- 2026-12-27 (PR 11827's local slow-set run, replayed on main's `2679730657f`): `CAD_FUZZ_SEED=0x5ff9b628977ce92c` fails it on a level section: `draw 193: α 1.5686817500190562e0, far 9.495266859177059e4, h -1.026113355076082e-2, τ 0e0` (widest `1.51e-18`). The branch does not touch the cone section's form.
- 2026-12-24 (PR 10460, a local slow-set run): a ninth seed, `CAD_FUZZ_SEED=0x73823056126ce687`, on a level section close to the apex: `draw 575: α 1.569752437788394e0, far 0e0, h -1.3932720883784873e-3, τ 0e0` (widest `1.35e-19`). The branch does not touch the cone section's form.
- 2026-12-28 (PR 11968's hosted slow set): a further seed, `CAD_FUZZ_SEED=0x32ea505ea7c84c8f`, on a tilted section: `draw 255: α 1.564454614727632e0, far 0e0, h 3.221376270022426e1, τ 9.178796907253748e-4` (widest `2.59e-11`). Replayed red on main's `5140e61fb8` sources with the same figures. The branch does not touch the cone section's form.
- 2026-12-28 (PR 12050's hosted slow set; replayed red on `origin/main` at `5c16c3b0dc6` by its review, probe 52362224355): another seed, `CAD_FUZZ_SEED=0x8c10e94179e0da84`, on a tilted section: `draw 354: α 1.5692503016351516e0, far 0e0, h 8.351038178858133e1, τ 4.1342013414142535e-7` (widest `2.69e-10`). The branch does not touch the cone section's form.
- 2026-12-29 (PR 12113's hosted slow set on geom-brep, probe 52447050063; replayed red locally on `origin/main` at `ff193070fd0`): a further seed, `CAD_FUZZ_SEED=0xb9a9cf6f073bf09b`, on a level section: `draw 162: α 1.5681940712299425e0, far 1.2238747520394969e4, h 1.2268727933382963e-3, τ 0e0` (widest `2.01e-20`). The branch does not touch the cone section's form.
- 2026-12-30 (PR 12243's slow-set job, not replayed on main): another seed, `CAD_FUZZ_SEED=0xce49a0245f7aa95f`, on a section tilted by little of a far cone: `draw 179: α 1.5683646845670725e0, far 1.7492944049453996e4, h 5.995683242414352e2, τ 6.673317414534923e-9` (widest `2.44e-8`). The branch does not touch the cone section's form.
- 2026-12-30 (PR 11948's hosted slow set; replayed red on `origin/main` at `d8770b895d`, probe 52647384763, with the same figures): another seed, `CAD_FUZZ_SEED=0x550b9f9ef0224354`, on a tilted section: `draw 429: α 1.5683556149448945e0, far 0e0, h -2.1600569042616896e-2, τ 5.704257900253061e-8` (widest `1.05e-17`). At its worst station the form misses by `4.40e-18`, 1.77 times its bound there. The branch does not touch the cone section's form.
- 2026-12-30 (PR 12332's hosted slow set; replayed red on `origin/main` at `d8770b895d` in the same probe, with the same figures): another seed, `CAD_FUZZ_SEED=0xa07f68fa97e0aeea`, on a tilted section: `draw 568: α 1.5653998191798977e0, far 0e0, h 1.3245231010310152e-2, τ 5.606751584555088e-7` (widest `2.00e-18`). At its worst station the form misses by `1.83e-18`, 1.07 times its bound there.
- 2026-12-30 (PR 12363's hosted slow set, replayed on main with PR 12355 in, in a local debug build): a fifth seed, `CAD_FUZZ_SEED=0x395f7f7f8c23c2cd`, on a level section: `draw 275: α 1.5705056207348962e0, far 1.1955269809218759e1, h 6.063082618520074e-4, τ 0e0` (widest `4.41e-20`).
- 2026-12-30 (PR 12332's hosted slow set; replayed red on `origin/main`, probe 52667193957, with the same figures): another seed, `CAD_FUZZ_SEED=0x72c5e4744a562a79`, on a tilted section: `draw 161: α 1.568347228520644e0, far 5.841011745138986e4, h 4.016994036581412e0, τ 1.0093869508983494e-7` (widest `3.72e-13`). At its worst station the form misses by `1.64e-13`, 1.16 times its bound there.
- 2026-12-30 (measured, 60 seeds from `0xa07f68fa97e0aeea` on, `origin/main` at `d8770b895d`): 31 of them are red, 42 draws in all, the worst at 6.15 times its bound (seed `0x326925cff1f73f76`, draw 338). So about every second run of this row is red.
