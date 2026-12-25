---
id: main-red-a-cubes-corner-spheres-area-is-no-number-at-interval-so-its-fillet-refuses
kind: issue
title: A cube with every edge filleted refuses at Interval: a corner sphere's area is no number, so the volume is uncomputable (main red, slow set)
status: open
opened: 2026-12-25
priority: P2
---

`sweep::all corner_patch_chart_poles::every_corner_patch_encodes_its_side_and_holds_no_pole_off_a_vertex`
is red on main at `e5d7f4d32c` and at its first parent `f4cb5aeb96` (ε unset,
so 1e-9; dev profile):

`cargo nextest run -p sweep --test all --ignore-default-filter -E 'test(=corner_patch_chart_poles::every_corner_patch_encodes_its_side_and_holds_no_pole_off_a_vertex)'`

`crates/sweep/tests/corner_patch_chart_poles.rs:264`: "the cube fillets at
Interval: BlendRefusal { verb: Fillet, error: NotFinished { … findings:
[VolumeUncomputable { solid: SolidKey(1v1), source: Face { face:
FaceKey(29v3), source: Escalated { cause: Indeterminate { margin:
MarginDiag(Invalid), terminal_sliver: false, band: Band { zero: 1e-9,
escalate: 1e-8 }, predicate: Some("geom_brep::SphereFaceRead::LoopArea") },
check: Inventory } } }] } }".

A cube of side 2 has all twelve edges filleted at 0.3, at `Interval`, from
point data. One face's area reaches `SphereFaceRead::LoopArea` as `Invalid`:
it is no number, where a box too wide to decide would read otherwise. The fillet then
refuses, so nothing wrong is built. The row's `f64` bodies come before this
one in the test and pass.

A lead, and not a finding: the last change seen at that read is `03a9dfd53f`
(2026-12-24, "A sphere face's areas are read about their own loops"). It came
to main with PR 10193 (NEARPOINT), merged 2026-12-25 09:49Z, so main as of
that merge's first parent is the commit to try.

Not traced: which merge turned it, what makes the area no number, and whether
a fillet of fewer edges or another radius meets it.
