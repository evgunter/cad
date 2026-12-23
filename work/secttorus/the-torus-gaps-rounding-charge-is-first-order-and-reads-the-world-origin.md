---
id: the-torus-gaps-rounding-charge-is-first-order-and-reads-the-world-origin
kind: issue
title: The torus gap's rounding charge is a first-order estimate measured from the world origin, so a pose decides by where it sits, and G1 near-miss saddles escalate
status: closed
opened: 2026-10-28
closed: 2026-12-23
branch: sectarms/graze-row-reference
priority: P2
cost: M
refs: [each-torus-pair-decides-tangency-on-one-pose]
---


Filed by SECT's orchestrator from the confirmation passes of PR 5924's
dual review (2026-10-28).

## Measured

- **The charge is not a certified bound.** `pair_section/gap.rs`'s
  `Rounding` is charged by `running::rounding_charge` (`SHORT_CHAIN_ULPS`),
  which is a first-order estimate of the readings' rounding. It held
  against every probe both reviewers ran, but nothing proves it bounds
  the rounding.
- **It reads the world origin.** The charge's `size` is measured from the
  world origin (`gap.rs` `read`), not from the pose. So a pose translated
  far from the origin escalates at gaps 10–100× the escalation width
  where the same pose near the origin decides. R1 measured this for G1
  joints at k ≥ 30, where δ from 1e-7 to 1e-6 mostly escalates.
- **G1 near-miss saddles escalate.** These are two equal-tube bends whose
  cores pass a few ε apart, with gap ≤ 0.5ε. They are genuine
  tangencies that the previous head decided Zero, and now they escalate:
  61 poses in R2's probe. That is sound, but the shipped default loses a
  decision on a realistic pose.

## What a fix has to supply

- A rounding bound that is certified, either in the certification
  arithmetic or derived.
- That bound measured at the pose's own scale: from the pair's own centre
  or pivot, never the world origin.
- Then a fresh reading of which near-miss saddles can decide.

## It reads the torus's `u_ref` too (SECT, 2026-10-28)

Measured on `sect/torus-doors` at `CAD_TOLERANCE_EPS=1e-12`: the
straight pipe entering its bend (torus `R = 1`, `r = 1/4` about `z` at
the origin; a cylinder of radius `1/4` along `y` through `(1, 0, 0)`,
the tube-circle tangency, the pose `torus_gap.rs`
`the_tube_circle_tangency_decides_zero` decides Zero at `R = 2`)
decides Zero (`ct_critical_gap`, margin `2.8e-13`) when the torus's
`u_ref` is `+x`, the tangency at the sweep's first cell edge, and
escalates (margin `9.82e-12`, inside `[1e-12, 1e-11]`) for `u_ref` `+y`,
`(0.51, 0.86, 0)` and `(−0.86, 0.51, 0)`. The torus is the same surface
in each; only its parameter origin moves, and with it where the sweep's
cells fall about the critical point. At the default ε every `u_ref`
decides Zero. So the gap's verdict at a tight band depends on the chart
origin as well as the world origin, the frame-dependence this row's fix
has to remove. `crates/geom-brep/tests/torus_doors_ssi.rs`
`a_tube_circle_tangency_refuses_at_each_door` reads the pose with
`u_ref = +x` for that reason.

## Evidence: a square pipe at scale reads tangent far past the band (SECT, 2026-10-29)

`topo` `section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
at ε 1e-12 (`CAD_FUZZ_SEED=0x5bd605a63756e366 CAD_FUZZ_EFFORT=1`), found
on `sect/components-by-foot`, whose diff does not touch the tangency
path: "a pipe along the core's tangent", `R 46.22`, `r 34.60`,
`(e, z0, rc) = (−46.22141309604856, 3.26e-10, 34.60196814898672)`, tilt
`2.8e-20`, answers R-tan on `ct_critical_gap` where the traced
degeneracy stands `2.67e-10` from tangency, past the search's `16 ×
escalate` allowance. The pose's scale (`R + r ≈ 81` from the origin)
fits the charge being read from the world origin.

## 2026-10-31 (SECT, lane `sect-onesix`): a wrong verdict at 1e-6

**The verdict is right and the reference was wrong (2026-12-23); see the
last section.**

`geom-brep::all`
`torus_gap::no_tube_circle_pose_at_scale_reads_the_wrong_verdict`
(`crates/geom-brep/tests/torus_gap.rs`) fails at ε 1e-6 with seed
`CAD_FUZZ_SEED=0xb8c56b2ac7806cae CAD_FUZZ_EFFORT=1`. That is a wrong
verdict, not an escalation. Pose 30 is a torus pair (kind 2) at scale
39.3, about 100 m from the origin. Its oracle gap is 3.9e-6, about four
zero bands, and it reads `Tangent`. It reproduces on main `b719d39ad1`
and on SECT's `sect/torus-rows-at-1e-6`. This fits the shape this row names: a pose far from the origin whose
rounding charge, read from the origin, covers a gap of a few bands. It
has not been traced to the charge, though. Pin the seed as a
deterministic row beside the fix.

A second seed, from PR 6153's review (2026-10-31): `topo`
`boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
fails at ε 1e-12 with `CAD_FUZZ_SEED=0x37bda209ae183db3 CAD_FUZZ_EFFORT=1`.
The pose is a pipe along the core's tangent, R 81.4, and it reads
`Tangent("ct_critical_gap")`. It fails identically on the PR's
merge-base, so the PR did not cause it. It is a large pose read as a
tangency, the same shape as above. Not traced.

