---
id: offset-fit-at-tight-eps-refuses-every-curved-nurbs-chart
kind: issue
title: the offset fit's certified bound rises from round 6 on, from Bézier-insertion width, so tight-eps fits refuse; and no NURBS-walled body shells, so the body-level cost has no operand
status: closed
closed: 2026-12-11
pr: 8973
branch: encl/offset-fit-tight-cap
opened: 2026-09-05
priority: P0
cost: H
---

**Owner: the offset fit's — PROPS / S-CERT
(`crates/geom-brep/src/offset_fit.rs`, `crates/geom-brep/src/offset_meters.rs`).**
Filed from SEAT-9 (PR 1995), which made the fit target the run's
ε_precision and so turned two latent facts into consumer-visible ones.

## 1. At a tight ε the fit refuses every genuinely curved chart

Measured on `geom-brep`'s own `bowed()` fixture (a gently bowed
polynomial patch over `[0,1]²`), `fit_offset_at` at `d = ±0.05`:

| target | outcome | rounds | cells | achieved `hull_sup` | wall |
|---|---|---|---|---|---|
| 1e-6 | reaches | 0 | 1 | 4.39e-7 | 12 ms |
| 1e-9 (`DEFAULT_EPS`) | reaches | 3 | 64 | 9.26e-10 | 170 ms |
| 1e-12 | **`BudgetExhausted`** (round budget 6, per-direction cap 48) | — | — | 3.27e-10 | 1.88 s |
| 1e-15 | `BudgetExhausted`, identically | — | — | 3.27e-10 | 1.87 s |

And on `sweep`'s twisted-loft saddle wall, through the kernel door
(`CAD_TOLERANCE_EPS=1e-12 cargo test -p sweep --test all
offd_r1_probes::the_fitted`): `RefinementStalled` on a 20×18 grid after
5 rounds, achieved 2.52e-9.

**The consequence, stated as a kernel property**: on a run at
ε = 1e-12, `topo::replace_face_offset` — and therefore `topo::shell` —
refuses on any face whose chart is a genuinely curved NURBS. The
refusal is typed and loud and is D4's blessed ε-tightening behaviour
rather than a defect; what is unowned is whether the engine's round
budget (6) and per-direction sample cap (48) are the right numbers at
the tight end of the ε range CI gates. No production caller reaches the
NURBS lane today — every in-tree shell fixture offsets analytic
charts — so nothing is broken; the row is here so the budget question
has a home when one does.

`crates/sweep/tests/offd_r1_probes.rs`'s
`the_fitted_obstruction_holds_on_a_curved_fit` pins the structural
arm. The fit's measured reach on that wall (1e-13) lies below ε's floor
`geom_core::tolerance::EPS_MIN` (≈ 2.2e-13 m, D4 ¶4), so no admissible ε
reaches its `Fit` arm, and the arm and `CURVED_FIT_REACH` are gone.

## 2. The mint's production cost at the default ε is unmeasured on a body

The table above is the FIT's cost in isolation. At ε = 1e-9 the same
fixture mints a fit of 121 control points in 167 ms where 1e-6 gave 16
in 12 ms — an order of magnitude in both, per face — and **no fixture in
the tree shells a NURBS-walled body**, so the cost of a real
`shell` over a spline-walled operand at the default ε has never been
taken. That is a measurement the offset fit's owner is better placed to
design than SEAT was: it wants a body, not a patch, and it wants the
tier-3 re-derivation counted beside the mint (tier 3 re-certifies every
`Approx` face on every validation call, at the same ε).

## Re-homed (2026-09-06)

Moved from `work/issues/` to `work/props/` in the tracker-wide cut of 2026-09-06 (Ev's direction, in-chat), which read every open `work/issues/` file and every open code-quality row against every live program's `paths` and opened four programs for the ground none covered. Id, body and header are unchanged except as noted; the directory is the claim (`work/README.md`). The body names PROPS as the owner (`offset_fit.rs`, `offset_meters.rs` are its glob).

## Measured on main (2026-09-25)

The lane that took this row measured before touching any number; the
PR carries the traces. What the measurement changed about the row:

**§1's table, re-taken** (`bowed()`, `d = ±0.05`, identical at both
signs; release build, single run each, on a 4-core container shared with
two other lanes):

| target | outcome | rounds | cells | achieved `hull_sup` | wall |
|---|---|---|---|---|---|
| 1e-6 | reaches | 0 | 1 | 4.39e-7 | 4 ms |
| 1e-9 | reaches | 3 | 64 | 9.26e-10 | 45 ms |
| 1e-12 | `BudgetExhausted`, 27×27 | 6 | — | 1.78e-10 | 0.50 s |
| 1e-15 | `BudgetExhausted`, identically | 6 | — | 1.78e-10 | 0.49 s |

