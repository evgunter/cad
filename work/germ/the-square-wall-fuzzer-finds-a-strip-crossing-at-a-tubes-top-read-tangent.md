---
id: the-square-wall-fuzzer-finds-a-strip-crossing-at-a-tubes-top-read-tangent
kind: issue
title: section_cert's square-wall fuzzer finds a strip crossing at a tube circle's top read Tangent(section_torus_square_wall_fold_half) at the default eps, on seed 0x022535f5aad7ede2
status: closed
opened: 2026-11-18
closed: 2026-12-23
pr: 9872
branch: sectarms/graze-row-reference
priority: P2
cost: M
---

Found by lane `embed/conic-vertex` (EMBED, 2026-11-18) at the PR 7105
reviewer's prompt, on a checkout of main `d0579ebd` with that PR merged.
The PR touches only `topo::injective` and a sweep test, which this arm
does not read, so the red is main's (a counterexample this seed finds).

`topo boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
at the default ε, `CAD_FUZZ_EFFORT=1`:

```text
[fuzz] section_cert_square_search: seed=0x022535f5aad7ede2 effort=1
1 mismatches (reproduce with CAD_FUZZ_SEED=0x022535f5aad7ede2 CAD_FUZZ_EFFORT=1):
a strip crossing at a tube circle's top: R 26.66550072636465, r 14.591006396843138,
(e, z0, rc) (27.607069375956343, 13.88583701914881, 1.1763568242880624), tilt 0:
R-tan at Degeneracy { tangent: 0.5030737054907064, top: 2.090087436457111e-9 }:
Tangent("section_torus_square_wall_fold_half")
```

The shape looks like GERMTAIL's
`square-wall-crossing-at-a-tubes-top-refuses-r-order` (the wall crossing
the tube at its top parallel), here read `Tangent` at `top` 2.1e-9 from
the degeneracy. Not traced: whether the fuzzer should classify this
case as that row's known refusal, or the arm misreads it. Pin the seed
beside whichever fix.

Moved from HONEROOT to GERM on 2026-11-20, by `git mv`, when HONEROOT merged into GERM: HONEROOT held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one GERM carries.

**More seeds (2026-11-20, ONEROUND's `oneround/lever-doors` lane).** On a clean worktree of `origin/main`, `CAD_FUZZ_SEED=0xcd26a5f82fb7b695 CAD_FUZZ_EFFORT=1` gives 2 mismatches, both `Tangent("section_torus_square_wall_fold_half")`. On that lane's branch (which does not touch this arm) seeds `0x1` and `0x2` fail and `0x3` passes; those three were not replayed on main. So the counterexample is not rare: three of the four seeds tried find it, and the row's fuzzer, which varies its seed, is red on most runs of the slow set.

**Another seed (2026-11-20, ONEROUND's `oneround/lever-sites-topo` lane).** `CAD_FUZZ_SEED=0x7268e17b993b86d7 CAD_FUZZ_EFFORT=1` gives 2 mismatches, both on that lane's base (`oneround/lever-doors` merged with `origin/main` at `3c300524`) and on its head; the lane does not touch this arm.

**Another seed (2026-11-21, GERM's `germ/crossing-consumers` lane, U3b).** `CAD_FUZZ_SEED=0x5d5157bb6763023d CAD_FUZZ_EFFORT=1` gives 1 mismatch on the lane's base, `germ/crossing-pose-cross` at `4303b022e8` (the lane's diff stashed): a strip crossing at a tube circle's top, `R 0.0173, r 0.00329, (e, z0, rc) (-0.01474, -0.000586, 0.00372)`, tilt 1.8e-14, `R-tan at Degeneracy { tangent: 1.57e-4, top: 1.04e-9 }: Tangent("section_torus_square_wall_fold_half")`.

## A second seed, red on main (SECTCONE, 2026-11-22)

PR 7354's CI hit this row at seed `0x505cee7548d8cc42` (`CAD_FUZZ_EFFORT=1`), run 45030556881, five mismatches of this class. Replayed on `origin/main` at `bed968e40c` with `CAD_TOLERANCE_EPS=1e-12`, it is red there too, with two mismatches:

- `R 0.021898704449694648, r 0.018203982349515643, (e, z0, rc) (-0.06811568974321162, -0.021356084056413805, 0.06083591524589301), tilt 1.598e-16`: R-tan at `Degeneracy { tangent: 0.008280659414815934, top: 1.1733392035750967e-12 }`, `Tangent("section_torus_square_wall_fold_half")`;
- `R 0.8637907423392572, r 0.18053832653197224, (e, z0, rc) (-0.7884287255576242, 0.19244301189147156, 0.07629649472069315), tilt 5.373e-14`: R-tan at `Degeneracy { tangent: 0.050161778987343975, top: 1.5452916724001398e-12 }`, the same predicate.

2026-11-23 — HELDRECORDS `nary-lineage` lane (PR 7516, head fe80aa31ec): red locally at `CAD_FUZZ_SEED=0x2f68e664d3d325c9 CAD_FUZZ_EFFORT=1`, 2 mismatches, both "a strip crossing at a tube circle's top … Tangent("section_torus_square_wall_fold_half")" (R 15.451, r 3.026; R 0.946, r 0.717).

## 2026-11-22 — a second seed (PR 7395's slow-set run)

The same shape on seed `0xcfa453b4ae9f0a91` (`CAD_FUZZ_EFFORT=1`, default
ε), in CI on PR 7395, which does not touch the square-wall arm:

```text
a strip crossing at a tube circle's top: R 10.682974235606407, r 3.026841427789205,
(e, z0, rc) (-10.56320449591688, 3.1214447215157057, 0.15262559901396516),
tilt 0.00000000000000641608758379722: R-tan at Degeneracy { tangent: 0.0557253697477349,
top: 8.348044200356952e-10 }: Tangent("section_torus_square_wall_fold_half")
```

And a third, seed `0xe6f724928c971c91`, on PR 7395's next run: three
mismatches of the same shape, `top` 3.28e-9 and 3.38e-9, read
`Tangent("section_torus_square_wall_fold_half")`. The fuzzer is red on
main's nightly too (`work/green/nightly-1115-residue-the-reds-no-lane-holds.md`,
seed `0x96ec838c8a0d073e` at 1e-12).

**Another seed (2026-11-22, HELDRECORDS' `heldrecords/nesting` lane, whose diff this arm does not read).** `CAD_FUZZ_SEED=0x127a80287c19c581 CAD_FUZZ_EFFORT=1` at the default ε gives 2 mismatches of this class: `R 38.834, r 26.194, (e, z0, rc) (35.239, 30.287, 5.4475)`, tilt 1.2e-14, `Degeneracy { tangent: 1.142, top: 3.74e-9 }`; and `R 0.36623, r 0.32703, (e, z0, rc) (0.39027, 0.26587, 0.065705)`, tilt 8.0e-14, `Degeneracy { tangent: 0.00564, top: 5.69e-10 }`; both `Tangent("section_torus_square_wall_fold_half")`.

**Another seed, red on main (2026-11-23, ONEROUND's `oneround/conic-readers` lane).** `CAD_FUZZ_SEED=0x28ab5920d3c632ea CAD_FUZZ_EFFORT=1` at the default eps gives 1 mismatch on a clean worktree of `origin/main` at `2b9cd8b24`, and the same one on the lane's branch (which changes no formula this arm reads): a strip crossing at a tube circle's top, `R 3.7722725905900796, r 1.0650391083001807, (e, z0, rc) (-4.8298983194402485, 3.5969163843253504, 2.743897725051316)`, tilt 0, `R-tan at Degeneracy { tangent: 0.059752967741008245, top: 4.306466294679012e-10 }: Tangent("section_torus_square_wall_fold_half")`.

Another, seed `0x6007c6a9f3e13c4d` (ORBIT's `orbit/torus-touch-build`,
2026-11-23, at the default eps; the square-wall arm is untouched there):
one mismatch of the same shape, `R 1.210, r 0.846`, `top` 2.98e-9, read
`Tangent("section_torus_square_wall_fold_half")`.

Another seed, from CI's slow set on lane `orbit-tilt`'s PR 7617
(`CAD_FUZZ_SEED=0x71703484f672850c`, `CAD_FUZZ_EFFORT=1`, CI run
45347387574, 2026-11-24): two mismatches of the same shape, both read
`Tangent("section_torus_square_wall_fold_half")`. The first is at
`R 13.60, r 11.48`, tilt 0, `top` 3.79e-9. The second is at
`R 0.0239, r 0.0201`, tilt 4.7e-12, `top` 1.57e-9. The PR leaves the
square-wall arm untouched. The seed reproduces both mismatches on
main `341d62e9a6` (a local replay).

Another draw, from CI's slow set on lane `orbit-onelever`'s PR 7713
(`CAD_FUZZ_SEED=0x3c2bb516555b426d`, `CAD_FUZZ_EFFORT=1`, CI run
45398921416, 2026-11-24): `a strip crossing at a tube circle's top`,
`R ≈ 31.15`, `r ≈ 11.50`, tilt 0, read
`Tangent("section_torus_square_wall_fold_half")` at `top ≈ 8.8·10⁻⁹`.
It reproduces on main `68af2aa3e` (a local replay).
The next run of that PR drew `CAD_FUZZ_SEED=0xb09da3f2f11b9405` (CI run
45405107980): three more strips crossing at a tube circle's top, each
read `Tangent("section_torus_square_wall_fold_half")` at `top` between
`1.4·10⁻⁹` and `7.2·10⁻⁹`. Two consecutive random draws failing says
the class is dense at `CAD_FUZZ_EFFORT=1`, so any PR that edits
`section_cert.rs` meets it.

