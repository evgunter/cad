---
id: a-whole-ball-sunk-into-the-donut-builds-its-union-across-the-faces-crossing-at-1e-6
kind: issue
title: Since PR 7414 a whole ball sunk 1e-4 into the donut builds its union across the faces' crossing at ε 1e-6 and 1e-12
status: closed
opened: 2026-12-02
priority: P1
cost: E
closed: 2026-12-13
---

Moved here from GREEN's main-red row
(`main-red-torus-near-misses-build-the-whole-balls-union-across-a-crossing-at-1e-6`,
closed by PR 8085). TANG found it on PR 7987.

## Measured

At `CAD_TOLERANCE_EPS=1e-6`, `sweep`'s
`torus_touch_off_faces::near_misses_answer_by_the_closed_form_distance`
(`crates/sweep/tests/torus_touch_off_faces.rs`, slow set) fails:

> whole ball, δ = -9.999999999999999e-5 Union A·B: built across a crossing of the faces

The row moves each touch pose by `δ ∈ {±100ε, ±1e-4}` along the touch's
normal. At ε 1e-6, `−1e-4` is `−100ε`, so the ball sinks into the
donut and the faces cross. The row asserts every op refuses there, but
the union in the order donut, ball builds. At 1e-12 the same pose is
red too: `whole ball, δ = -1e-4 Union A·B: built across a crossing of the
faces` (GREEN U27's probe run 47049820759, main `d21a7a0eb7`). There
`−1e-4` is far past `100ε`, so the build crosses faces that are well
apart from the touch. The nightly's 1e-12 shard has not reported this
row since 11-26. The default ε passes. Red in every nightly 1e-6 leg from 11-28 (46111899439) on;
green on 11-26 (45761344079).

## Cause: bisected

Bisected on hosted CI (GREEN U27, probe run 47050055676, `--first-parent`,
1e-6). `1abeb839d6` passes. `516a14f0dc` (PR 7826, tests only) fails.
Between them the only source change is `8b164f8e9c`, **PR 7414
(`lathe/full-revolve-one-band`)**. The donut is a full revolve, so its
wall became one band there.

Whether the union it now builds is the right body was not read. Either
the build is wrong, or the crossing is now decided and the row's
"refuses typed" expectation is stale.

## Held

Since PR 8085 the row is `test_utils::pinned_red::row` at 1e-6 and
1e-12 on that message.

## Owed

Read the built union against the closed form. If it is right, re-pin
the row's expectation for faces that meet, per op. If it is wrong, find
which door let the crossing through on the one-band wall. Then lift the
pin.

## Red at the default ε on main too, and the built bodies read right (2026-12-12, `embedwalk/lune-pole`)

On main `f4e31c25f8` the row is red at the default ε as well (probe run
48923613299): `whole ball, δ = -1e-4 Union A·B: built across a crossing
of the faces`. The pin covers only 1e-6 and 1e-12, so the default leg
of `sweep`'s slow set now fails on it. The sweep slow set on main
`4e91ffa08a` (run 48907766132) stopped before reaching the row, so when
it turned red at the default ε was not bisected.

What the ops build at δ = −1e-4, at the default ε (probe runs 48922378497
on PR 9028's head and 48922388121 with its pole reading switched off, which
agree to the last digit). Every op in both orders builds, passes
`validate_closed` and `validate_geometric`, and the volumes agree:

| op | volume | faces (surface / rings) |
|---|---|---|
| A ∪ B | 10.393203166548346 (pad 4.7e-12) | sphere/1, torus/0, torus/1 |
| A ∩ B | 1.0139068252315269e-8 (pad 2.1e-12) | torus/0, sphere/0 |
| A − B | 9.869604390950048 (pad 2.7e-12) | torus/0, torus/1, sphere/0 |
| B − A | 0.5235987654592307 (pad 2.5e-12) | torus/0, sphere/1 |

Donut plus ball is 10.393203176687656. Union = donut + ball − (A ∩ B)
holds to 2.4e-13, A − B = donut − (A ∩ B) to 2.4e-13 and B − A = ball −
(A ∩ B) to 1e-16, each within the pads. The sphere and the torus each
carry a ring where the faces cross. So the builds read as the right
bodies, not a crossing glued through, and the row's "refuses typed when
the faces meet" looks stale for this pose (the `Owed` above). The lens
itself was not checked against a closed form.
