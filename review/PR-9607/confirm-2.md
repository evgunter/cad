# PR 9607 — confirming read of fix pass 3

Commit `52274bd133ca60e3b91094a486c82732995a39c5` only (one commit on
`70def9a087`). Hosted run 50555466055 on it: completed, success, every job
green or skipped.

## Verdict: APPROVE

My MAJOR 1 is closed and the four NITs are answered. No MAJOR. One MINOR that
predates this PR and wants an issue, not a change here.

| # | Claim | Result |
|---|---|---|
| 1 | The poisoned fixture and its variants refuse typed at every door, no panic | **No panic anywhere** (108 variants × 4 doors). Typed refusal at every door but one case: `pair_section` *answers* a plane at ±inf along its own normal (MINOR 1, on main too) |
| 2 | The assert still catches a finite origin not re-posed exactly | **Confirmed**: origin row red ×3 ε under all seven switches; the battery under `door-no-partner` is identical to the previous head's, the same 6 rows panic |
| 3 | No axis the anchor did anchor can be skipped | **Confirmed** by reading; nothing found |
| 4 | `ADMITTED_EPS` one home, `Band::linear_at`, the 0.95K and 1.05K probes, the timings | **Confirmed**, with two NITs |

## MAJOR

None.

## MINOR

### MINOR 1 — `pair_section` answers "no section" for a plane whose origin is ±inf along its normal; predates this PR (DEMONSTRATED, sure)

Plane `z`-normal across the folded strip, frame origin `z = +inf` or `−inf`:
`pair_section(..)` then `read_whole(..)` returns `Components::Counted` with
zero components, where every other door refuses `OperandNotFinite` and
`pair_section` itself refuses `DegenerateOperand` for `z = NaN` and for every
`x`/`y` poison. Same answer with the pair at home or moved by
(300.1, −520.7, 700.3), and the same on the merge base `0f447bee6e` (probe
`rv_poisoned_z_base` there), so this commit neither causes nor changes it.

It touches this commit only through the new row's doc
(`implicit_chart_section.rs`, "a typed refusal from `pair_section`") and its
last assertion, `pair.is_err()`: both hold for the four cases the row runs
(`x`, `y` × NaN, +inf) and would fail on `z = ±inf`. Worth an issue file; not
a reason to hold this PR.

## NIT

1. **The new row covers 4 of the variants claim 1 names** (sure). It runs
   `x`/`y` × NaN/+inf. It has no `z`, no `−inf` and no two-axis case, and its
   `pair_section` check is `is_err()` with no class. My probe covers the rest
   and finds them typed (table below), so this is coverage, not behaviour. The
   row is red ×3 ε under the old all-axes assert (`partner-checks-zero-axis`).
2. **`Band::linear_at` is used at one of the four sites that build a band at a
   fixed ε with the run's K** (sure). `implicit_chart_section.rs:407` uses it.
   `m5_pr7_ssi.rs:3011` (`band_at`), `nurbs_nurbs_section.rs:493` and topo's
   far-door file line 114 still spell `Band::new(e, e * escalate / zero)`.
   Same bits today; three spellings of one door.
3. **topo's `ROWS` is still the literal seven** (sure; disclosed, and a test
   of another crate cannot reach `ADMITTED_EPS`). Two prose mentions of
   `1.4e-12` remain where they state a measurement
   (`nurbs_nurbs_section.rs:482`, topo's header line 8); those are fine as
   measurements and will read stale after `EPS_MIN`.

## What was run

Release, a scratch worktree of `52274bd133` with runtime switches
(`REVIEW_MUTANT`), never committed; the scratch diff is `probes-confirm-2.patch`.

**Claim 1.** Probe `rv_poisoned_every_door`: the folded strip moved by
(300.1, −520.7, 700.3); a plane, a unit sphere and a cylinder; the frame
origin poisoned on one axis (`x`, `y`, `z` × NaN, +inf, −inf: 9) or two axes
(3 pairs × 9: 27); four doors, panics caught. 108 partner-variants:

| door | plane (36) | sphere (36) | cylinder (36) |
|---|---|---|---|
| `ImplicitSection::of(..).all()` | `OperandNotFinite` ×36 | ×36 | ×36 |
| `ImplicitSection::read_about` | `OperandNotFinite` ×36 | ×36 | ×36 |
| `plane_nurbs_ssi` | `OperandNotFinite` ×36 | — | — |
| `pair_section` | `DegenerateOperand` ×34, **answers 0 components ×2** (`z = ±inf`) | `DegenerateOperand` ×36 | ×36 |

No panic. With the old all-axes assert switched back in, `plane_nurbs_ssi`,
`read_about` (all three partners) and `pair_section` (sphere, cylinder) panic
on all 36, so the fix is what removes them.

**Claim 2.** The origin row, ×3 ε (1e-9, 1e-12, 1e-6): red under
`door-no-partner`, each of `door-no-partner-{ssi,system,chart,boundary,pair}`
and `anchor-no-partner`. The far-pose battery (14 fixtures × 6 offsets × 2 ε,
three doors) under `door-no-partner`: 0 of 168 rows differ from the previous
head's run under the same switch; the same 6 rows panic at the assert (the
tilted datum plane, the sphere of radius 800, the cylinder of radius 600).
Inert: 0 of 168 differ, no panic.