Another, on lane `sectcone`'s PR 7725 (`CAD_FUZZ_SEED=0x19cd8a1893d734c4`,
`CAD_FUZZ_EFFORT=1`, CI run 45497745772, 2026-11-24): one strip crossing
at a tube circle's top, `R ≈ 0.0373`, `r ≈ 0.0353`, tilt 0, read
`Tangent("section_torus_square_wall_fold_half")` at `top ≈ 5.3·10⁻¹⁰`.
That PR changes only how the certificate maps a cone's `ConeAtTheBand`,
which this arm never raises.
Its next run (CI run 45501517090) drew `CAD_FUZZ_SEED=0x13c5b6684404a940`:
three more, `R` from `21.5` to `96.6`, `top` between `6.8·10⁻¹⁰` and
`2.1·10⁻⁹`, the same row.

**Another seed (2026-11-25, INSIDE's `inside-quartic-disc` lane).** `CAD_FUZZ_SEED=0x0ce22f7fb46f30e4 CAD_FUZZ_EFFORT=1` gives 2 mismatches on a clean `origin/main` at `133ca95e0` (the lane's diff stashed), both a strip crossing at a tube circle's top read `Tangent("section_torus_square_wall_fold_half")`: `R 0.1754, r 0.05796, (e, z0, rc) (-0.1788, -0.05236, 0.006557)`, tilt 2.1e-12, `Degeneracy { tangent: 1.07e-3, top: 3.19e-9 }`; and `R 0.05041, r 0.03782, (e, z0, rc) (0.02939, -0.05816, 0.02925)`, tilt 0, `Degeneracy { tangent: 5.23e-3, top: 4.19e-9 }`.

