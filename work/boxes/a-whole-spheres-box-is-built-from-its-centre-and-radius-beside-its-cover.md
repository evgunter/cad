---
id: a-whole-spheres-box-is-built-from-its-centre-and-radius-beside-its-cover
kind: issue
title: The Boolean's sphere extent scan boxes a sphere with boxes::centred_box, from its centre and radius, beside the box of its cover
status: open
opened: 2026-12-27
priority: P4
cost: E
---


Found on 2026-12-27 by reading every site that the gate `cover-kind-match.sh`
counted, when the gate was deleted. Read, and nothing run.

`sphere_extent_scan` (`crates/topo/src/boolean/ops.rs:8657`) matches a face's
surface as a sphere and boxes the whole ball with
`boxes::centred_box(center, radius, pad)` at `:8675` (`crates/topo/src/boxes.rs:373`). The
sphere has a cover (`geom::Surface::cover`), and `cover_box` reads its box, as
`circle_box` beside it does for a section circle (DESIGN `[one-way.places]`).
No difference between the two boxes is known beyond the last place.

**The fix**: the scan reads `cover_box(&x_surface.cover(), pad)`. That the
scan takes the whole sphere, and not the face's part of it, is argued at the
site and is not this row's. `centred_box` stays for a ball that is no
entity's region (`carrier_touch`'s touch ball, a lone vertex in `validate`).
