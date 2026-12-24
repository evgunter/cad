---
id: check-7-trusts-a-ray-through-a-face-check-6-left-undecided-where-the-walk-does-not-settle
kind: issue
title: Check 7 trusts a ray aimed at a face check 6 left undecided, where the walk does not settle the sign
status: open
opened: 2026-12-24
priority: P2
cost: M
design: true
refs: [a-thin-body-wound-against-its-faces-senses-can-pass-check-7-with-its-sign-undecided]
---

Check 7 (`plus_v_errors`, `crates/topo/src/validate.rs`) reads a
solid's side off aimed rays first (`side_reader::side_at_infinity`), and
a ray takes each face's side from its sense bit. Only check 6 ties that
bit to the loops (`LoopRoleInverted`, `CurvedSenseInverted`), and check 6
exempts a face whose winding it does not decide. Where the volume walk
also leaves the sign undecided (`PlusVVerdict::Undecided` or
`Unresolved`), nothing ties the ray's reading to the loops: a solid all
of whose faces check 6 exempts, wound against their senses, reads `Out`
by ray and passes.

**Not reached by any door found.** The row this one was cut from built
the body it named, and it does not reach this path (`sweep` suite
`a_thin_plate_off_a_lofted_wall_settles_its_questions`, test
`a_thin_plate_wound_against_its_senses_is_refused`): check 6 decides the
plate's planar caps at every thickness measured, down to about the
thinnest that the boolean builds. What would
reach it is a closed shell with no face that check 6 decides, whose rays
still read (wider than about `2Kε` somewhere), and whose walk does not
settle. Measured on 2026-12-24 (base f53fdb898fe):

- Check 6's spline arm leaves the plate's four lofted wall strips
  undecided up to `h = 1e-4` at ε 1e-9, 1e-6 and 1e-12, and decides them
  at `h = 1e-3`. A lone flipped wall is still refused, by check 4
  (`LaminaWedge` at its two wall–wall edges), so the exemption alone
  passes nothing found.
- A plate whose two big faces are lofted walls too, so that every face
  is a spline face, is refused by the boolean (`GermFrameUnsupported`,
  NURBS against NURBS). Hand assembly (`construction::Construct`) and
  STEP import (`same_sense` honored verbatim, a bound's orientation
  composed into its loop) can mint one.

**The fix is a choice that ratified text does not make.** Check 7 could
count a ray only where it is aimed at a face whose winding check 6
decided, when the walk is undecided, and otherwise fall to the volume and
refuse `OrientationUndecided`, so that the check that could not be made
says so. That keeps every verdict where check 6 decided some face whose
ray reads: a wound body is refused, and an honest one passes as now. But
an honest body none of whose faces check 6 decides, which passes today,
would then refuse. The options:

1. Count only rays through faces check 6 decided, where the walk is
   undecided. An honest body with every face exempt refuses
   `OrientationUndecided`. Needs check 6's decided set handed to check 7
   (both run in the battery that `plus_v_by_sign` closes) and an aim
   filter on `side_at_infinity`.
2. Keep today's verdicts and make check 6 decide more (a tighter
   enclosure on a thin spline strip's chart area), so that fewer faces
   are exempt. This narrows the gap and does not close it.
3. Leave it: D10 restricts refusal to a pair, and no door found reaches
   the gap.

`crates/topo/README.md` (tier 3: "read after each face's sense bit has
been held against the side that its loops say") assumes that check 6
held every face, which its exemption does not give.
