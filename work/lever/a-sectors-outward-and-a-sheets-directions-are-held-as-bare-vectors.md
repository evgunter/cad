---
id: a-sectors-outward-and-a-sheets-directions-are-held-as-bare-vectors
kind: issue
title: A sector's outward normal and a sheet's directions are bare Vec3, so second_order squares them into the door's units at four callers
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Found by the link's departure unit (`the-links-cone-takes-the-departure-record`, PR 8333), whose door readings for a cone of directions take `UnitVec3` operands only (`link::metric::Distance::{apart_at, parting_at, circle_off}`, and `Dir`'s own readings through `Distance::{of_dir, of_dirs, of_chord}`, which take the direction itself).

`link::Sector::outward`, `link::Horn::outward` and `second_order::Sheet`'s `at`, `normal` and `Run` directions are bare `Vec3`, unit by construction (an outward normal from `census::vertex_normal` or `foot_normal`, a direction normalized in `second_order::parts`). So `second_order::unit` squares them into `UnitVec3` at the door's calls: in `cusp` (`w = m × t₀`), in `beside` (the horn's outward normal `m`, twice), and in `misses` (`a.at`, `b.at` and the plane normal `n`, twice). The squaring rounds a vector that is already unit, and the door's doc carries the blind spot "that `n` is a unit normal" (`link::metric`'s module docs) for every reader that still passes a `Vec3`.

Wanted: `Sector::outward`, `Horn::outward` and the sheet's directions held as `UnitVec3` where they are made, so the door's units come from their types; `second_order::unit` and the module doc's blind-spot sentence then go. It touches every sector constructor (`FaceSector::of_face`, `cleared`, `chord`, `tangent`, `Cone::gathered`'s discs, the rows' fixtures), which is why the departure unit left it.

**The rises that still enter as bare vectors** (the fix pass of PR 8333, item 7). Every side, turn and lead of a direction now enters the door as the `Dir` itself; `metric::Departure::Rise(Vec3)` is left to vectors computed at the caller, through the one spelling `metric::rise_sign`: `rest::off_planes`' and `rest::at_apex`'s rulings (`axis·cos α + w·sin α·k`, the circle's far point, the lobes' inward normal), `second_order::toward`'s sheet directions (`Run::Half`/`Both`'s `w`, `lenses`' middle `mid`), and `second_order::kind`'s rise of each end's unit off the two sectors' planes. Beside them: `second_order::unit` re-normalizes silently where a vector is unit by construction (`cusp`'s `m × t₀`, `beside`'s `m`, `misses`' `a.at`, `b.at`, `n`), and `off_planes`, `beside` and `misses` square again inside (`UnitVec3::squared(axis)`, `UnitVec3::squared(m)`). Each goes with the types above.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
