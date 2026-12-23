---
id: a-mirror-across-its-own-face-reports-unproven-coincidences
kind: issue
title: mirroring a body across its own face reports its self-image walls as unproven coincidences
status: closed
opened: 2026-10-31
priority: P1
cost: E
branch: coincide/startup-plate-is-a-rectangle
pr: 9862
closed: 2026-12-23
---

## Finding

Found driving the viewer (2026-10-31; Ev: P1, "the design will need to be careful here"). Mirroring the startup plate across its own front face with the mirror tool (one face pick: the body mirrors across it, fused with its image) gives two `unproven-coincidence` findings on the Union, one per side wall that the mirror plane cuts square:

> check unproven-coincidence: Union "Union 1" (…): the side wall over loop 0 step 2 of Extrude a59299af4a92 continues on one carrier with the side wall over loop 0 step 2 of Extrude a59299af4a92, decided from values (a pair of planes its margins read as one, margin 0e0), is not proven structural: the two cells are one construction placed or reflected apart; with every variable a symbol, neither the carriers' verdict nor the deciding margin is shown identically zero within the door's budget — Recourse: assert the coincidence at its site; …

A wall perpendicular to the mirror plane is its own image under the reflection, so its coincidence with its image is structural. It holds for every value of every variable, but the door's symbolic read outgrows its budget. Each finding also names both of its cells with the same words, since one is the other's image.

The design question: whether the door should recognise a cell and its image under the reflection it was mirrored by, and on what evidence. A wall that is not square to the plane is not its own image, and recognising those by values would be the unproven case again. Related: `work/coincide/a-check-findings-text-restates-every-path.md` (the length), `work/chrome/an-unproven-coincidence-is-hard-to-resolve-by-a-variable.md`.

Replay with `cargo run --release -p viewer --features app --example drive -- script.txt`.

```text
window 1280 1600
click "Combine bodies"
click "Mirror tool…"
vclick 0.3 0.62
settle
click "Commit mirror"
settle
click "checks: 2 finding(s)"
settle
dump
```

## The finding is right: the plate was typed by corners (2026-12-23)

Measured 2026-12-23 on main (`57fe319c2`), a 1.5 by 1 plate mirrored
across a side wall and unioned with its image, `coincide::prove` on
each row. Drawn as four typed corners, the two walls square to the
mirror are unproven and the caps prove. Drawn with the rectangle verb,
every row proves (`CarrierVerdict` for the walls and caps). So neither
the budget nor the carriers' representation is at fault: with four typed
corners, a side wall is square to the mirror's wall only at the values
typed, and moving one corner breaks it. A wall across a cap's plane
proves either way because an extrude makes it square to its caps.

The "Finding" above says the coincidence "holds for every value of every
variable". It does not: the plate it mirrored
(`crates/viewer/src/scene.rs`, `plate_with_hole`) is
`LoopProgram::polygon` over four literal corners. That plate was the
viewer's opening document when this row was filed. Since `00d64271e1`
(2026-12-10) the viewer opens on an empty document, and the plate is a
test fixture, whose four typed corners the viewer's rows exercise.

So the finding is right for typed corners, and a rectangle drawn with the
rectangle tool, which writes one rectangle step, proves. Nothing is left
to design at the door, and `design` is cleared. What a finding on a
plate drawn by corners should name is
`an-unproven-finding-names-the-variable-edit-that-would-construct-it`'s:
one variable for a wall's own two corners is not enough, since the
mirror's wall is drawn by two typed corners too.

## Closed

PR 9862. `a_mirror_is_a_construction.rs` pins both behaviours:
`a_rectangles_mirror_across_its_wall_proves_every_row` and
`typed_corners_mirror_leaves_the_square_walls_unproven`. The same PR draws
the tour's rectangles with the rectangle verb.