**The identical row at 1e-12 and 1e-15 is not evidence of a floor.**
The loop's path does not read the target until it exits, so any two
targets below every round's bound run the same rounds and report the
same last bound. There IS a floor, found by tracing the rounds instead:
the certified bound falls to 6.88e-11 at round 5 and then RISES
(1.78e-10, then 2.49e-9 with the budget raised) while the sampled
residual keeps falling to 6.1e-12. The rise is enclosure width born in
the Bézier decomposition's lerp-form knot insertion
(`crates/geom-core/src/spline/compose.rs`, `insert_once_ring`), which
accumulates at the patch's high-parameter corner. No budget crosses it.
It is removable by the convex form of the same combination, and that
evidence (an A/B on this fixture and on the saddle wall) is filed on
the site's existing row,
`work/props/f64-refinement-inside-an-enclosure-has-five-more-sites.md`,
rather than here.

**With the convex form, the budget question is real and measured:**
1e-12 on `bowed()` needs 9 rounds and 49 samples per direction (shipped
6 and 48), mints in 4.3 s and re-certifies in 1.2 s per validation call
per face (2,116 cells, 2,401 control points). These and the saddle
timings below are release builds, best of 3, on a 4-core container
shared with two other lanes.

**Two claims in §1 no longer hold as written.**

- "Refuses every curved NURBS chart at 1e-12" depends on `d`. The
  saddle wall at the sweep pin's `d = 5e-10` certifies at 1e-12 in one
  round and at 1e-13 in two. `CURVED_FIT_REACH` in
  `crates/sweep/tests/offd_r1_probes.rs` was re-baselined from 1e-11
  to 1e-13 on that measurement; every CI ε row now lands on that
  row's structural arm.
- It is not only the tight end. The saddle wall at a realistic
  `d = ±0.05` refuses at the DEFAULT ε 1e-9 (`BudgetExhausted`,
  4.14e-9). With today's arithmetic the bound bottoms out at 1.15e-9
  and then rises, so no budget reaches 1e-9 there; with the convex
  form it certifies at round 9 on a 49×26 grid (one past the cap),
  minting in 2.1 s and re-certifying in 0.54 s per face.

**§2 has no operand yet.** `topo::shell` refuses every lofted body
before any wall's fit runs: a cap's offset moves its corners, and
re-anchoring the spline wall-to-wall seam that ends there is outside
the face-replacement door's lanes. Filed on SHELL as
`shell-refuses-every-lofted-body-at-a-wall-seam-carrier`; the
public-API body and both of its boundaries are pinned in
`crates/sweep/tests/encl_curved_loft_shell.rs`.

## 2026-10-11 — the round budget is retired, and the cap is a total (SHELL, PR 4672)

`OFFSET_FIT_BUDGET` and `BudgetExhausted` are gone: a loop whose bound still falls refines until it certifies, stalls, or meets `OFFSET_FIT_SAMPLE_CAP`. That cap is now `us.len() · vs.len() ≤ 48² = 2304`.
- The saddle wall's `d = ±0.05` case above certifies at the default ε on 49×26, round 9.
- `bowed()` at 1e-12 needed 49×49 = 2401 samples on the schedule measured above, which is still over the total cap. It is not re-measured on this branch.

## Un-parked (band-rule triage, 2026-10-25)