**Another seed (2026-11-26, HELDRECORDS' `minted-door` lane).** `CAD_FUZZ_SEED=0xf7b9a2eb1057630d CAD_FUZZ_EFFORT=1` gives 1 mismatch on that lane's merge base `ffc8c37d4` (release profile), the same row: `R 0.02047, r 0.01755, (e, z0, rc) (-0.01942, -0.01756, 0.001044)`, tilt 0, `Degeneracy { tangent: 1.007e-3, top: 1.11e-9 }`.

## 2026-12-02: another seed (EMBEDCHART, `embedchart/chart-image`)

Seen running `topo --lib` on that lane's branch, and replayed on
`origin/main` `43b282b24` alone, where it fails the same way, so it is
main's: `CAD_FUZZ_SEED=0x380ea74e33bcf3c9 CAD_FUZZ_EFFORT=1`, "a strip
crossing at a tube circle's top: R 0.02484510430759683, r
0.0051583665650112185, (e, z0, rc) (-0.009050665753276503,
-0.02134759507447295, 0.022617584108546494), tilt 2.2193597277501774e-9:
R-tan at Degeneracy { tangent: 0.0012206479575702367, top:
6.549585790383006e-9 }: Tangent("section_torus_square_wall_fold_half")".

## Another seed (2026-11-24)

The slow-set step of `test (kernel)` on PR 7721's head 4b6cfc0f (the `from_f64` split; it does not touch `section_cert`), run 45460205943, at the default ε:

```text
2 mismatches (reproduce with CAD_FUZZ_SEED=0xd027c20af504f7e6 CAD_FUZZ_EFFORT=1):
a strip crossing at a tube circle's top: R 9.41951976376279, r 4.38808298174347, (e, z0, rc) (-16.64717054535688, 4.921991505656265, 11.786281126728884), tilt 0: R-tan at Degeneracy { tangent: 1.3462250036522407, top: 7.074500985027043e-10 }: Tangent("section_torus_square_wall_fold_half")
a strip crossing at a tube circle's top: R 62.79382200103899, r 44.55596502513693, (e, z0, rc) (165.1146266545549, -40.492230777656104, 102.40146972380528), tilt 0: R-tan at Degeneracy { tangent: 36.9157707380144, top: 3.018982397406944e-9 }: Tangent("section_torus_square_wall_fold_half")
```

The next two runs of PR 7721 drew `CAD_FUZZ_SEED=0x7524c41ade058619` (run 45485049297) and `CAD_FUZZ_SEED=0x03acbac5e63306b2` (run 45491038880, three mismatches): three consecutive draws failing on a PR whose diff does not touch `section_cert`.

2026-12-05, the EMBEDCORNER lune-width lane, locally on main `e503d293f` (dev profile): `CAD_FUZZ_SEED=0x44c75a69443fee3d CAD_FUZZ_EFFORT=1` gives two mismatches, both a strip crossing at a tube circle's top read `Tangent("section_torus_square_wall_fold_half")` (`R 0.2869, r 0.02305, top 6.08e-10`; `R 14.92, r 14.05, top 1.49e-9`).

PR 8242 (ONEROUND, a diff that does not touch `section_cert`) drew `CAD_FUZZ_SEED=0x7b80ef009e1b52bd` on run 47439876293: four mismatches, each "a strip crossing at a tube circle's top", R-tan at `Degeneracy`. The same seed on the PR's base `d64513bad` (origin/oneround/whole-face-verdicts) gives the same four lines.

**Another seed (2026-12-05, ONEROUND's `oneround/verdict-use` lane).** PR 8242's hosted run 47478249609 (slow set, default ε) hit this row at `CAD_FUZZ_SEED=0xb5ec207f617d4080 CAD_FUZZ_EFFORT=1`, 3 mismatches, all "a strip crossing at a tube circle's top" (first: `R 0.0868, r 0.0615, (e, z0, rc) (0.0821, 0.0709, 0.0105)`). Replayed on the lane's base `oneround/ev-sector-bound` at `10905a9713`, the same 3 mismatches come out; the lane does not touch this arm.

**And one more (2026-12-05, the same lane).** PR 8242's run 47481288209 hit `CAD_FUZZ_SEED=0x5f3383bbbd80cb24 CAD_FUZZ_EFFORT=1`, 1 mismatch of this class (`R 0.0731, r 0.0632, (e, z0, rc) (-0.0759, -0.0607, 0.00377)`, tilt 0); the same mismatch comes out on the base `10905a9713`.

**And another (2026-12-05, ONEROUND orchestrator).** PR 8242's run 47514639332 (slow set, step 15) hit `CAD_FUZZ_SEED=0xbaf115afcd1ba365`, 1 mismatch, read from the hosted log by the unit's reviewer; the lane reports the same on its base `7202169fe5`.

**Another seed (2026-11-29, PR 7850's hosted `test (kernel)` at
`4d12ed1d3c`).** `CAD_FUZZ_SEED=0x5e3f95d0c08de646 CAD_FUZZ_EFFORT=1`:
1 mismatch, a strip crossing at a tube circle's top read
`Tangent("section_torus_square_wall_fold_half")`: `R 50.26, r 23.82,
(e, z0, rc) (52.73, -20.89, 3.835)`, tilt 0,
`Degeneracy { tangent: 1.048, top: 2.96e-9 }`. The PR touches no
section code.

- 2026-11-25 — **another seed, from HELDRECORDS' PR 7783 evidence run** (default ε, full default profile): `0xa248c5121bcb5060` at `CAD_FUZZ_EFFORT=1`, one mismatch, `R 0.41292665941255036, r 0.19034989408403494, (e, z0, rc) (0.1695379755981183, -0.13807672361394843, 0.40878122953527124), tilt 0`: R-tan at `Degeneracy { tangent: 0.0005242136674796782, top: 1.2244823488494205e-9 }`, `Tangent("section_torus_square_wall_fold_half")`. Replayed red on `heldrecords/split-on` at `80f11deb86`, which that diff does not touch here.

**Another seed (2026-12-06, HELDRECORDS' `stack-land` lane, PR 7421's evidence run).** `CAD_FUZZ_SEED=0xf6389b4afc23bd89 CAD_FUZZ_EFFORT=1` at the default ε gives 2 mismatches, both a strip crossing at a tube circle's top read `Tangent("section_torus_square_wall_fold_half")` (`R 8.004, r 1.735, top 7.8e-10`; `R 61.00, r 53.90, top 1.37e-9`). The same seed fails identically on main `1fbb4577f2` (a local replay).

- 2026-12-06 — another seed, at ε 1e-12, from SPLICE's probe run 47621659616 on `splice/torus-composite-about-the-core`. It reproduces on main's own sources (measured locally with that branch's composite files reverted): `CAD_FUZZ_SEED=0xea3865411a2e46a3 CAD_FUZZ_EFFORT=1 CAD_TOLERANCE_EPS=1e-12` gives 2 mismatches, both a strip crossing at a tube circle's top read `Tangent("section_torus_square_wall_fold_half")`. The first is R 0.4298432799266983, r 0.32816285525475514, (e, z0, rc) (−0.32815799433610315, 0.2517791924804135, 0.12717846218889658), tilt 0, `Degeneracy { tangent: 0.0508, top: 1.05e-12 }`. The second is R 0.08135716562155763, r 0.04727786259921034, (e, z0, rc) (−0.055213247857413925, 0.03899764094808669, 0.09014969189334465), tilt 1.87e-14, `Degeneracy { tangent: 0.00387, top: 3.76e-13 }`.
- 2026-12-07 — two more seeds at ε 1e-9, from SPLICE's `probe.yml` runs of `topo`'s `boolean::` lib tests with the slow set on `splice/keys-only-mint-on-the-spouted-fold` (a branch whose diff, the chord join's ring re-homing, this surface-pair test does not reach): run 47717981335, `CAD_FUZZ_SEED=0xd5947a181031e10b` (1 mismatch), and run 47733600998, `CAD_FUZZ_SEED=0xb010e0f3d4da78f7` (3 mismatches), each a strip crossing at a tube circle's top read `Tangent("section_torus_square_wall_fold_half")`:

  ```
  1 mismatches (reproduce with CAD_FUZZ_SEED=0xd5947a181031e10b CAD_FUZZ_EFFORT=1):
  a strip crossing at a tube circle's top: R 8.296501864680115, r 1.5547657886998119, (e, z0, rc) (-6.675307916337892, -0.33097735508989157, 2.486824685047768), tilt 0: R-tan at Degeneracy { tangent: 0.6010815412580643, top: 1.6745018704966697e-9 }: Tangent("section_torus_square_wall_fold_half")
  ```
  ```
  3 mismatches (reproduce with CAD_FUZZ_SEED=0xb010e0f3d4da78f7 CAD_FUZZ_EFFORT=1):
  a strip crossing at a tube circle's top: R 0.326566849087906, r 0.01922650457709257, (e, z0, rc) (0.3476155358045749, -0.27040959353404215, 0.7194545342209956), tilt 0: R-tan at Degeneracy { tangent: 0.012290485187594569, top: 3.798793613007945e-9 }: Tangent("section_torus_square_wall_fold_half")
  a strip crossing at a tube circle's top: R 0.050102512351824884, r 0.033716348212343, (e, z0, rc) (0.04131102604878803, -0.05506559768901357, 0.02308853973183138), tilt 0: R-tan at Degeneracy { tangent: 0.0010419048795572011, top: 3.8298756527277433e-10 }: Tangent("section_torus_square_wall_fold_half")
  a strip crossing at a tube circle's top: R 0.025453166810490795, r 0.022742380700109907, (e, z0, rc) (-0.024487797018111372, -0.023733740754324377, 0.0013837398860348036), tilt 0: R-tan at Degeneracy { tangent: 0.0003727547398163916, top: 8.95787435114398e-10 }: Tangent("section_torus_square_wall_fold_half")
  ```

## 2026-12-07 — another seed, from `heldrecords/lineage-read`'s measurement

Hosted `probe.yml` (topo, default ε, slow set) on head `heldrecords/lineage-read`
(a change to the Boolean's parting, nowhere near the section
certificate) drew seed `0x34f97ecdc797afda`: one mismatch, "a strip
crossing at a tube circle's top", R 0.04634372730460257, r
0.034847069949672356, (e, z0, rc) (0.14757276946079678,
-0.1561025111125514, 0.1579563212969106), tilt 1.4666512500679065e-12:
R-tan at `Degeneracy { tangent: 0.006751481953659544, top:
4.9059168394371966e-9 }`, `Tangent("section_torus_square_wall_fold_half")`.
The base run (main `89b6255c7`, another seed) passed.

## 2026-12-07 — another seed, on main `8eb91f270`

Hosted probe run 47888600239 (`heldrecords/crossings-one-key-base-te-default`,
default eps): `the_square_wall_arm_agrees_with_the_traced_section` found 2
mismatches, both `Tangent("section_torus_square_wall_fold_half")` at a strip
crossing at a tube circle's top. Reproduce with
`CAD_FUZZ_SEED=0x33e7dacf19b10ad1 CAD_FUZZ_EFFORT=1`.
- 2026-12-08 — another seed, from `heldrecords/lineage-read`'s second measurement (topo, default ε, slow set; base main `c8db2d2be` and head both red on their own seeds): `0xa2f825077488e4ae`, "a strip crossing at a tube circle's top", R 0.2646818022459709, r 0.050793789967557346, (e, z0, rc) (0.3249875862534278, -0.03073682012025207, 0.10141019765839243), tilt 0, `Degeneracy { tangent: 0.017070664160876506, top: 1.099838997653535e-9 }`, `Tangent("section_torus_square_wall_fold_half")`.

## Another seed (2026-12-05, `embedcorner/gate-standing`)

`CAD_FUZZ_SEED=0xf0bfe80c7c015d62 CAD_FUZZ_EFFORT=1` reds the row on
main `6f89a1f6b` (dev build, default ε) and on the branch alike: "a
strip crossing at a tube circle's top: R 13.415675852332987, r
8.569333368444385, (e, z0, rc) (7.624217596612913, -8.16975207793611,
5.805226434545529), tilt 0.000000000000000950166800303768: R-tan at
Degeneracy { tangent: 4.360278114187178, top: 1.7978392108375374e-9 }:
Tangent("section_torus_square_wall_fold_half")". The same class as
this row's seed.
- 2026-12-09 — another seed, from `embedcorner/gate-standing`'s topo lib run after merging main `06ad98a850` (dev build, default ε): `CAD_FUZZ_SEED=0x6aa1ac769965dfb1 CAD_FUZZ_EFFORT=1`, 5 mismatches, each "a strip crossing at a tube circle's top" read `Tangent("section_torus_square_wall_fold_half")`. The branch does not touch the section certificate.
- 2026-12-09 — another seed, from PR 8269's hosted `test (kernel)` (run 48351870963, head `b823bb5eef`): `CAD_FUZZ_SEED=0xbaeec5c2c063a1d2 CAD_FUZZ_EFFORT=1` reds the row at `square_search.rs:703`, on the head and on main `06ad98a850` alike (replayed by the PR's re-reviewer).
- 2026-12-09 — another seed, from PR 8269's hosted `test (kernel)` (run 48392060958, head `ba441de8ba`, a change that does not touch the section certificate): `CAD_FUZZ_SEED=0x4767758683b91a06 CAD_FUZZ_EFFORT=1`, 1 mismatch, "a strip crossing at a tube circle's top: R 6.113644617950275, r 2.61107317173384, (e, z0, rc) (5.24358790982061, -1.8646637439701932, 1.146353219418244), tilt 1.65e-12: R-tan at Degeneracy { tangent: 0.3999, top: 2.40e-9 }", `Tangent("section_torus_square_wall_fold_half")`.

## 2026-12-09 — another seed (TANG, branch `tang/pinch-u2d-star`)

The same reading at `CAD_FUZZ_SEED=0xff44bb3f1e1b5458 CAD_FUZZ_EFFORT=1`,
default ε, on a branch that touches only the node pass: a strip
crossing at a tube circle's top, `R 17.0401282414605`,
`r 14.212125505694905`, `(e, z0, rc) (-19.04110031842965,
17.684914058122338, 4.008010673402515)`, tilt `1.12e-12`, read
`Tangent("section_torus…")` with `top 3.07e-9`.

- 2026-12-10 — two more seeds, from PR 8825's hosted `test (kernel)` (TANG U2d, a change to the node pass only): `CAD_FUZZ_SEED=0xe79b140bc1cf2168 CAD_FUZZ_EFFORT=1` (head `a7631064f`, two mismatches) and `CAD_FUZZ_SEED=0xf90782e13ba742c1 CAD_FUZZ_EFFORT=1` (head `9001e6746`, one mismatch).
- 2026-12-09, PR 7776's hosted gate (default ε, the slow set, the PR's merge with main of that day): `CAD_FUZZ_SEED=0x5b3c39c8d8f9e00d CAD_FUZZ_EFFORT=1` gives two mismatches of this kind, "a strip crossing at a tube circle's top … R-tan at Degeneracy { tangent: 0.013995218909811591, top: 5.303711109183595e-9 }: Tangent(\"section_torus_square_wall_fold_half\")" and one at `tangent: 0.15590707641842494, top: 1.4400409753534404e-9`. The PR does not reach the square arm (a plane × torus reading in `topo`); the gate's change filter selected the row for this diff.

**Another seed, red on main (2026-12-06, EMBED's `embed/widths-as-signs` lane).** `CAD_FUZZ_SEED=0x0358bb715f0bb263 CAD_FUZZ_EFFORT=1` at the default eps gives 2 mismatches on `origin/main` at `baf615aee` (test profile at opt 1; the lane's change to `topo::injective`, which this arm does not read, switched off), both a strip crossing at a tube circle's top read `Tangent("section_torus_square_wall_fold_half")`: `R 40.176, r 4.3202, (e, z0, rc) (-43.507, -14.663, 10.866)`, tilt 0, `Degeneracy { tangent: 0.1496, top: 1.56e-9 }`; and `R 5.1696, r 4.5625, (e, z0, rc) (-11.212, 9.4714, 7.7850)`, tilt 2.1e-12, `Degeneracy { tangent: 1.113, top: 1.21e-9 }`.

## Closed (2026-12-23)

**The search was right, and so was the arm. Topo's reading of the arm's refusal was wrong.** The arm asks which side of the tube circle's top a crossing stands on (`section_torus_square_wall_fold_half`, `section_torus_square_wall_edge_over`). Where that margin is decided `Zero`, `geom_brep` refuses `SectionError::Unordered`, and topo reads R-order. Where it is undecided, in the band's gap, `geom_brep` refuses `SectionError::Escalated`, since the refusal stands by its margin (`work/onecopy/the-section-tables-refusal-states-no-standing.md`, 2026-11-10). `section_cert`'s `of_pair_section` read every escalation as R-tan, so it called a transversal crossing a tangency. That is why each recorded pose stands one to ten zeros from the top.

`SectionError::crossing_side_undecided` now names such an escalation, and `of_pair_section` reads it R-order, for these two readings and for a cone crossing's two (`ruling_crossing_turn`, `ruling_crossing_side`), which are split the same way. The search is unchanged. `a_crossing_at_a_tubes_top_refuses_r_order` pins the pose on both sides of the top, in the zero and in the gap.

This row now holds the family. Two copies closed into it, `main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed` (GREEN) and `a-square-wall-strip-at-a-tube-circles-top-reads-tangent-at-the-fold-half` (SECTTORUS), and each keeps the seeds it recorded. The seeds from `square-wall-crossing-at-a-tubes-top-refuses-r-order`, which stays open for answering these poses, moved here: `0x0000000000003039`, `0x1d6e16a1245acf31`, `0x2a3bc317ec000517`, `0x2d854e95cb708d44`, `0x339a0ffc371059d8`, `0x55e1793adeb1c7e3`, `0x80d159b76d7315df`, `0x838f6bb8bc006541`, `0xa1ab1c0d0f7d7a02`, `0xa853a4936c699bbf`, `0xcd6fb650afffa55c`, `0xe0950175e9cd5888`, `0xf833f1903ca13458`, and `0x1`, `0x2` and `0x3039`. The latest is `0x7f632acbe7fe4b8c`.

`the-square-wall-arm-reads-a-tangent-past-the-reach-its-row-allows-at-1e-12` is not this family and stays open: its refusal is the critical-gap sweep's, which runs before the arm.

Replayed on the fix at `CAD_FUZZ_EFFORT=1`, the family's 97 recorded seeds pass at ε 1e-9 and at 1e-6. At 1e-12, 87 pass and ten fail, each on that other row's case and none on this one. At the latest seed the fold stands 1.448e-9 m inside the parallel (50 digits), so its side is in the gap at the default ε.
