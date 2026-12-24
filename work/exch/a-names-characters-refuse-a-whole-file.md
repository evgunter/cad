---
id: a-names-characters-refuse-a-whole-file
kind: issue
title: step-import: an accented or Japanese name refuses the whole file, though no name is read
status: dispatched
opened: 2026-12-23
priority: P1
cost: M
branch: exch/undecoded-strings
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

Five files refuse for characters inside a string.

Three hold a Part 21 control directive (`\X\` or `\X2\`), one of them only in
its header's file path:

- `bschwind/opencascade-rs` @ `3b6d77be7bf5`, `crates/viewer/models/nist_ftc_06.step` (; US-Gov public domain; sha256 `b87afb7f25ad`)
- `usnistgov/engineering-design-models` @ `dc4ed1c352bf`, `models/SDRC_I-DEAS/partmold/partmold.stp` (UNIX; US-Gov PD as asserted by NIST; sha256 `df33554939ba`)
- `FreeCAD/FreeCAD` @ `984d1a33846a`, `data/examples/Schenkel.stp` (CATIA V5 STEP AP203; CC-BY-SA-4.0 (in-file grant); sha256 `69df4cb83831`)

Two hold raw bytes outside the basic alphabet, which the standard forbids
and which SolidWorks and FreeCAD wrote anyway:

- `luxonis/depthai-hardware` @ `0df22b26389f`, `oak-ffc-kit/3D_Models/OAK-FFC-6P_adapter.STEP` (SolidWorks 2022; MIT; sha256 `a12a08b8d84c`)
- `FreeCAD/FreeCAD-library` @ `abe9eaf52431`, `Pipes and tubes/PVC 90d Elbow 32mm.step` (FreeCAD; CC-BY-3.0; sha256 `3bd297829ca3`)

The committed `io1-cm-214.stp` refuses the same way. The parser refuses on
purpose (`crates/step-import/src/parse.rs`): "decoding one would put
invented characters in a name". But no geometry depends on a name, so any
non-English part name costs the user the whole file.

## To decide

The directives are defined by ISO 10303-21 and can be decoded exactly.
For raw bytes there is no right decoding: carry the string as undecoded
bytes and report it, or refuse only where a caller asks for the name. The
importer takes `&str`, so a file that is not UTF-8 also needs a door that
takes bytes.
