---
id: a-sectors-outward-and-a-sheets-directions-are-held-as-bare-vectors
kind: issue
title: A sector's outward normal and a sheet's directions are bare Vec3, so second_order squares them into the door's units at four callers
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Found by the link's departure unit (`the-links-cone-takes-the-departure-record`, PR 8333), whose door readings for a cone of directions take `UnitVec3` operands only (`link::metric::Distance::{apart_at, chord_clearance, parting_at, circle_off}`).

`link::Sector::outward`, `link::Horn::outward` and `second_order::Sheet`'s `at`, `normal` and `Run` directions are bare `Vec3`, unit by construction (an outward normal from `census::vertex_normal` or `foot_normal`, a direction normalized in `second_order::parts`). So `second_order::unit` squares them into `UnitVec3` at the door's calls: in `cusp` (`w = m × t₀`), in `beside` (the horn's outward normal `m`, twice), and in `misses` (`a.at`, `b.at` and the plane normal `n`, twice). The squaring rounds a vector that is already unit, and the door's doc carries the blind spot "that `n` is a unit normal" (`link::metric`'s module docs) for every reader that still passes a `Vec3`.

Wanted: `Sector::outward`, `Horn::outward` and the sheet's directions held as `UnitVec3` where they are made, so the door's units come from their types; `second_order::unit` and the module doc's blind-spot sentence then go. It touches every sector constructor (`FaceSector::of_face`, `cleared`, `chord`, `tangent`, `Cone::gathered`'s discs, the rows' fixtures), which is why the departure unit left it.
