---
id: main-red-line-contact-seam-and-bridged-tube-rows-fail-at-the-1e-6-and-1e-12-rows
kind: issue
title: Main red: five line-contact rows in the slow set fail at the 1e-6 or 1e-12 eps row
status: closed
opened: 2026-12-14
closed: 2026-12-29
priority: P2
cost: M
---

Found by BAND's caps lane (`band/contact-caps-one-plane`) on `origin/main` (`2b344d88`), in the slow set. All five rows stated a length in metres where their claim is about the tolerance. **None was a wrong answer**, and all five now pass at 1e-9, 1e-6 and 1.37e-12, the least ε that the tests accept.

**The two seam-at-foot rows** (`a_seam_at_the_foot_refuses_typed`, `a_seam_at_a_foot_refuses_typed_and_a_hair_off_it_builds`) fixed their offsets from the foot in metres. They now count them in tolerances.

**The three bridged-tube rows** were red at 1e-6 alone. They hold no seam offset, and none of them refused `Foot`, as this row used to say. Each panicked at `crates/sweep/tests/line_contact_support.rs:53`, where a union escalates because a length of the body lies in the band, from ε to 10 ε (main `57c503b1ea4`):

| row | the body | the length | read by |
|---|---|---|---|
| `a_blend_names_a_line_contact_as_its_site::bridged_tubes_build_alike_at_a_tenth_of_a_millimetre` | 1e-4 m, 100 ε | 6.2e-6 | `PierceCurvature`, `BoundSideRead::SectorSideCurved` |
| `a_line_contact_carves_alike_whatever_its_seams::the_bridged_tubes_cap_ring_reads_in_every_shape` | 1e-4 m, 100 ε | 6.4e-6 | `Containment`, `ContainRead::Vertex` |
| `a_line_contact_carves_alike_whatever_its_seams::the_bridged_tubes_cap_ring_reads_at_every_scale` | 3e-4 m, 300 ε | 8.9e-6 | `Crossing(OnEdge)`, `CarrierRead::Gap` |

Their small sizes stay in metres up to an ε of 1e-9, and past it are as many tolerances as they are there (`line_contact_support::small`). At 1e-6 every body builds at the closed form's volume.