**Claim 3.** By reading (`pose.rs`). The skip is `o == 0.0` on that axis, and
`about` subtracts exactly `self.o` (`offset()` is the same array), so a skipped
axis subtracts zero, which is exact for every finite coordinate and leaves a
non-finite one as it is. `near` is never `−0.0` (it is `lo > 0` or `hi < 0`).
An axis the anchor did anchor has `o ≠ 0` and is checked as before; in correct
code `of_net` chose the anchor over the origin and already asserted that
subtraction exact. A nested door re-poses about its own anchor and runs its
own assert. I found no finite far origin where an axis reads about zero and
something is subtracted on it. The domain centre and the seed are re-posed
without a check, as documented (they choose, they are not read).

**Claim 4.**
- `ADMITTED_EPS` (`tests/shared/tol.rs:62`) is the only literal pair in
  geom-brep's tests; `FAR_ROWS`, the strip row, the grazing row and the far
  plane × wall row read it. Grep for `1.4e-12`, `2.0e-12`, `2e-12` over the four
  far-row files: only NIT 3's hits.
- `Band::linear_at`: NIT 2.
- The arm row probes `0.95·K` and `1.05·K` with K read off the run's band, and
  the slab row stalls at `2K·ε` and halfway from ε to Kε. Switches ×3 ε:
  `certain-past-5eps`, `certain-past-9eps`, `certain-past-12eps` red on the arm
  row; `slab-certain-inside`, `slab-any-outside`, `slab-certain-refuses` red on
  the slab row; `keep-1.1eps` red on the keep row; inert green. K cannot be
  varied from the environment here, so "the run's K" is read, not run at a
  second K.
- Timings: `.config/nextest.toml` now gives the three newest rows alone at
  opt 1 (21.4 s, 6.8 s, 3.4 s) and says a release build took 4.5 s, 1.3 s,
  0.7 s; I measure 3.1 s, 1.2 s, 0.6 s in release, which agrees.

**Regression.** The seven far rows inert: 7 of 7; under `world`: the same four
red as on the previous head. geom-brep fast set, inert: 3,156 of 3,156 at 1e-9,
1e-12 and 1e-6 (the new row is in the fast set, 0.02 s).

**Not run.** topo, the slow set, clippy and fmt locally; the hosted run covers
them and is green.

## Style

Scope: this commit. Exercised Q1 (constants grep for the ε pair, band
spellings), Q3 (each edited row under a switch that should redden it), Q5 (the
new row's doc against what it asserts). Q2, Q4, Q6, Q7 in passing; Q8 not
exercised.

1. **Three spellings of "a band at ε with the run's K"** across the far-row
   files (Q1; sure). NIT 2.
2. **The new row's name says "every door" and its last door is checked only
   for `is_err()`** (Q3, Q5; sure). An `Err` of any class passes, and the one
   door where the claim is false (MINOR 1) is on an axis the row does not run.
3. **`partner`'s doc now explains the skip at more length than the code**
   (Q2; unsure it matters). Eight doc lines for one `o == 0.0 ||`; it reads
   accurately against `Anchor::of`.

## Isolation

I have not fetched or read the other reviewer's branch or reports, and read no
PR comments.
