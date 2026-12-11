---
id: a-roles-certificate-has-no-body-that-tells-it-from-the-bare-sum
kind: issue
title: A role's interval certificate has no body that tells it from the bare f64 sum's sign: the guard cannot go red
status: open
opened: 2026-12-11
priority: P3
cost: E
---


Filed by `oneround/certified-role` (PR 9016). Every role read certifies
through the scalar's interval re-derivation (`topo::props::certify_role`,
`Round::certify`). A mutant that takes the role from the walk's own
`f64` sum whenever that sum's sign decides survives every row the
mutant run held: the role rows, the needle rows (`shell_role_reader`,
`tier3_tests`) and `role_battery_tests`.

## Why nothing tells them apart

The walk reads every face about its shell's own vertex
(`References::of`, `shell_reference`, `corner_of`). It reads each plane
or cylinder at the face itself (`face_anchored`), so no term is levered
by a record's far anchor. `tier3_tests::far_anchored_slab` was the
body that once told them apart, when its sum was taken about its
records' 5 km origins and read −1.2e-12 m³ for +1e-13. It is now
summed exactly. No door reads a world-origin sum on a shipped surface
kind (the `WorldOrigin` arm is reached only by a row that plants it,
`validate`'s `an_open_round_and_an_unresolved_one_stay_apart`).

## What was tried (ε 1e-9 and 1e-12, `f64`)

The closed-form walk's volume sign was held against the certified
role on the battery's bodies, plus these turned off the axes at x 0,
1e3, 1e5 and 1e6, each inside out too:
- a needle 1 × 10.5ε × 10.5ε;
- a slab 1 × 1 × 10.5ε.

All 84 shells (1e-9) and 52 (1e-12) agree. At x 1e6 the needle's sum
reads 1.094e-16 for a true 1.1025e-16. Three further shapes are ones
`mapped_cube` cannot build (a plane fit escalates):
- a needle 1e3 m long;
- a slab 1e3 × 1e3 × 10.5ε;
- a needle 2ε across.

## What would close it

Either a valid body whose closed-form sum about a shell vertex has the
wrong sign or decides where the certificate is open (pin it as the
mutant's red row), or a stated argument that no valid body has one, in
which case the certificate's place is the dual's read and the boundary
of `[simple.conditioned]`, and this row closes on that argument.
