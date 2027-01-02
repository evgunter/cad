---
id: the-plane-cone-value-reads-a-virtual-apex-pair-over-the-region-not-the-face
kind: issue
title: The plane × cone section value reads a pose over the operation's region, so a pair whose region holds a cone's virtual apex is held as a hyperbola or a refusal where the face's reach reads the line pair
status: closed
opened: 2026-12-20
priority: P1
cost: H
branch: sectcone/pair-own-reach
pr: 11236
closed: 2026-12-28
---


Filed by PR 9603's fix pass (U3, `sectcone/plane-cone-on-the-value`), from finding 1 of its single FULL review (head `8c4393a13f`, direction 1). The orchestrator took the review's direction 2 in that PR and filed direction 1 here.

## What

`PlaneConePose` reads a plane × cone pose once, over the operation's region ball (`crates/geom-brep/src/pair_section/plane_cone.rs:97`, `plane_cone_section_read` at `Reach::Ball(region)`), and levers it from the apex across that ball (`plane_cone.rs:294`). The pose class: the region holds a cone's virtual apex, the plane stands within ε of it, and the section's far branch starts `|δ|/D` past ε from it. Over the region the reading then refuses (`pn_apex_pair_reach`, `ApexStandOff`) between ε and K·ε, and past K·ε reads a hyperbola (`PlaneConeSection::OpenConic`), which has no carrier. Over the cone face's own reach, which stays clear of the apex (a frustum), the same pair reads as the line pair through the apex, which stands within ε of the section there (sweep `a_plane_moved_to_a_cone_apex`'s `pair_miss` oracle).

PR 9603 builds these poses by having the plane wall lane read the pair at the face's reach (`crates/topo/src/boolean/join.rs`, `pair_at_the_face` and `face_line_pair`; `held_off_the_value`'s doc), as `chord_join::section_case` already does (`crates/topo/src/chord_join.rs:1996`, which mints `Straight([l1, l2])`). That regrows a straight locus and a partner-on-its-own-line test for held-off pairs, and leaves the held value saying hyperbola (or holding a refusal) while the join orders on the line pair: one face pair, two readings at two reaches.

## Why it is not built yet (the review's sizing: M to H, a C3/C5 decision)

Reading the value at the face's reach is the principled fix, since `pair_bound` was derived over the consumer's reach, but it is not expressible as built:
- the section table is keyed by surface pair, not by face pair, so one held value serves every face pair of the surface pair;
- `PlaneConePose` takes a ball, and the frustum's own cover ball (half-diagonal about 1.03 from `y = 0.625`) still holds both apexes the review placed (−0.3, −0.17);
- it needs an apex-anchored axial window through the pose (the axial range the cone face reaches from the apex, as `cover::cone_face_reach` measures it), `held(apex)` read against that window, and the cut spans read there.

Which reach the value reads a pair at is C5's, and a window that is not a ball is C3's domain.

## Done when

The value holds such a pair as the face's reach reads it (the line pair, cut by the window), so the join's ordering and the held section agree, and `pair_at_the_face`, `face_line_pair` and its partner test retire. The rows `a_plane_moved_to_a_cone_apex::a_box_face_through_a_virtual_apex_builds_every_op`, `…a_box_face_moved_within_eps_of_a_virtual_apex_builds_every_op` and `…a_frustum_whose_near_rim_stands_near_its_virtual_apex_builds_every_op` stay green at 1e-6, 1e-9 and 1e-12.

## 2026-12-21: the near-apex end (PR 9603's second fix pass)

PR 9603's confirming review found frustums whose near rim stands close to
the virtual apex refusing where main builds. The second fix pass reads a
straight partner against the line pair the face's reach decided, and on
the review's near-apex table extended to both apex heights, `d` from
1e-2 to 3e-9 and `off` to ±0.9 every pose builds or refuses as on main
`48aea303da` at the default ε, 1e-6 and 1e-12 (probe runs 50722360340,
50723822181). No near-apex pose was found that needs this item; its
scope is unchanged.

## 2026-12-24: decided (`[ev]` PR 10628)

Ev answered yes on PR 10628 ("this sounds good!"): a surface pair is read over the region its own faces can share in the operation (the hull over its face pairs of where their covers meet, padded by the band, held as a cover; a cone reads it as an axial window from its apex), not over one region per operation. That PR rewrites C3's second bullet. The table stays keyed by surface pair, and every consumer of the pair reads that one value. The build: the glue door gathers each surface pair's face pairs before reading it, the value takes that domain in place of the region ball, and the join's second reading (`pair_at_the_face`, `face_line_pair`, its partner test, `held_off_the_value`'s second-reading branch) retires. The designers also named the other readings of a held pair inside the Boolean (`chord_join::section_case` from `bool_planar_chord_spec`, `boolean/sectors.rs`) and the cone pairs' apex decisions read at a virtual apex (`cones.rs`).

## 2026-12-25: built (PR 11236)

The glue door builds each plane × cone surface pair's own region (the hull over its face pairs of where their covers meet, met with the operands' meet, widened by the band, held as a cover), the table reads the pair over it (`geom_brep::pair_section_over`), and plane × cone reads its window along the cone's axis from the apex. `join::pair_at_the_face`, `face_line_pair` and its partner test are gone. Narrowed to plane × cone (`geom_brep::reads_its_own_region`): handed their own region's ball, a cylinder resting on a cone's apex escalated where it refuses by name. The remainder is filed as `the-other-region-arms-read-the-operations-region-not-the-pairs-own`, `the-cone-pairs-decide-their-apex-where-no-face-holds-it`, `the-plane-wall-chord-reads-a-held-plane-cone-pair-at-its-own-reach`, `the-sectors-read-a-plane-cone-pair-at-their-own-window` and `the-guard-reads-plane-cone-on-its-own-classifier`.
