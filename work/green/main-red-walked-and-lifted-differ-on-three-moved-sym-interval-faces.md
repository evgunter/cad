---
id: main-red-walked-and-lifted-differ-on-three-moved-sym-interval-faces
kind: issue
title: main red: walked and lifted parameter boxes differ bitwise on three faces of moved Sym<Interval> door bodies
status: closed
opened: 2026-12-01
priority: P1
cost: E
closed: 2026-12-03
pr: 8085
---


Found by GERM U4c (PR 7818) running sweep's slow set. Reproduced on
`origin/main` at `be9133f7cf` (and at `07c226b21d`).

`sweep::all volume_premises_door_bodies::walked_and_lifted_agree_bitwise_on_door_built_bodies_and_moved_copies`
fails at `crates/sweep/tests/volume_premises_door_bodies.rs:216`,
`walked and lifted differ where both read`, `3` against `0`. Every
`Interval` body, as built and moved, and every `Sym<Interval>` body as
built, is bit-equal. Three faces of the moved `Sym<Interval>` copies
differ, each walked box wider than its lifted one:

- ruled cylinder `3v1`: walked `[(4.147884050442193, 4.147884050443353), (5.105088062082734, 5.105088062084092)]`, lifted `[(4.1478840504424515, 4.147884050443094), (5.105088062083047, 5.105088062083779)]`;
- tube `3v1`: walked `[(-1.570796326795018, -1.5707963267947744), (3.141592653589566, 3.1415926535900187)]`, lifted `[(-1.570796326794964, -1.5707963267948286), (3.141592653589671, 3.1415926535899144)]`;
- tube `5v1`: walked `[(6.2831853071788935, 6.283185307180278), (6.2831853071789165, 6.283185307180255)]`, lifted `[(6.2831853071792025, 6.283185307179966), (6.283185307179221, 6.283185307179948)]`.

The row states an invariant (walked and lifted agree bitwise where both
read), so this is a regression on main, not a pin to re-take. Not
traced to the commit that moved it.

## What is needed

The commit that parted the two readings found, and the invariant
restored or the row's claim revised on its owner's ruling.

## Closed

Held and filed (PR 8085, GREEN U27). Bisected on hosted CI at 1e-6 to PR 7659 (`onehome/anchor-at-a-point`, `ca6b6414cf`); `4096468a92` before it passes. Red at the default ε, 1e-6 and 1e-12 (probe run 47049820759), so the test is `test_utils::pinned_red::row` at every ε. The row's invariant stands, so nothing was re-pinned. The fix is `work/onehome/moved-sym-interval-door-bodies-walk-wider-boxes-than-they-lift-since-7659.md` (P1).
