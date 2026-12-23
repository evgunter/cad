---
id: main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed
kind: issue
title: main red at a seed: topo's square_search::the_square_wall_arm_agrees_with_the_traced_section reports two mismatches at CAD_FUZZ_SEED=0x76580296e6dc2407
status: closed
opened: 2026-11-23
closed: 2026-12-23
pr: 9872
branch: sectarms/graze-row-reference
---


Found by BOXFINISH's `boxfinish/signed-radius` in its slow-set
differential; `crates/topo` is not in that branch's diff, and the row
fails the same way on its merge base (main `e1830a1cc5`) at the same
seed.

`cargo nextest run -p topo --ignore-default-filter` draws a fresh seed
per run, so the row is green on most runs. With
`CAD_FUZZ_SEED=0x76580296e6dc2407 CAD_FUZZ_EFFORT=1`,
`boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
reports 2 mismatches, both "a strip crossing at a tube circle's top":

- `R 0.06333508206690769, r 0.02333724935397388, (e, z0, rc) (-0.06017019732448682, -0.01283021472348554, 0.01097334469516636), tilt 0`:
  `R-tan at Degeneracy { tangent: 0.000466310064678014, top: 9.860187388799346e-10 }: Tangent("section_torus_square_wall_fold_half")`
- `R 21.679732433253566, r 10.335857007836012, (e, z0, rc) (20.19537924422026, -10.240324329704167, 1.4874242466198964), tilt 0.00000000000000002820639650964764`:
  `R-tan at Degeneracy { tangent: 1.3918915684880542, top: 2.3693333961460894e-9 }: Tangent("section_torus_square_wall_fold_half")`

Not diagnosed: whether the search's oracle or the arm is wrong at a
crossing within a few ε of the tube circle's top.

**The test that says it is closed.** The row is green at that seed.

## 2026-11-29 — another seed, red on main (TANG's `tang/tangent-witness-limb2` PR #7880)

`CAD_FUZZ_SEED=0xcc37c3fb2877d549 CAD_FUZZ_EFFORT=1`: four mismatches, each
"a strip crossing at a tube circle's top" reading
`Tangent("section_torus_square_wall_fold_half")`. Replayed red on
`origin/main` as of 2026-11-29.

Another seed red on clean `origin/main` (2026-11-30, TANG PR 7880's CI): `CAD_FUZZ_SEED=0x6ff37447c324c974`, one mismatch, a strip crossing at a tube circle's top (R 0.3916, r 0.2875, tilt 0).

Another seed red on main (2026-12-06, HELDRECORDS PR 8490's slow-set probe): `CAD_FUZZ_SEED=0xeb384c7bccc43290`, two mismatches, a strip crossing at a tube circle's top (R 64.63, r 17.26; R 30.77, r 10.55), each `Tangent("section_torus_square_wall_fold_half")`. Replayed red on the merge base `e5ba8f997d` with that seed.

And `CAD_FUZZ_SEED=0x088376cc453692c7` (2026-12-06, PR 8490's second slow-set probe): two mismatches, replayed red on main `4840536970`.

And `CAD_FUZZ_SEED=0x3706f97ca86e0629` at ε 1e-12 (2026-12-08, HELDRECORDS PR 8724's probe, run 47958497622): one mismatch, a strip crossing at a tube circle's top (R 13.90, r 1.50, tilt 0), `Tangent("section_torus_square_wall_fold_half")` at `top` 1.41e-12; replayed red on the merge base `68635fc5a` and on the PR's head alike.

And `CAD_FUZZ_SEED=0x8fa59832a8dc709e` at ε 1e-12 (2026-12-08, the same PR's third probe, run 47981918879): one mismatch, a strip crossing at a tube circle's top (R 2.09, r 1.42, tilt 0); replayed red on the merge base `68635fc5a` and on the PR's head alike.

Two more seeds red on main `9007f10902` (2026-12-10, EMBEDCONE PR 8930's off-ε probes, hosted `probe.yml` on main's tree), each "a strip crossing at a tube circle's top":
- `CAD_FUZZ_SEED=0xaa756c8b4e20b212` at the default ε, one mismatch (run 48719476136);
- `CAD_FUZZ_SEED=0xb9a4b26bb70552d4` at ε 1e-6, two mismatches (run 48719327298).

The row also failed on 4 of 6 hosted probes of PR 8930's head and its mutants, each with a different seed. None of them touch `section_cert`.

## Another seed (2026-12-10, EMBEDCORNER `embedcorner/coincident-tie-to-gate`)

`CAD_FUZZ_SEED=0x3ad1cfa02915fbcd CAD_FUZZ_EFFORT=1` reports one
mismatch. It was drawn by a hosted probe of the branch, and it replays
red at the default ε on the branch and on its merge base, main
`8782f8fe8f`, alike. The branch does not touch the section certificate.

## 2026-12-08 — another seed (`heldrecords/census-log`, PR 8751's gate)

On this PR's gate (the PR edits `crates/topo/src/boolean/mod.rs`;
nothing in `section_cert`), at `CAD_FUZZ_EFFORT=1`: seeds
`0xd941cd11ef9eae20` (one mismatch), `0xc4952a5d04486d58`,
`0x44c53677ecc6ce62`, `0x62e1f6aa9ba5c8de`, `0xcdb1c05b14d42ffc` and `0x8a3d5dfe0ac0bee1`. Red as well on that
PR's merge base `68635fc5a` in a hosted `probe.yml` run (topo, default
ε, slow set on), and the review replayed `0xd941cd11ef9eae20` red on
that base.

And `CAD_FUZZ_SEED=0x16de85c40284a99f` at ε 1e-12 (2026-12-15, HELDRECORDS PR 9314's probe, run 49407369903): three mismatches; replayed red on its merge base `37b0bbf87f` and on the PR's head alike.

## Another seed (2026-12-15, PR 9303's slow set)

`CAD_FUZZ_SEED=0xbfbd2dbdc446311c CAD_FUZZ_EFFORT=1` gives one mismatch,
"a strip crossing at a tube circle's top", read `R-tan` at
`Tangent("section_torus_square_wall_fold_half")` (R 0.3124, r 0.0811,
tilt 0). PR 9303's head reports it, and main `b88f36e7e5` built the same
way reports it identically. PR 9303 touches `section_cert.rs` only to add
a match arm for `CarryRefusal::SideRow`, which is why the slow set ran
the row at all. Same shape as
`the-square-wall-fuzzer-finds-a-strip-crossing-at-a-tubes-top-read-tangent`.

Seed `0x3109468b72109f20` (PR 9303 at `eebe108b19`) fails the same way:
one mismatch, "a strip crossing at a tube circle's top", read `R-tan`
`section_torus_square_wall_fold_half`, R 0.1018, r 0.0942. Main
`b88f36e7e5` built locally reports it identically.

Seed `0x0b9be76382298aa0` (PR 9303's hosted slow set at `48f3705268`) gives three mismatches. Main `b88f36e7e5` reports them line-identically, with the same tally from the search (PR 9303's delta re-review).

And `CAD_FUZZ_SEED=0x4941bd15b5bb3ba2` (2026-12-14, `heldrecords/one-foot-parity`'s hosted probe of topo at 1e-12, slow set on), red at the head only. The branch does not touch `section_cert`.

Another seed, 2026-12-15 (ONEROUND, from PR 9008's slow set, run 49480719744): `CAD_FUZZ_SEED=0x0cc5819b3cfd2479` at `EFFORT=1` gives 3 mismatches on PR 9008's head `3e7b5fa5d1` and the same 3 on main `91c0e25b8c` (the apex-gap lane's clean worktree).

Two more seeds from PR 9303's hosted slow set (2026-12-15), one mismatch each: `CAD_FUZZ_SEED=0x2f6ade185e2dee62` (PR 9303 at `cb784519a3`) and `CAD_FUZZ_SEED=0x5b399a4c672c6527` (PR 9303 at `9800b0810b`). Neither has been re-run on main.

## 2026-12-15 — another seed on main `b19fa7ac8b`

HELDRECORDS' `heldrecords/bridge-touch-end` ran its merge base locally (default profile, dev build) and hit one mismatch at `CAD_FUZZ_SEED=0xf91815bd54db9adc CAD_FUZZ_EFFORT=1`: "a strip crossing at a tube circle's top", R 0.2543131041088019, r 0.07918989965409631, tilt 0, R-tan at `Degeneracy`. The branch's own run used another seed and passed.

Another seed red on main (2026-12-12, ONEROUND PR 9031's slow set, run 48920018932): `CAD_FUZZ_SEED=0x293b127ea9deabc7`, one mismatch, a strip crossing at a tube circle's top (R 0.2413, r 0.0944, tilt 0), `Tangent("section_torus_square_wall_fold_half")`. Replayed red on `origin/main` `f4e31c25f8` and on PR 9006's head with that seed.

And `CAD_FUZZ_SEED=0xe4ca0d63dceee613` (2026-12-12, PR 9031's second slow set, run 48922818001): one mismatch, a strip crossing at a tube circle's top (R 27.88, r 6.071, tilt 0), `Tangent("section_torus_square_wall_fold_half")`. Replayed red on `origin/main` `f4e31c25f8`.

Two more seeds, 2026-12-18 (ONEROUND, PR 9031 at `d54f9ad9a9`): `CAD_FUZZ_SEED=0x093f7c988ee751b3 CAD_FUZZ_EFFORT=1` (the hosted slow set, run 50363150550) gives 1 mismatch, and `CAD_FUZZ_SEED=0x6fc8b8c8b6deab1e CAD_FUZZ_EFFORT=1` (a local slow-job run) gives 2. Each replays red on clean main `71ff35a37c` with the same count. And `CAD_FUZZ_SEED=0xc4bb7bc77bb290d1 CAD_FUZZ_EFFORT=1` (PR 9031 at `70823886a1`, a local slow-job run): 1 mismatch, red on clean main `8beac7043f` with the same count. And `CAD_FUZZ_SEED=0x396016c1d78389ad CAD_FUZZ_EFFORT=1` (PR 9031's hosted slow set at `a56458d7f2`, run 50387660173): 3 mismatches, red on clean main `8beac7043f` with the same count. And `CAD_FUZZ_SEED=0x767bcdd1799112b2 CAD_FUZZ_EFFORT=1` (PR 9031's hosted slow set at `106b1caa67`, run 50392117656): 4 mismatches, red on clean main `8beac7043f` and on `59a5012296` with the same count.

## 2026-12-20 — another seed (SECTCONE PR 9603's slow set)

`CAD_FUZZ_SEED=0x2fd268734349318a CAD_FUZZ_EFFORT=1` gives one mismatch, "a strip crossing at a tube circle's top", R 0.69726204137724, r 0.2629759376527413, tilt 0, read `R-tan` at `Degeneracy` (`Tangent("section_torus_square_wall_fold_half")`). PR 9603's head reports it (CI run 50653915259), and main `12dd46912b` reports it identically with the seed pinned (hosted probe run 50659590374). PR 9603 touches `section_cert.rs` only in a comment, which is why the slow set ran the row.

## 2026-12-21 — two more seeds red on main (SECTCONE PR 9603's fix pass)

PR 9603's slow set drew `CAD_FUZZ_SEED=0x15496010e9e6ac17` (CI run 50699572416: R 74.81, r 62.64) and `0x20e2695cd63e8c68` (CI run 50704432542: R 4.786, r 4.461), one mismatch each, a strip crossing at a tube circle's top, `Tangent("section_torus_square_wall_fold_half")`. Each replays identically on main `770cfd773d` with the seed pinned (hosted probe runs 50703323281 and 50710205834). The PR does not touch `section_cert`.

## 2026-12-21 — another seed red on main (SECTCONE PR 9603's second fix pass)

PR 9603's slow set drew `CAD_FUZZ_SEED=0x99f909ef73689c02` (CI run 50728748111 on `15e176eb27`): three mismatches, each a strip crossing at a tube circle's top read `R-tan` at `Degeneracy` (`Tangent("section_torus_square_wall_fold_half")`; R 0.0988, 0.0349 and 0.355). Main `d51faef84e` gives the identical three with the seed pinned (hosted probe run 50731492824). The PR does not touch the torus arm.

## 2026-12-21 — another seed (COINCIDE PR 9730's slow set)

PR 9730's slow set drew `CAD_FUZZ_SEED=0x341bd62af119a3d1 CAD_FUZZ_EFFORT=1` (CI run 50773451762 on `939586d62a`): one mismatch, a strip crossing at a tube circle's top read `R-tan` at `Degeneracy { tangent: 0.0538, top: 3.92e-10 }` (`Tangent("section_torus_square_wall_fold_half")`; R 50.91, r 28.20, tilt 0). The PR adds one read beside topo's face-pair verdict and does not reach the square arm; the change filter selected the row for the topo diff.

And `CAD_FUZZ_SEED=0x6381b32d48a339c9 CAD_FUZZ_EFFORT=1` (2026-12-21, the same PR's slow set, CI run 50777262882 on `561076c6de`): two mismatches, each a strip crossing at a tube circle's top read `R-tan` at `Degeneracy` (`Tangent("section_torus_square_wall_fold_half")`): R 0.5715, r 0.4294, tilt 0 (`tangent: 0.00317, top: 1.42e-9`), and R 0.2231, r 0.01227, tilt 1.5e-15 (`tangent: 0.00181, top: 6.81e-9`).

And `CAD_FUZZ_SEED=0xad6d5e272826cb10 CAD_FUZZ_EFFORT=1` (2026-12-21, the same PR's slow set, CI run 50802341624 on `8b7603fe14`): one mismatch, a strip crossing at a tube circle's top read `R-tan` at `Degeneracy { tangent: 0.00223, top: 7.81e-10 }` (`Tangent("section_torus_square_wall_fold_half")`; R 0.3634, r 0.2658, tilt 0).

## Closed as a copy (2026-12-23)

The same red as `work/germ/the-square-wall-fuzzer-finds-a-strip-crossing-at-a-tubes-top-read-tangent.md`, which holds the cause and the fix: an undecided side at the tube circle's top was read as a tangency. The seeds above were replayed on the fix. All pass at ε 1e-9 and 1e-6; at 1e-12 none shows this red, and those that still fail do so on `work/germ/the-square-wall-arm-reads-a-tangent-past-the-reach-its-row-allows-at-1e-12.md`.