## Another seed (RESTCURVE's two-leg lane, 2026-11-02)

At ε 1e-12, `section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section`
failed once on the same path: `CAD_FUZZ_SEED=0x113c9b6f5c311a58
CAD_FUZZ_EFFORT=1`, "a pipe along the core's tangent", `R 71.173`,
`r 39.160`, `z0 −1.71e-10`, tilt 0: R-tan at
`Degeneracy { tangent: 1.71e-10, top: 1.71e-10 }`:
`Tangent("ct_critical_gap_straddle")`.

Moved from SECTRUNG to SECT on 2026-11-02, by `git mv`, when SECTRUNG merged back into SECT: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so SECT and the three tracks cut from it (SECTTAIL, SECTRUNG, SECTSITE) came in under one budget.

## One more seed (reported by the line-placement lane, 2026-11-09; recorded by `onecopy/main-reds-triage`)

At ε 1e-12, `CAD_FUZZ_SEED=0xa2d68d303582ae5e` fails `section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section` on the same path: a pipe along the core's tangent, `R 73.44`, `r 4.52`, reads `Tangent("ct_critical_gap_straddle")`. The lane reported that it reproduces on main and depends on the seed. Reproduce:

```
CAD_TOLERANCE_EPS=1e-12 CAD_FUZZ_SEED=0xa2d68d303582ae5e cargo nextest run -p topo --profile ci --ignore-default-filter \
  -E 'test(=boolean::section_cert::square_search::the_square_wall_arm_agrees_with_the_traced_section)'
```

## 2026-11-23: a third seed of the 1e-6 wrong verdict (ONEROUND, PR 7221's implementer)

`torus_gap::no_tube_circle_pose_at_scale_reads_the_wrong_verdict` at ε 1e-6, `CAD_FUZZ_SEED=0xee4fd632c70c5a14 CAD_FUZZ_EFFORT=1`: "pose 22 (kind 2, scale 5.4, gap 2.0398185727406032e-6) … read tangent". The lane reports it fails identically on main `0471f62dc0` and on PR 7221's head `6862af6efe`; ONEROUND's orchestrator did not re-run it. Unlike the first seed, this pose is at scale 5.4, not tens of metres out. The same row at the default ε and at 1e-12 passed on that head's draws.

## The wrong verdicts at 1e-6 are right (SECTARMS, 2026-12-23)

Worked at 50 digits, both poses are tangent. The distance between the two
cores has a maximum between two minima close together. At seed
`0xb8c56b2ac7806cae`, pose 30, it stands `2.898e-7` from a level, and at
`0xee4fd632c70c5a14`, pose 22, `7.083e-7`, each inside the 1e-6 zero band.
The test's own search for the critical values (`circle_values`, Newton's
method in `f64` over both angles) missed that maximum and reported the next
nearest value. Missing one could as easily hide a wrong transverse.

`crates/geom-brep/tests/shared/spine_gap.rs` finds the values in 32 digits
between consecutive turns of the slope, so it does not miss one, and every
verdict in `torus_gap.rs` is judged by it. The two draws, and a third of
the same kind (`0x5d7a5685124eff83`), are pinned in
`the_searchs_hard_draws_read_no_wrong_verdict`.

What this row still holds is the undecided poses, all at tight ε:

- a pipe along the core's tangent at ε 1e-12 is left undecided at true gaps
  of 164 ε to 5,464 ε (99 of the 126 poses of
  `the_recorded_pipes_along_the_tangent_read_transverse`);
- the verdict turns on `u_ref`, which
  `a_tube_circle_tangency_refuses_at_each_door` reads at four seams.

## Closed (2026-12-23, SECTARMS)

`critical_gap` holds no rounding charge: each cell asks how far the
partner must move for the surfaces to be tangent, a length that is decided
on its value as read. The pose is read from the partner's own anchor, so
the world origin does not enter it.

- The 126 pipes read transverse at ε 1e-12
  (`the_recorded_pipes_along_the_tangent_read_transverse`), and the four
  seams of `u_ref` decide alike
  (`a_tube_circle_tangency_refuses_at_each_door`).
- A pose moved `10⁶` m out reads as it does near the origin
  (`a_pose_reads_alike_a_thousand_kilometres_out`).
- The first review's 61 near-miss saddles were a probe that is not in the
  tree, and were not re-run. The family is drawn by
  `no_pose_beside_a_tangency_reads_a_side_its_gap_contradicts`, where every
  undecided pose lies in the ambiguity band.
- No proof bounds the `f64` rounding. The rows allow four ulps of the
  pose's own size at an edge of the band (`tests/shared/spine_gap.rs`,
  `rounding`), and the most seen is `0.44`.
