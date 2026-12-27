---
id: third-party-files-that-refused-at-the-assembled-gate-are-not-read-again
kind: issue
title: Four third-party assemblies and one solid that refused at the assembled body's at-rest gate have not been imported again
status: open
opened: 2026-12-27
priority: P3
cost: E
---

A sweep of 101 third-party STEP files (2026-12-23, ε 1e-9) had six refuse at
the assembled body's at-rest gate, over contacts. `abstract_pca.step` imports
since PR 11219. Import now reports what lies between two solids of a file and
refuses nothing for it (DESIGN `[import]` step 5), so the four assemblies below
may come in, unless something inside one of their solids refuses too. None has
been read since. They are not in this repository.

- `isl-org/OpenBot` @ `75e7f8323c3b`,
  `body/mtv/cad/MotorAssembly/Motor_Bracket.step` (MIT; sha256 `0db02e864f48`)
- `isl-org/OpenBot` @ `75e7f8323c3b`, `body/mtv/cad/Joints/100deg_Joint.step`
  (MIT; sha256 `78b5bbbf96c7`)
- `FreeCAD/FreeCAD-library` @ `abe9eaf52431`,
  `Generic objects/pushpins/drawing-pin-with-cover.stp` (CC-BY-3.0; sha256
  `f184facf63a9`)
- `adafruit/Adafruit_CAD_Parts` @ `0be074c1c485`,
  `4056 USBC-to-microB-cable/4056-USB-C-to-micro-B.step` (MIT; sha256
  `c6892fba3d39`)

The fifth, `usnistgov/engineering-design-models` @ `dc4ed1c352bf`,
`models/Parasolid/NIST/Tom_Kramer/batman/batman.step` (public domain as NIST
asserts; sha256 `b5e580057b05`), is one solid with 24 undecided contacts inside
it. A finding inside one solid still refuses, so it is expected to refuse as
before, and its contacts are a question of their own.

## Done when

Each of the five has been imported again, and this row says what it did. One
that still refuses has a row that names its cause.
