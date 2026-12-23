---
id: a-thin-body-wound-against-its-faces-senses-can-pass-check-7-with-its-sign-undecided
kind: issue
title: A thin body wound against its faces' senses can pass check 7 where its volume's sign is undecided
status: open
opened: 2026-12-23
priority: P3
cost: M
---


Check 7 (`plus_v_errors`, `crates/topo/src/validate.rs`) reads a solid's
orientation off aimed rays first and off its volume's sign only where no
ray reads (`side_reader::side_at_infinity`). Beside that it refuses a
volume that is definitely negative whatever the rays read, because the
two take a face's side from different places: a ray from the face's
sense, the volume from its loops. A body whose loops are wound against
its faces' senses reads `Out` by ray and negative by volume, and that
refusal is what stops it.

Where the volume walk ends undecided (the work's wall, or a width past
the volume), the second reading says nothing and the ray's `Out` stands.
So such a body, thin enough that its sign is never settled, would pass.

Read off the code, not built. Main and `sectarms/first-reading-unbudgeted`
have the same code here.

## Done when

A body wound against its senses and too thin for its sign to settle is
built, and check 7 refuses it; or the winding is shown to be refused
before check 7, with the check named.
