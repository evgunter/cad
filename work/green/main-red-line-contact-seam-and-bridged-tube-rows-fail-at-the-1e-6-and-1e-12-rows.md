---
id: main-red-line-contact-seam-and-bridged-tube-rows-fail-at-the-1e-6-and-1e-12-rows
kind: issue
title: Main red: three bridged-tube rows in the slow set fail at ε = 1e-6, where their smallest bodies are 1 to 300 ε in size
status: open
opened: 2026-12-14
priority: P2
cost: E
---

Found by BAND's caps lane (`band/contact-caps-one-plane`) on `origin/main` (`2b344d88`), with two seam-at-foot rows beside them. **Those two are settled**: they fixed their offsets from the foot in metres, and now count them in tolerances, so they pass at 1e-9, 1e-6 and 1.37e-12.

**What is left**, at ε = 1e-6 alone (main `57c503b1ea4`). All three pass at 1e-9 and at 1.37e-12. Each panics at `crates/sweep/tests/line_contact_support.rs:53`, where a union escalates because a length of the body lies in the band, from ε to 10 ε:

| row | the body | the length | read by |
|---|---|---|---|
| `a_blend_names_a_line_contact_as_its_site::bridged_tubes_build_alike_at_a_tenth_of_a_millimetre` | 1e-4 m, 100 ε | 6.2e-6 | `PierceCurvature`, `BoundSideRead::SectorSideCurved` |
| `a_line_contact_carves_alike_whatever_its_seams::the_bridged_tubes_cap_ring_reads_in_every_shape` | 1e-4 m, 100 ε | 6.4e-6 | `Containment`, `ContainRead::Vertex` |
| `a_line_contact_carves_alike_whatever_its_seams::the_bridged_tubes_cap_ring_reads_at_every_scale` | 3e-4 m, 300 ε | 8.9e-6 | `Crossing(OnEdge)`, `CarrierRead::Gap` |

**Reading.** No seam offset is in these rows, and none of them refuses `Foot`, as this row used to say. Their sizes are fixed in metres, down to 1e-6 m in the last one, which is 1 ε there.

**Tried, not landed:** with the sizes of 3e-4 m and under counted in tolerances (3e5 ε, 1e5 ε, 1e4 ε and 1e3 ε, the same bodies at the default ε), all three pass at 1e-6 and at 1.37e-12, each at the closed form's volume. What is open is whether these rows claim a size in metres or in tolerances.

Run: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --all-features --test all --ignore-default-filter -E 'test(bridged_tubes)'`.
