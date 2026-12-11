# One image function: witness measurements

Measured 2026-12-11 for SSIEDGE, before deciding who finishes the unit.

- **PR 7537** (`sectarms/one-image-function`) at head `42676799572cdd78b9513ba506738b2bf0bb0d21`
  (merge base with main `fee3fe683b`, 2026-12-10; the branch conflicts with
  current main and was measured as it stands, not merged).
- **main** at `67a0064506` (`origin/main` when measured).

Local runs, one container (4 cores). Lily wall 8 is a scratch example (not
committed) calling `booleans::try_union(lily_stem, lily_leaf_a)` on the
`plant` pieces, `ci-tour` profile; the sweep rows are `cargo nextest run -p
sweep --test all`. ε by `CAD_TOLERANCE_EPS`.

## Lily wall 8 (`demos/tour/src/lily.rs`, stem ∪ long leaf)

| ε | main | PR 7537 |
|---|---|---|
| 1e-6 | `DescriptionUncertified { edge: Minted, PlaneNurbs(TubeStraddles { verdict: Zero(margin 0.0), boxes: 28 }) }` (13 s) | `EdgeInFace { edge 8v3, face 9v1, gap: SplineFace }` |
| 1e-9 | `EdgeInFace { edge 8v3, face 9v1, gap: SplineFace }` (91 s) | `EdgeInFace { edge 8v3, face 9v1, gap: SplineFace }` |
| 1e-12 | `DescriptionUncertified { edge: Minted, Escalated { PlaneNurbsHullValue, margin 4.96e-12, band (1e-12, 1e-11), ssi_hull_value_chart } }` (69 s) | `EdgeInFace { edge 8v3, face 9v1, gap: SplineFace }` (243 s) |

On PR 7537 every row passes the join and reaches the 1e-9 stop (the slit
pass's unread rider, `work/splice/an-unread-rider-related-only-by-its-own-vertices-refuses.md`).
The 1e-12 times are each run alone; 7537's run does more (it gets past the
join), so the two are not one cost. The 1e-6 and 1e-9 times on 7537 were
taken under load and are not reported.

## `encl_curved_loft_shell` tilted cap

| ε | main: `a_tilted_caps_marched_rim_refuses_at_its_certificate` | PR 7537: `a_tilted_caps_marched_rim_certifies_and_the_cap_moves` |
|---|---|---|
| 1e-6 | pass (rim refuses, `ImageMiss` in micrometres) | pass (rim certifies; cap moves, four corners on it) |
| 1e-9 | pass (refuses) | pass (moves) |
| 1e-12 | pass (refuses) | pass (moves) |

## `m8_4_intersection_iso` at ε 1e-12

| | main | PR 7537 |
|---|---|---|
| tests | 9 run, 9 pass | 9 run, 9 pass (same nine names); also at 1e-6 and 1e-9 |

PR 7537 changes only two doc comments in that file; no assertion differs.
