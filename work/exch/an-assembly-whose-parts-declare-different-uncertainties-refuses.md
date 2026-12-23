---
id: an-assembly-whose-parts-declare-different-uncertainties-refuses
kind: issue
title: step-import: an assembly whose parts declare different uncertainties refuses, even when the caller states an ε_in
status: open
opened: 2026-12-23
priority: P1
cost: M
design: true
---

Found by a sweep of 101 third-party STEP files (2026-12-23, PR 9928's importer, ε 1e-9, optimised build): 47 imported and 54 refused.

All three Creo and Pro/ENGINEER assemblies in the sweep with several
uncertainties refuse "expected a single distance_accuracy_value (multiple
distinct declared uncertainties are ambiguous)":

- `FrameworkComputer/Framework-Laptop-13` @ `9680262347b8`, `Hinges/13_5_hinge_l_assy.stp` (CREO PARAMETRIC BY PTC INC, 2022014; CC-BY-4.0; sha256 `4a490d9ed9ce`)
- `FrameworkComputer/ExpansionCards` @ `2904a95d60d4`, `Mechanical/Printable/3D/ExpansionCard_SelfTapping.stp` (CREO PARAMETRIC BY PTC INC, 2018020; CC-BY-4.0; sha256 `4d44d4fb5606`)
- `usnistgov/engineering-design-models` @ `dc4ed1c352bf`, `models/STEP/STI/vaccase_asm_solid/vaccase_asm_solid.stp` (PRO/ENGINEER BY PARAMETRIC TECHNOLOGY CORPORATION, 9837; US-Gov PD as asserted by NIST; sha256 `a2127a07f6bb`)

Each part is a representation of its own whose context declares its own
uncertainty: the hinge's six run from 0.5 µm to 29 µm.

**A caller's ε_in does not get past it.** D7 makes ε_in "overridable per
call", but `resolve_units_and_uncertainty`
(`crates/step-import/src/entities.rs`) refuses before the override is read.
All three refuse the same way at a stated 1e-9, 5e-7, 3e-6 and 3e-5 m.

## Recommendation

**Read each part at its own declared uncertainty**, and let a caller's ε_in
stand for every part.

- It is D7's own rule at the part's scale. ε_in is what the file's data is
  evidence of, and the file says it of each part. The hinge's own numbers
  show that one value is wrong for some part.
- **No question between two parts reads ε_in.** Parts are built and gated
  one by one, two parts' surfaces are never joined (`one_record.rs`), and
  the assembled body's contacts are decided at the run's ε. There ε_in only
  words a refusal (`geom_core::FileCoincidence`). So no rule for combining
  two uncertainties is needed, and the kernel keeps one ε.
- The alternatives are worse. The largest value refuses real features of
  the finer parts: at 3e-5 m the hinge's 0.2 mm radius is not told from
  zero. The smallest refuses the coarser parts' honest gaps.

Two distinct uncertainties inside one part's context stay refused.
`StepImport::eps_in` returns one number, so it has to become one per part.
D7 says "the STEP file's declared uncertainty", which needs a word changed.

## It is the first wall, not the only one

With one uncertainty written into scratch copies, all three refuse further
in, at each of 1e-7, 6e-7, 3e-6 and 3e-5 m: the hinge at a C⁰ knot split or
at two planes that do not cross, the expansion card at an edge off its
surfaces or an in-band pair of records, and NIST's at a representation its
placements do not cover. No file is known to import on this fix alone.