This row parked on `f64-refinement-inside-an-enclosure-has-five-more-sites` for its site 5 alone, the lerp form of `insert_once_ring`. PR 3524 closed that site (`work/encl/log.md`, 2026-09-30, which re-measured this row's figures against the fix). The site still open on that row, `crates/mesh/src/chords.rs`'s chord bound, does not touch the offset fit. What is left here is §1's limits question (`bowed()` at 1e-12 wants 2401 samples against the 2304 total cap) and §2's missing operand, and neither waits on that row.

## Measured on main (2026-12-11)

Release build of `04d6807259`, through a probe crate outside the
workspace over `fit_offset` and `certify_offset` at the run's ε
(`CAD_TOLERANCE_EPS`). The cap and the work budget were read from the
environment in a local, uncommitted copy of `refine_rounds_at` to try
other values, with a per-round trace beside them. One run per row on a
4-core container (the 1e-12 `bowed()` mint read 2.4–3.7 s over three
runs, so read timings to about ±50%); re-certification is the best of
three `certify_offset` calls on the minted fit. "Samples" is every grid
the rounds fitted, summed, the quantity `OFFSET_FIT_WORK` budgets.

**At the shipped limits** (`OFFSET_FIT_SAMPLE_CAP = 2304`,
`OFFSET_FIT_WORK = 16_384`), `d = 0.05` (`bowed()` reads the same at
`−0.05` to four figures; the saddle is even in `d`, and linear in `|d|`):

| fixture | ε | outcome | rounds | final grid | samples | bound | mint | re-cert |
|---|---|---|---|---|---|---|---|---|
| `bowed()` | 1e-9 | certifies | 3 | 11 × 11 | 214 | 9.250e-10 | 0.05 s | 0.04 s |
| `bowed()` | 1e-12 | `WallReached { SampleCap }` | 8 | 45 × 45 | 4,638 | 2.071e-12 | 1.6 s | — |
| saddle wall | 1e-9 | certifies | 9 | 49 × 26 | 3,967 | 3.844e-10 | 1.2 s | 0.43 s |
| saddle wall | 1e-12 | `WallReached { SampleCap }` | 10 | 62 × 35 | 6,137 | 1.393e-10 | 2.1 s | — |

**With the limits lifted**, at 1e-12:

| fixture | cap | outcome | rounds | final grid | samples | bound | mint | re-cert |
|---|---|---|---|---|---|---|---|---|
| `bowed()` | ≥ 49² = 2401 | certifies | 9 | 49 × 49 (2,116 cells) | 7,039 | 7.851e-13 | 2.4 s | 0.87 s |
| saddle wall | 56² = 3136 | `SampleCap`, as at 2304 | 10 | 62 × 35 | 6,137 | 1.393e-10 | 2.1 s | — |
| saddle wall | 64² = 4096 | `SampleCap` | 11 | 83 × 43 | 9,706 | 6.797e-11 | 4.0 s | — |
| saddle wall | 96² = 9216 | `SampleCap` | 13 | 114 × 63 | 21,543 | 8.899e-12 | 8.2 s | — |
| saddle wall | unbounded | certifies | 16 | 218 × 112 (23,435 cells) | 78,959 | 5.600e-13 | 31.4 s | 9.6 s |

**No floor.** On both fixtures the certified bound falls every round
through 1e-12 and below, and stays about twice the sampled residual
(`bowed()` 7.85e-13 against 3.83e-13; the saddle 5.60e-13 against
2.90e-13), so the convex-form insertion holds and the tight end is a
question of cost alone. The saddle falls by 249× for 11.3× the
samples between 62 × 35 and 218 × 112, about `N^-2.3`: the bicubic
rate, with nothing to cross but samples.

**The decision: the cap and the budget stay.** What was weighed:

- *What a raise admits.* `bowed()` misses the cap by one round: its
  schedule jumps from 45 × 45 (2,025 samples) to 49 × 49 (2,401), and
  any cap of 2401 or more certifies it. The saddle wall —
  the fixture with a realistic thickness on a nonplanar loft wall —
  needs 24,416 samples on its last grid and 78,959 over its rounds,
  10.6× the cap and 4.8× the budget. Neither 56² nor 64² nor 96²
  reaches it; they move the refusal on by none, one and three rounds.
- *What it costs.* Both the mint and the re-certification scale with
  the samples: re-certification is about 0.35–0.4 ms a sample (0.43 s at
  1,274, 0.87 s at 2,401, 9.6 s at 24,416), and it is paid by every
  face on every validation call. At the shipped cap a face that
  certifies already costs up to about 0.9 s a validation, twenty times
  `bowed()`'s 1e-9 figure. Certifying the saddle at 1e-12 would cost
  31 s to mint and 9.6 s to re-certify per wall, four walls on the
  curved loft: not a cost to defend.
- *What a raise charges the faces it does not admit.* The loop cannot
  predict a refusal, so a face that will not reach ε refines to the
  cap and pays it in full before it refuses: the saddle's refusal
  costs 2.1 s at 2304, 4.0 s at 64², 8.2 s at 96².
- *Why not 49² alone.* It is the one raise every measured cost says is
  cheap (4% on the cap), and it admits exactly one fixture, a gently
  bowed unit patch, whose schedule happens to step from just under the
  cap to just over it. A constant set to one fixture's next grid says
  nothing about the next fixture's, and the evidence for any other
  cap between 2401 and the saddle's 24,416 is the same one fixture.

So the tight end of the gated range refuses on the saddle wall at any
cap that costs seconds, and on `bowed()` by one round; both refusals
are `WallReached { SampleCap }`, typed and loud, naming a face split
as the caller's lever (a split piece needs fewer samples at the same
rate), and both report the bound they reached. The work budget is not
reached at 1e-12 on either fixture under the shipped cap (7,039 and
6,137 of 16,384), so it stays on its own measurement.

**§2 is split** onto its own row,
`a-spline-walled-shells-cost-at-the-default-eps-is-unmeasured`, parked
on ISOTAIL's `a-moved-lofts-top-rim-refuses-its-at-rest-certificate`
with what the curved loft's shell measures today.

## Closed

2026-12-11, PR 8973. §1 is answered by measurement, and no code changed. The certified bound falls at the bicubic rate through 1e-12 on both fixtures, with no floor. `OFFSET_FIT_SAMPLE_CAP = 48²` and `OFFSET_FIT_WORK = 16_384` stay, because a cap that admits the saddle wall at 1e-12 costs 31 s to mint and 9.6 s per validation call per face. Every raise also charges each face it does not admit the larger cap in full before that face refuses. `bowed()`'s one-round miss is not evidence for any particular larger cap. No pin moved. §2 is re-homed to `a-spline-walled-shells-cost-at-the-default-eps-is-unmeasured`, parked on ISOTAIL's `a-moved-lofts-top-rim-refuses-its-at-rest-certificate`.
