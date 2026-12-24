---
id: a-names-characters-refuse-a-whole-file
kind: issue
title: step-import: an accented or Japanese name refuses the whole file, though no name is read
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: exch/undecoded-strings
closed: 2026-12-24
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

## Findings (`exch/undecoded-strings`)

**No reader reads a string's text.** `Value::Str` is matched nowhere outside
the parser. The places that could have been keys are not:

- **A unit's name** (`CONVERSION_BASED_UNIT('INCH', #f)`): unread. The scale
  is the file's own conversion expression.
- **The schema's name** (`FILE_SCHEMA(('AUTOMOTIVE_DESIGN …'))`): only the
  record's keyword is asked for (`entities::resolve`).
- **An uncertainty's name** (`'distance_accuracy_value'`): unread. The
  measure's typed keyword says that it is a length.
- **Names of parts, faces and representations**: unread, in the result and
  in every refusal, which name an entity by its id.

So no geometry follows from a string, and there is nothing that could fail to
decode one. The importer has no decoder.

**Where a string ends does depend on one directive.** `\S\` takes the next
character, which may be an apostrophe: `'\S\''` is the whole string `§`. The
parser steps over directives for that reason, and reads them no further.

**`io1-cm-214.stp`'s next obstacle** is a representation that holds a face:
`a-shape-aspects-own-representation-refuses-the-solids`.

**The five swept files, fetched at their pinned commits (each sha256 as
above) and run at this branch, ε 1e-9.** None refuses for a character:

| File | Now |
|---|---|
| `Pipes and tubes/PVC 90d Elbow 32mm.step` | imports, one solid |
| `oak-ffc-kit/3D_Models/OAK-FFC-6P_adapter.STEP` | imports, one solid |
| `models/SDRC_I-DEAS/partmold/partmold.stp` | refuses, rightly: it holds product data and no geometry |
| `data/examples/Schenkel.stp` | refuses at `#3438`, `a-surface-of-linear-extrusion-is-refused-at-import` |
| `crates/viewer/models/nist_ftc_06.step` | refuses at `#2051`, a `TRIMMED_CURVE` in a wireframe beside its solid: `a-wireframe-beside-a-files-solids-refuses-the-solids` |

Closed by PR 10508.
