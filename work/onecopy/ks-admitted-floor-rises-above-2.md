---
id: ks-admitted-floor-rises-above-2
kind: issue
title: K's admitted floor rises above 2 in the code ([verdicts], PR 6625)
status: closed
opened: 2026-11-16
priority: P1
cost: M
closed: 2026-12-24
branch: onecopy/k-floor
pr: 10343
---

Ev ratified on PR 6625 (2026-11-16, "ok sounds good!") that K's admitted floor is **strictly above 2**. At K > 2 the at-rest gate alone makes a point's piece unique, at any chain length. At K = 2 two non-meeting pieces exactly 2ε apart still tie. DESIGN `[verdicts]` now says so, but the code still admits any K > 1.

- `crates/geom-core/src/tolerance.rs:135-137`: `admissible`'s `k > 1.0` becomes `k > 2.0`. Update its doc (`:128-133`), the `Tolerance.k` doc (`:283-295`), and `eps_min`'s doc if it names K near 1.
- **Delete the low-K note** at `tolerance.rs:289-291`: "Below `K ≈ 1.272` `extrude` admits chords the dihedral lever cannot resolve … refuse at rest (`SliverDihedral`)". Ev asked for it to go, and at K > 2 that regime is no longer admitted. Check whether its tests, which sit in the files listed by `git grep -l SliverDihedral`, pin behaviour that only K < 1.272 reaches. Retire those, or move them to an admitted K.
- **Admission rows at K ≤ 2:** `tolerance.rs`'s own rows at K = 1.5 and K = 1.0001 (`:1142`, `:1204-1224`) now read "not admitted". About 90 sites in crates spell a K of 1.x. Sort the ones that go through admission (`Tolerance::init`, `ENV_K`, `admissible`) from those that build a `Band` directly at a stated K, which need not change.
- **The three K = 2 fixtures** from the PR's audit: `crates/topo/src/splitting/classify.rs:434` (the tie itself), `crates/topo/src/boolean/join.rs:7685` and `crates/topo/src/pcurves/lift_rows.rs:82`. Move each just above 2, or retire it where its point was the tie.

**Done when:** `admissible(eps, 2.0)` is false and `admissible(eps, 2.0 + δ)` is true where the headroom allows; no doc names a K below 2 as admitted; and the default K = 10 runs unchanged at all three ε.

- 2026-12-23 — P1, from P2: a design page marks this as *Not yet*, and
  the code admits runs that the ratified floor forbids, and two design
  pages carry the exception.

## Closed (2026-12-24)

The floor has one spelling, `geom_core::tolerance::K_FLOOR`, asked
through `k_clears_floor` by `admissible`, `Tolerance`'s `validate` and
`refuse_env_k` (it stood at three places in `tolerance.rs`, and nowhere
else). The rows that reached a K ≤ 2 through admission are moved above 2
or retired, the three K = 2 fixtures stand at 2.1, and no design page or
doc comment names a lower K as admitted. Rows that build a `Band` at a
stated K below 2, and claim nothing of a run, are left as they were. The
arms that only such a band reaches are
`arms-only-a-k-at-or-below-2-reached`.
