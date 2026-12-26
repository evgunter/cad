---
id: a-sub-floor-or-malformed-env-eps-falls-back-silently-outside-geom-core
kind: issue
title: A malformed or sub-floor CAD_TOLERANCE_EPS falls back to the default silently in every test binary but geom-core's, so an eps row can run at 1e-9 and report green
status: closed
opened: 2026-10-13
closed: 2026-12-26
priority: P1
cost: M
branch: ssi/no-tolerance-fallback
---

(Filed by the ENCL lane on PR 4925, the ε floor, from that PR's review.)

## What

`crates/geom-core/src/tolerance.rs`, `resolve_from_env`: a `CAD_TOLERANCE_EPS` that does not parse, is not finite and positive, or (since PR 4925) lies below `EPS_MIN` ≈ 2.2e-13 m is recorded in `Tolerance::env_init_errors` and printed by `ToleranceReport`. The run then decides at the compiled default, 1e-9. The module's "Initialization protocol" docs say loudness is restored structurally: a regular `#[test]` in geom-core asserts the recorded slice is empty.

That test exists only in geom-core's binaries. Any other test binary run with a sub-floor or typo'd ε runs its whole suite at 1e-9 and reports green. Examples:
- `CAD_TOLERANCE_EPS=1e-14 cargo nextest run -p sweep`. That is the run `sweep/tests/offd_r1_probes.rs` used to document; PR 4925 retired the documentation.
- A nightly row whose value is mistyped.

`Tol::witness()` is infallible by design (D9), so the guard has to be per binary or per harness. Every eps-sensitive suite's binary could carry the empty-slice assertion. A nextest setup script or the `ci.yml`/`nightly.yml` eps steps could fail on a reported fallback.

## Where

- `crates/geom-core/src/tolerance.rs`: `resolve_from_env`, `Tolerance::env_init_errors`, and the "Initialization protocol" docs that make the claim.
- `.github/workflows/ci.yml` (the "test (eps 1e-6, 1e-12 …)" step) and `.github/workflows/nightly.yml` (the eps matrix): both set the variable and read only nextest's verdict.

## A committed row that falls back (2026-12-22, from `embedwalk/rk-probe-margin`)

The floor rises as K nears 1 (`eps_min`: 1.8e-11 m at K = 1.1, 5.9e-12 m
at 1.3), so `sweep`'s `review_blend_k_rk_probes`, whose children run at
K from 1.1 to 1.3, decides at 1e-9 in the 1e-12 row. On `embedgate/gate`
its refusals there state 1e-9's distances digit for digit (runs
51150749766 at 1e-12, 51150689661 at the default).

## 2026-12-26: the fallback goes (Ev, in chat: "yikes, can you fix this?")

Met again: an SSI lane's timings "at 1e-12" were all taken at 1e-9. P1,
since a run at a tolerance that nobody asked for is a silent wrong
answer, and it has now cost three lanes their measurements.

A guard in each test binary would leave the programs as they are. The
rule is `docs/DESIGN.md` `[failure]`: an input never panics and gets a
typed error. So the fallback itself goes:

- a program gets its `Tol` by a door that answers typed, and commits
  nothing, where the environment holds a value that the kernel refuses;
- the infallible `Tol::witness` is for tests alone, and stops the test
  there, naming the least ε;
- no recorded-and-ignored refusal is left to read.

An unset variable still means the default, and a document's own ε still
comes before an environment that nobody has read.

## Closed (2026-12-26)

The fallback is gone. `Tol::try_witness` is a program's door: it answers a
`ToleranceEnvError` and commits nothing where the environment holds a
refused ε or K. `Tol::witness` is compiled for tests alone and panics with
that error's text. `Tolerance::env_init_errors` and the report's list of
rejected values are gone with it.

**The committed row that fell back was wider than recorded.** K's floor is
2 now, so the children of `review_blend_k_rk_probes` run at K = 2.001, 2.1
and 3. The least ε at K = 3 is 6.2e-12 m, above the least-ε row's
1.37e-12, so in that row all of them ran at 1e-9, the K = 3 ones among
them, which the suite's header had said were read at the row's ε.
`fillet_h6_cap_rim`'s children at K = 2.1 and 3 did the same. Each child
now runs at the run's ε or at the least its own K admits, whichever is
larger (`common::k_rows::eps_at_k`), and prints the ε it ran at, which
the row checks.
