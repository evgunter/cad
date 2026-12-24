---
id: a-thin-body-wound-against-its-faces-senses-can-pass-check-7-with-its-sign-undecided
kind: issue
title: A thin body wound against its faces' senses can pass check 7 where its volume's sign is undecided
status: closed
opened: 2026-12-23
priority: P1
cost: M
closed: 2026-12-24
branch: topo/check-7-undecided-volume-against-loops
pr: 10316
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

## Closed

**The body is refused before check 7, by check 6.** Built as named (the
lofted cylinder's share of a plate, every loop reversed by
`Body::revert` and every face's sense turned back), at a thickness of
`100·ε`: check 6's planar arm refuses both caps (`LoopRoleInverted`),
and check 7 is not reached. Check 6 leaves the four wall strips
undecided. With only the walls' senses turned back, so that the caps
agree with their loops, check 7 refuses the body `NegativeVolume`.
Measured at ε 1e-9 (`h` 1e-7, 1e-4), 1e-12 (`h` 1e-10, 1e-7, 1e-4) and
1e-6 (`h` 1e-4), the same at each.

**The row's premise did not hold at 1e-9.** At `h = 1e-7` the walk
settles the plate's sign at ε 1e-9 (`Outer`, enclosure
[1.76e-7, 4.82e-7]), and the boolean refuses a plate 3e-8 thick
(`Escalated`, `Coincidence(SectorSide)`). The walk ends at its wall at ε
1e-12 with `h = 1e-10`, and there the second body is refused through a
ray aimed at a cap.

**Pinned by** `sweep`'s
`a_thin_plate_off_a_lofted_wall_settles_its_questions::a_thin_plate_wound_against_its_senses_is_refused`,
at `h = 100·ε` (in the slow set).

**No kernel code changed**, so no verdict moved.

**The doors that can make a body wound against its faces' senses:**

- **hand assembly**, through `construction::Construct` (`mvfs`'s sense,
  `set_face_surface`'s `FaceSurface::New`, `set_face_sense`):
  `node_probe_rows`' bicylinder minted the other way round; refused at
  the at-rest gate (`finish`);
- **STEP import**: `ADVANCED_FACE`'s `same_sense` is honored verbatim as
  the face's sense (`step-import` `adopt.rs`), and a bound's orientation
  is composed into its loop, so a file can carry one to the import's
  at-rest gate;
- **the test door** `Body::flipped_face_sense_for_tests`, after
  `Body::revert`: this row's body.

Read and found not to make one: `revert` turns loops and senses
together (`revert.rs`); `mirror` writes the inside-out image and then
reverts it (`transform.rs`, `Hand::Improper`); the boolean reverts its
operands through `revert`. The sweep doors were not read for this. What
one returns passes the at-rest gate, where such a body meets check 6 as
this one does.

**What is left** is the path itself, reached by no door found: a shell
with no face that check 6 decides, where the walk does not settle. It is
filed with its options as
`work/topo/check-7-trusts-a-ray-through-a-face-check-6-left-undecided-where-the-walk-does-not-settle.md`.
