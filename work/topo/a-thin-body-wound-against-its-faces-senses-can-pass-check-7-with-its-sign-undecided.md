---
id: a-thin-body-wound-against-its-faces-senses-can-pass-check-7-with-its-sign-undecided
kind: issue
title: A thin body wound against its faces' senses can pass check 7 where its volume's sign is undecided
status: open
opened: 2026-12-23
priority: P1
cost: M
---


Check 7 (`plus_v_errors`, `crates/topo/src/validate.rs:8297`) reads a
solid's orientation off aimed rays first and off its volume's sign only
where no ray reads (`side_reader::side_at_infinity`). Beside that it
refuses a volume that is definitely negative whatever the rays read,
because the two take a face's side from different places: a ray from the
face's sense, the volume from its loops. A body whose loops are wound
against its faces' senses reads `Out` by ray and negative by volume, and
that refusal is what stops it.

Where the volume walk ends undecided (the work's wall, or a width past
the volume), the second reading says nothing, the ray's `Out` stands and
check 7 passes. The check that could not be made is silent.

The body to build: a plate `1e-7` thick across the lofted cylinder
(`sweep::test_support::lofted_cylinder`), whose sign the walk does not
settle at ε 1e-9, assembled with every loop reversed and every face's
sense kept.

Read off the code, not built. No kernel door found so far makes one: the
known body of this kind is assembled by hand (`node_probe_rows`'
bicylinder minted the other way round), and an imported file could carry
one. The doors were not swept for this.

## Done when

That body is built and check 7 answers it: a refusal, or a typed "could
not be made". Or the winding is shown to be refused before check 7, with
the check named; and the doors that can make one are listed.
