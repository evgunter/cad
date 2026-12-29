---
id: a-debug-check-of-a-cylinder-and-spheres-section-finds-a-meeting-in-no-branch
kind: issue
title: A half ball or a bowl a tenth of a millimetre off a rod's axis panics the Boolean's debug check of their section
status: open
priority: P2
cost: M
opened: 2026-12-24
---

**Measured** at ε 1e-9, debug build, alike at `742f94f2920` and with BOXFINISH's rim
units: a Boolean of a rod and a round top a tenth of a millimetre off its axis panics
in the debug coverage of the cylinder and sphere's section
(`crates/geom-brep/src/ssi.rs`):

> the ruling angle's cells Err([1.6948330545653372, 1.6948450387902425]) hold meetings
> with the sphere in no found branch's tube: the count missed a loop, or a tu…

The rod has radius 1 about y and runs from `y = -l` to 0. The top is revolved about y,
turned about y, tilted about z, then moved.

| | top | cell |
|---|---|---|
| 1 | the unit ball's lower half, `l` 1.943906376074875, turned 1.1521015203784684, moved `x` by -1e-4 | as above |
| 2 | the half ball of radius `1 - 9e-10` revolved 3.4352031251036994, `l` 1.3869353620785418, tilted -1e-4, moved `(1e-4, -1e-4, 0)` | `[0.39152462765799917, 0.3915485961078099]` |

Not read: whether the walk missed a loop or the check reads a floor cell too widely.
`work/sectcone/the-cone-pairs-debug-coverage-misses-a-cut-ends-cell-by-a-grazing-crossing.md`
is the same check on a cone pair. Which of the six ops panics was not recorded.
