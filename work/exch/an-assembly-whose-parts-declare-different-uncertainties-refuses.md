---
id: an-assembly-whose-parts-declare-different-uncertainties-refuses
kind: issue
title: step-import: an assembly whose parts declare different uncertainties refuses, even when the caller states an ε_in
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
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
(`crates/step-import/src/entities.rs`) refused before the override was read.
All three refused the same way at a stated 1e-9, 5e-7, 3e-6 and 3e-5 m.

## Decided and built (Ev, in chat, 2026-12-23)

**Each part is read at its own declared uncertainty, and a caller's ε_in
stands for every part** (`docs/DESIGN.md`, `[import]`;
`entities::PartBands`).

- It is D7's own rule at the part's scale: ε_in is what the file's data is
  evidence of, and the file says it of each part.
- **No question between two parts reads ε_in.** Parts are built and gated
  one by one, two parts' surfaces are never joined (`one_record.rs`), and
  the assembled body's contacts are decided at the run's ε. There ε_in only
  words a refusal. So nothing combines two values, and the kernel keeps
  one ε.
- A representation that only holds others has its placement read at the
  finest of the parts', since a placement read as none moves every part
  under it.
- A context that declares none takes the one value the others declare, and
  refuses where they declare several. Two distinct values inside one context
  refuse. A caller's ε_in settles both.
- `PlacedInstance::eps_in` is each part's; `StepImport::eps_in` is the
  coarsest.

None of the three files imports on this alone:
`three-assemblies-refuse-past-their-uncertainties`.
